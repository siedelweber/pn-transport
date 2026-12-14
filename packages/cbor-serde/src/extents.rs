//! Input-bound checks for declared CBOR extents.

#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

use std::cmp::Ordering;

use crate::account::{
    Count, Counters, HostResourceFailure, Lane, Location, OperationFailure, PrimitiveCost, ReservationKind, RetainedReservation,
    Stop, perform_admitted_allocation,
};

/// A checked immutable input position.
#[derive(Clone, Copy, Debug)]
pub struct ExtentCursor<'input> {
    input: &'input [u8],
    start: usize,
}

impl<'input> ExtentCursor<'input> {
    /// Validate a position before it can be used as a backing cursor.
    ///
    /// # Errors
    /// Returns its invalid location if `start` lies beyond the input.
    pub fn new(input: &'input [u8], start: usize) -> Result<Self, Location> {
        if start > input.len() {
            return Err(Location {
                offset: u64::try_from(start).ok().map(Count::from_u64),
            });
        }
        Ok(Self { input, start })
    }
}

/// An exact declared magnitude proved to end within its original input.
#[derive(Debug)]
pub struct CheckedExtent<'input> {
    cursor: ExtentCursor<'input>,
    magnitude: Count,
    end: usize,
}

impl<'input> CheckedExtent<'input> {
    /// The original immutable input.
    #[must_use]
    pub fn input(&self) -> &'input [u8] {
        self.cursor.input
    }

    /// The validated starting position.
    #[must_use]
    pub fn start(&self) -> usize {
        self.cursor.start
    }

    /// The proved end within the original input.
    #[must_use]
    pub fn end(&self) -> usize {
        self.end
    }

    /// The exact declared magnitude.
    #[must_use]
    pub fn magnitude(&self) -> &Count {
        &self.magnitude
    }
}

/// The two definite container obligations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContainerKind {
    /// One child per declared item.
    Array,
    /// Two children per declared pair.
    Map,
}

/// Whether a stream's declared extent has completed backing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StreamExtent {
    /// The source has not yet ended; no missing-backing verdict exists.
    Incomplete,
    /// End of input proves the declared count.
    Backed,
}

fn host<'a>(account: &Lane<'a>, phase: &'static str) -> Stop<'a> {
    account.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
        phase,
        requested: None,
    }))
}

fn word_count(value: usize) -> Result<Count, HostResourceFailure> {
    u64::try_from(value).map(Count::from_u64).map_err(|_| HostResourceFailure {
        phase: "extent.count",
        requested: None,
    })
}

fn natural_work(left: &Count, right: &Count) -> Result<Count, HostResourceFailure> {
    let width = left.logical_width().max(right.logical_width());
    let words = width.checked_add(1).ok_or(HostResourceFailure {
        phase: "extent.work",
        requested: None,
    })?;
    word_count(words)
}

fn spend<'a>(account: &Lane<'a>, phase: &'static str, work: Count) -> Result<(), Stop<'a>> {
    let depth = account.current_depth().map_err(|_| host(account, phase))?;
    spend_at_depth(account, phase, work, depth)
}

fn spend_at_depth<'a>(account: &Lane<'a>, phase: &'static str, work: Count, depth: Count) -> Result<(), Stop<'a>> {
    account
        .admit(
            phase,
            PrimitiveCost {
                work,
                resolver_calls: Count::zero(),
                allocation_request_bytes: Count::zero(),
                storage_reservation_bytes: Count::zero(),
                proposed_depth: depth,
            },
        )?
        .start()
}

fn multiply<'a>(account: &Lane<'a>, phase: &'static str, left: &Count, right: &Count) -> Result<Count, Stop<'a>> {
    let a = word_count(left.logical_width()).map_err(|_| host(account, phase))?;
    let b = word_count(right.logical_width()).map_err(|_| host(account, phase))?;
    let product = a.try_mul(&b).map_err(|_| host(account, phase))?;
    let double = product.try_mul(&Count::from_u64(2)).map_err(|_| host(account, phase))?;
    let work = double
        .try_add(&a)
        .and_then(|value| value.try_add(&b))
        .and_then(|value| value.try_add(&Count::from_u64(1)))
        .map_err(|_| host(account, phase))?;
    spend(account, phase, work)?;
    left.try_mul(right).map_err(|_| host(account, phase))
}

fn malformed<'a>(account: &Lane<'a>, offset: usize) -> Stop<'a> {
    account.fail(OperationFailure::Malformed(Location {
        offset: u64::try_from(offset).ok().map(Count::from_u64),
    }))
}

fn natural<'a>(account: &Lane<'a>, phase: &'static str, left: &Count, right: &Count) -> Result<(), Stop<'a>> {
    let work = natural_work(left, right).map_err(|_| host(account, phase))?;
    spend(account, phase, work)
}

fn assert_backed(end: usize, len: usize) {
    // inv:composition:availability-and-completeness-claims-remain-honest
    assert!(end <= len, "checked extent must end within its input");
}

#[derive(Clone, Copy)]
struct StructuralHead {
    major: u8,
    additional: u8,
    argument: u64,
}

fn structural_head<'a>(
    input: &[u8],
    position: &mut usize,
    depth: usize,
    allow_break: bool,
    account: &Lane<'a>,
) -> Result<StructuralHead, Stop<'a>> {
    let total = word_count(input.len()).map_err(|_| host(account, "extent.head"))?;
    let start = word_count(*position).map_err(|_| host(account, "extent.head"))?;
    let depth = word_count(depth).map_err(|_| host(account, "extent.head"))?;
    spend_at_depth(account, "extent.head.entry", Count::from_u64(4), depth)?;
    natural(account, "extent.head.available", &total, &start)?;
    if *position >= input.len() {
        return Err(malformed(account, input.len()));
    }
    spend(account, "extent.head.lookahead", Count::from_u64(3))?;
    let initial = input.get(*position).copied().ok_or_else(|| malformed(account, input.len()))?;
    let major = initial >> 5;
    let additional = initial & 31;
    if (28..=30).contains(&additional) || (additional == 31 && !((2..=5).contains(&major) || (major == 7 && allow_break))) {
        return Err(malformed(account, *position));
    }
    let span = crate::grammar::head_span(initial);
    natural(account, "extent.head.remaining", &total, &start)?;
    let remaining = total
        .try_sub_known(&start)
        .map_err(|_| host(account, "extent.head.remaining"))?;
    let span_count = word_count(span).map_err(|_| host(account, "extent.head.span"))?;
    natural(account, "extent.head.span", &span_count, &remaining)?;
    if span_count.cmp_exact(&remaining) == Ordering::Greater {
        return Err(malformed(account, input.len()));
    }
    spend(account, "extent.head.read", span_count)?;
    let mut argument = u64::from(additional);
    if span > 1 {
        argument = 0;
        let next = position.checked_add(1).ok_or_else(|| host(account, "extent.head.argument"))?;
        let end = position
            .checked_add(span)
            .ok_or_else(|| host(account, "extent.head.argument"))?;
        let bytes = input.get(next..end).ok_or_else(|| malformed(account, input.len()))?;
        for &octet in bytes {
            let scaled = multiply(
                account,
                "extent.head.fold.multiply",
                &Count::from_u64(argument),
                &Count::from_u64(256),
            )?;
            natural(account, "extent.head.fold.add", &scaled, &Count::from_u64(u64::from(octet)))?;
            argument = argument
                .checked_mul(256)
                .and_then(|value| value.checked_add(u64::from(octet)))
                .ok_or_else(|| host(account, "extent.head.argument"))?;
        }
    }
    natural(
        account,
        "extent.head.advance",
        &start,
        &word_count(span).map_err(|_| host(account, "extent.head"))?,
    )?;
    *position = position
        .checked_add(span)
        .ok_or_else(|| host(account, "extent.head.advance"))?;
    Ok(StructuralHead {
        major,
        additional,
        argument,
    })
}

fn resident_suffix<'a>(input: &[u8], position: &mut usize, length: &Count, account: &Lane<'a>) -> Result<(), Stop<'a>> {
    let total = word_count(input.len()).map_err(|_| host(account, "extent.payload"))?;
    let start = word_count(*position).map_err(|_| host(account, "extent.payload"))?;
    natural(account, "extent.payload.remaining", &total, &start)?;
    let remaining = total.try_sub_known(&start).map_err(|_| host(account, "extent.payload"))?;
    natural(account, "extent.payload.compare", length, &remaining)?;
    if length.cmp_exact(&remaining) == Ordering::Greater {
        return Err(malformed(account, input.len()));
    }
    natural(account, "extent.payload.advance", &start, length)?;
    let end = start.try_add(length).map_err(|_| host(account, "extent.payload"))?;
    *position = end.backed_offset().ok_or_else(|| host(account, "extent.payload"))?;
    Ok(())
}

type BackingSlot = [usize; 16];

// The backing slot is charged 128 logical bytes; its native size must not exceed that span.
const _: () = assert!(std::mem::size_of::<BackingSlot>() <= 128);

fn release_cost() -> PrimitiveCost {
    PrimitiveCost {
        work: Count::from_u64(32),
        resolver_calls: Count::zero(),
        allocation_request_bytes: Count::zero(),
        storage_reservation_bytes: Count::zero(),
        proposed_depth: Count::zero(),
    }
}

fn release_backing(reservation: &mut RetainedReservation<'_>) {
    if let Ok(mut release) = reservation.release_permit(release_cost()) {
        let _ = release.succeeded();
    }
}

struct BackingStack<'lane, 'account> {
    account: &'lane Lane<'account>,
    slots: Vec<BackingSlot>,
    logical_capacity: usize,
    reservation: Option<RetainedReservation<'account>>,
}

impl<'lane, 'account> BackingStack<'lane, 'account> {
    fn new(account: &'lane Lane<'account>) -> Self {
        Self {
            account,
            slots: Vec::new(),
            logical_capacity: 0,
            reservation: None,
        }
    }

    fn append(&mut self, slot: BackingSlot) -> Result<(), Stop<'account>> {
        let length = word_count(self.slots.len()).map_err(|_| host(self.account, "extent.stack"))?;
        let one = Count::from_u64(1);
        natural(self.account, "extent.stack.required", &length, &one)?;
        let required = self
            .slots
            .len()
            .checked_add(1)
            .ok_or_else(|| host(self.account, "extent.stack"))?;
        let capacity = word_count(self.logical_capacity).map_err(|_| host(self.account, "extent.stack"))?;
        natural(
            self.account,
            "extent.stack.fits",
            &word_count(required).map_err(|_| host(self.account, "extent.stack"))?,
            &capacity,
        )?;
        if required > self.logical_capacity {
            let doubled = multiply(self.account, "extent.stack.double", &capacity, &Count::from_u64(2))?;
            natural(
                self.account,
                "extent.stack.choose",
                &word_count(required).map_err(|_| host(self.account, "extent.stack"))?,
                &doubled,
            )?;
            let doubled = self
                .logical_capacity
                .checked_mul(2)
                .ok_or_else(|| host(self.account, "extent.stack"))?;
            let next_capacity = required.max(doubled);
            let move_bytes = self
                .slots
                .len()
                .checked_mul(128)
                .ok_or_else(|| host(self.account, "extent.stack"))?;
            let bytes = multiply(
                self.account,
                "extent.stack.bytes",
                &word_count(next_capacity).map_err(|_| host(self.account, "extent.stack"))?,
                &Count::from_u64(128),
            )?;
            let pending = self
                .account
                .reserve_resource(
                    "extent.stack.request",
                    ReservationKind::Resident,
                    bytes.try_clone().map_err(|_| host(self.account, "extent.stack"))?,
                    PrimitiveCost {
                        work: Count::from_u64(32),
                        resolver_calls: Count::zero(),
                        allocation_request_bytes: bytes,
                        storage_reservation_bytes: Count::zero(),
                        proposed_depth: self.account.current_depth().map_err(|_| host(self.account, "extent.stack"))?,
                    },
                    Counters {
                        work: Count::from_u64(32),
                        ..Counters::zero()
                    },
                )?
                .start()?;
            let mut next = Vec::new();
            if let Err(cause) = perform_admitted_allocation(self.account, "extent.stack.request", "backing", || {
                next.try_reserve_exact(next_capacity).map_err(|_| HostResourceFailure {
                    phase: "extent.stack.backing",
                    requested: None,
                })
            }) {
                return Err(pending.failed(OperationFailure::HostResourceFailure(cause)));
            }
            // The new backing exists once the host request succeeds, so it is acquired before the move;
            // a refused move block then settles that backing through its prepaid release.
            let mut reservation = pending.acquired();
            if let Err(stop) = block_run(self.account, "extent.stack.move", move_bytes, 2) {
                release_backing(&mut reservation);
                return Err(stop);
            }
            next.extend_from_slice(&self.slots);
            let old = std::mem::replace(&mut self.slots, next);
            drop(old);
            if let Some(mut old_reservation) = self.reservation.replace(reservation) {
                release_backing(&mut old_reservation);
            }
            self.logical_capacity = next_capacity;
        }
        block_run(self.account, "extent.stack.append", 128, 2)?;
        self.slots.push(slot);
        Ok(())
    }

    fn pop(&mut self) -> Option<BackingSlot> {
        self.slots.pop()
    }
}

impl Drop for BackingStack<'_, '_> {
    fn drop(&mut self) {
        self.slots.clear();
        if let Some(mut reservation) = self.reservation.take() {
            release_backing(&mut reservation);
        }
    }
}

fn block_run<'a>(account: &Lane<'a>, phase: &'static str, mut bytes: usize, rate: u64) -> Result<(), Stop<'a>> {
    while bytes >= 1024 {
        let work = Count::from_u64(1024)
            .try_mul(&Count::from_u64(rate))
            .map_err(|_| host(account, phase))?;
        spend(account, phase, work)?;
        bytes = bytes.checked_sub(1024).ok_or_else(|| host(account, phase))?;
    }
    if bytes != 0 {
        let work = word_count(bytes)
            .map_err(|_| host(account, phase))?
            .try_mul(&Count::from_u64(rate))
            .map_err(|_| host(account, phase))?;
        spend(account, phase, work)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum FrameKind {
    Array,
    Map,
    IndefArray,
    IndefMap,
    IndefBytes,
    IndefText,
    Tag,
}

#[derive(Clone, Copy)]
struct Frame {
    kind: FrameKind,
    remaining: usize,
    depth: usize,
    phase: usize,
}

impl Frame {
    fn slot(self) -> BackingSlot {
        let kind = match self.kind {
            FrameKind::Array => 0,
            FrameKind::Map => 1,
            FrameKind::IndefArray => 2,
            FrameKind::IndefMap => 3,
            FrameKind::IndefBytes => 4,
            FrameKind::IndefText => 5,
            FrameKind::Tag => 6,
        };
        [
            kind,
            self.remaining,
            self.depth,
            self.phase,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ]
    }

    fn from_slot(slot: BackingSlot) -> Option<Self> {
        let [kind, remaining, depth, phase, ..] = slot;
        let kind = match kind {
            0 => FrameKind::Array,
            1 => FrameKind::Map,
            2 => FrameKind::IndefArray,
            3 => FrameKind::IndefMap,
            4 => FrameKind::IndefBytes,
            5 => FrameKind::IndefText,
            6 => FrameKind::Tag,
            _ => return None,
        };
        Some(Self {
            kind,
            remaining,
            depth,
            phase,
        })
    }
}

fn lower_bound<'a>(
    input: &[u8],
    position: usize,
    declared: &Count,
    kind: ContainerKind,
    account: &Lane<'a>,
) -> Result<usize, Stop<'a>> {
    let obligations = if kind == ContainerKind::Map {
        multiply(account, "extent.container.obligations", declared, &Count::from_u64(2))?
    } else {
        declared.try_clone().map_err(|_| host(account, "extent.container"))?
    };
    let total = word_count(input.len()).map_err(|_| host(account, "extent.container"))?;
    let start = word_count(position).map_err(|_| host(account, "extent.container"))?;
    natural(account, "extent.container.remaining", &total, &start)?;
    let remaining = total.try_sub_known(&start).map_err(|_| host(account, "extent.container"))?;
    natural(account, "extent.container.compare", &obligations, &remaining)?;
    if obligations.cmp_exact(&remaining) == Ordering::Greater {
        return Err(malformed(account, input.len()));
    }
    obligations.backed_offset().ok_or_else(|| host(account, "extent.container"))
}

fn child_frame<'a>(
    input: &[u8],
    position: &mut usize,
    head: StructuralHead,
    depth: usize,
    account: &Lane<'a>,
) -> Result<Option<Frame>, Stop<'a>> {
    match (head.major, head.additional) {
        (2 | 3, 31) => Ok(Some(Frame {
            kind: if head.major == 2 {
                FrameKind::IndefBytes
            } else {
                FrameKind::IndefText
            },
            remaining: 0,
            depth,
            phase: 0,
        })),
        (2 | 3, _) => {
            resident_suffix(input, position, &Count::from_u64(head.argument), account)?;
            spend(account, "extent.container.child.exit", Count::from_u64(1))?;
            Ok(None)
        }
        (4 | 5, 31) => Ok(Some(Frame {
            kind: if head.major == 4 {
                FrameKind::IndefArray
            } else {
                FrameKind::IndefMap
            },
            remaining: 0,
            depth,
            phase: 0,
        })),
        (4 | 5, _) => {
            let kind = if head.major == 4 {
                ContainerKind::Array
            } else {
                ContainerKind::Map
            };
            let remaining = lower_bound(input, *position, &Count::from_u64(head.argument), kind, account)?;
            let frame = Frame {
                kind: if head.major == 4 { FrameKind::Array } else { FrameKind::Map },
                remaining,
                depth,
                phase: 0,
            };
            if remaining == 0 {
                natural(account, "extent.container.empty", &Count::zero(), &Count::zero())?;
                spend(account, "extent.container.empty.exit", Count::from_u64(1))?;
                Ok(None)
            } else {
                Ok(Some(frame))
            }
        }
        (6, _) => Ok(Some(Frame {
            kind: FrameKind::Tag,
            remaining: 1,
            depth,
            phase: 0,
        })),
        (7, 31) => Err(malformed(account, *position)),
        _ => {
            spend(account, "extent.container.child.exit", Count::from_u64(1))?;
            Ok(None)
        }
    }
}

fn next_frame<'a>(stack: &mut BackingStack<'_, 'a>, account: &Lane<'a>) -> Result<Option<Frame>, Stop<'a>> {
    stack
        .pop()
        .map(|slot| {
            Frame::from_slot(slot).ok_or_else(|| {
                account.fail(OperationFailure::AdapterContractViolation(crate::account::AdapterFailure {
                    adapter: "extent",
                    phase: "stack.frame",
                }))
            })
        })
        .transpose()
}

enum IndefiniteStep {
    Continue,
    Complete,
    Descend(Frame),
}

fn indefinite_step<'a>(
    frame: &mut Frame,
    input: &[u8],
    position: &mut usize,
    account: &Lane<'a>,
) -> Result<IndefiniteStep, Stop<'a>> {
    spend(account, "extent.indef.index", Count::from_u64(1))?;
    let total = word_count(input.len()).map_err(|_| host(account, "extent.indef.peek"))?;
    let current = word_count(*position).map_err(|_| host(account, "extent.indef.peek"))?;
    natural(account, "extent.indef.peek.compare", &total, &current)?;
    if *position >= input.len() {
        return Err(malformed(account, input.len()));
    }
    block_run(account, "extent.indef.peek.read", 1, 2)?;
    let is_break = input.get(*position).is_some_and(|byte| *byte == 0xff);
    let child_depth = if is_break {
        frame.depth
    } else {
        frame
            .depth
            .checked_add(1)
            .ok_or_else(|| host(account, "extent.indef.depth"))?
    };
    let head = structural_head(input, position, child_depth, is_break, account)?;
    if is_break {
        if matches!(frame.kind, FrameKind::IndefMap) && frame.phase == 1 {
            return Err(malformed(account, *position));
        }
        spend(account, "extent.indef.exit", Count::from_u64(1))?;
        return Ok(IndefiniteStep::Complete);
    }
    match frame.kind {
        FrameKind::IndefBytes | FrameKind::IndefText => {
            let expected = if matches!(frame.kind, FrameKind::IndefBytes) { 2 } else { 3 };
            if head.major != expected || head.additional == 31 {
                return Err(malformed(account, *position));
            }
            resident_suffix(input, position, &Count::from_u64(head.argument), account)?;
            spend(account, "extent.indef.chunk.exit", Count::from_u64(1))?;
            Ok(IndefiniteStep::Continue)
        }
        FrameKind::IndefArray | FrameKind::IndefMap => {
            if matches!(frame.kind, FrameKind::IndefMap) {
                frame.phase = usize::from(frame.phase == 0);
            }
            child_frame(input, position, head, child_depth, account)
                .map(|child| child.map_or(IndefiniteStep::Continue, IndefiniteStep::Descend))
        }
        _ => Ok(IndefiniteStep::Continue),
    }
}

/// Prove the full structural backing of one definite container from an input-bound cursor.
///
/// # Errors
/// Returns the selected lane's stop on malformed backing, exhaustion or host failure.
pub fn check_container<'input, 'a>(
    cursor: ExtentCursor<'input>,
    declared: &Count,
    kind: ContainerKind,
    account: &Lane<'a>,
) -> Result<CheckedExtent<'input>, Stop<'a>> {
    spend_at_depth(account, "extent.container.entry", Count::from_u64(4), Count::from_u64(1))?;
    let remaining = lower_bound(cursor.input, cursor.start, declared, kind, account)?;
    let mut frame = Frame {
        kind: if kind == ContainerKind::Array {
            FrameKind::Array
        } else {
            FrameKind::Map
        },
        remaining,
        depth: 1,
        phase: 0,
    };
    let mut position = cursor.start;
    let mut stack = BackingStack::new(account);
    loop {
        match frame.kind {
            FrameKind::Array | FrameKind::Map => {
                let count = word_count(frame.remaining).map_err(|_| host(account, "extent.container.loop"))?;
                natural(account, "extent.container.loop.test", &count, &Count::zero())?;
                if frame.remaining == 0 {
                    spend(account, "extent.container.exit", Count::from_u64(1))?;
                    if let Some(parent) = next_frame(&mut stack, account)? {
                        frame = parent;
                        continue;
                    }
                    break;
                }
                natural(account, "extent.container.loop.decrement", &count, &Count::from_u64(1))?;
                frame.remaining = frame
                    .remaining
                    .checked_sub(1)
                    .ok_or_else(|| host(account, "extent.container.loop"))?;
                spend(account, "extent.container.loop.index", Count::from_u64(1))?;
                let child_depth = frame
                    .depth
                    .checked_add(1)
                    .ok_or_else(|| host(account, "extent.container.depth"))?;
                let head = structural_head(cursor.input, &mut position, child_depth, false, account)?;
                if let Some(child) = child_frame(cursor.input, &mut position, head, child_depth, account)? {
                    stack.append(frame.slot())?;
                    frame = child;
                }
            }
            FrameKind::IndefArray | FrameKind::IndefMap | FrameKind::IndefBytes | FrameKind::IndefText => {
                match indefinite_step(&mut frame, cursor.input, &mut position, account)? {
                    IndefiniteStep::Continue => {}
                    IndefiniteStep::Descend(child) => {
                        stack.append(frame.slot())?;
                        frame = child;
                    }
                    IndefiniteStep::Complete => {
                        if let Some(parent) = next_frame(&mut stack, account)? {
                            frame = parent;
                            continue;
                        }
                        break;
                    }
                }
            }
            FrameKind::Tag => {
                if frame.remaining == 0 {
                    spend(account, "extent.tag.exit", Count::from_u64(1))?;
                    if let Some(parent) = next_frame(&mut stack, account)? {
                        frame = parent;
                        continue;
                    }
                    break;
                }
                frame.remaining = 0;
                let child_depth = frame.depth.checked_add(1).ok_or_else(|| host(account, "extent.tag.depth"))?;
                let head = structural_head(cursor.input, &mut position, child_depth, false, account)?;
                if let Some(child) = child_frame(cursor.input, &mut position, head, child_depth, account)? {
                    stack.append(frame.slot())?;
                    frame = child;
                }
            }
        }
    }
    let magnitude = declared.try_clone().map_err(|_| host(account, "extent.container.result"))?;
    assert_backed(position, cursor.input.len());
    Ok(CheckedExtent {
        cursor,
        magnitude,
        end: position,
    })
}

/// Check that a resident payload has the full declared backing.
///
/// # Panics
/// Panics only if the private checked construction violates its backing proof,
/// which valid input and account admissions cannot arrange.
///
/// # Errors
/// Returns the borrowed account stop on exhaustion, missing backing or host failure.
pub fn check_resident<'input, 'a>(
    cursor: ExtentCursor<'input>,
    declared: &Count,
    account: &Lane<'a>,
) -> Result<CheckedExtent<'input>, Stop<'a>> {
    let total = word_count(cursor.input.len()).map_err(|_| host(account, "extent.resident"))?;
    let start = word_count(cursor.start).map_err(|_| host(account, "extent.resident"))?;
    spend(account, "extent.resident.entry", Count::from_u64(4))?;
    natural(account, "extent.resident.remaining", &total, &start)?;
    let remaining = total.try_sub_known(&start).map_err(|_| host(account, "extent.resident"))?;
    natural(account, "extent.resident.compare", declared, &remaining)?;
    if declared.cmp_exact(&remaining) == Ordering::Greater {
        return Err(account.fail(OperationFailure::Malformed(Location { offset: Some(total) })));
    }
    natural(account, "extent.resident.end", &start, declared)?;
    let end = start.try_add(declared).map_err(|_| host(account, "extent.resident"))?;
    let end = end.backed_offset().ok_or_else(|| host(account, "extent.resident"))?;
    let magnitude = declared.try_clone().map_err(|_| host(account, "extent.resident"))?;
    spend(account, "extent.resident.exit", Count::from_u64(1))?;
    assert_backed(end, cursor.input.len());
    Ok(CheckedExtent { cursor, magnitude, end })
}

/// Compare an exact external prefix claim with its exact available magnitude.
///
/// # Errors
/// Returns the borrowed stop on exhaustion or missing backing.
pub fn check_prefix<'a>(declared: &Count, available: &Count, account: &Lane<'a>) -> Result<(), Stop<'a>> {
    spend(account, "extent.prefix.entry", Count::from_u64(4))?;
    natural(account, "extent.prefix.compare", declared, available)?;
    if declared.cmp_exact(available) == Ordering::Greater {
        return Err(account.fail(OperationFailure::Malformed(Location { offset: None })));
    }
    spend(account, "extent.prefix.exit", Count::from_u64(1))
}

/// Compare a received stream count only when the source has ended.
///
/// # Errors
/// Returns the borrowed stop on exhaustion or a completed short stream.
pub fn check_stream<'a>(
    received: &Count,
    end_of_input: bool,
    declared: &Count,
    account: &Lane<'a>,
) -> Result<StreamExtent, Stop<'a>> {
    spend(account, "extent.stream.entry", Count::from_u64(4))?;
    spend(account, "extent.stream.end-flag", Count::from_u64(1))?;
    if !end_of_input {
        spend(account, "extent.stream.exit", Count::from_u64(1))?;
        return Ok(StreamExtent::Incomplete);
    }
    natural(account, "extent.stream.compare", received, declared)?;
    if received.cmp_exact(declared) == Ordering::Less {
        return Err(account.fail(OperationFailure::Malformed(Location { offset: None })));
    }
    spend(account, "extent.stream.exit", Count::from_u64(1))?;
    Ok(StreamExtent::Backed)
}

#[cfg(test)]
mod tests {
    use super::{
        ContainerKind, ExtentCursor, StreamExtent, assert_backed, check_container, check_prefix, check_resident, check_stream,
    };
    use crate::account::{Allowance, Ceilings, Count, FailureClass, Lane, LaneAccount, begin, defaults_v0};
    #[cfg(feature = "test-support")]
    use crate::test_support::{AccountProbe, AllocationPlan, EventKind, Site};

    fn work(account: &Lane<'_>) -> Result<Count, &'static str> {
        account
            .snapshot()
            .map(|usage| usage.spent_or_peak.work)
            .map_err(|_| "snapshot backing")
    }

    fn assert_container_cuts(input: &[u8], cuts: &[(u64, u64, u64)]) -> Result<(), &'static str> {
        for &(ceiling, spent, requested_bytes) in cuts {
            let mut limits = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            let stop = check_container(
                ExtentCursor::new(input, 1).map_err(|_| "cursor")?,
                &Count::from_u64(1),
                ContainerKind::Array,
                &account,
            )
            .err()
            .ok_or("expected admission cut")?;
            assert_eq!(stop.class(), FailureClass::Exhausted, "ceiling {ceiling}");
            let usage = account.snapshot().map_err(|_| "snapshot")?;
            assert_eq!(usage.spent_or_peak.work, Count::from_u64(spent), "ceiling {ceiling}");
            assert_eq!(
                usage.spent_or_peak.allocation_request_bytes,
                Count::from_u64(requested_bytes),
                "ceiling {ceiling}"
            );
            assert_eq!(
                usage.allocation_requests,
                Count::from_u64(u64::from(requested_bytes == 128)),
                "ceiling {ceiling}"
            );
            assert_eq!(usage.live_buffer_bytes, Count::zero(), "ceiling {ceiling}");
            assert_eq!(usage.held.work, Count::zero(), "ceiling {ceiling}");
        }
        Ok(())
    }

    fn assert_container_exact_fit(input: &[u8], ceiling: u64) -> Result<(), &'static str> {
        let mut limits = defaults_v0();
        limits.work = Count::from_u64(ceiling);
        let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
        let account = owner.root().ok_or("root")?;
        let checked = check_container(
            ExtentCursor::new(input, 1).map_err(|_| "cursor")?,
            &Count::from_u64(1),
            ContainerKind::Array,
            &account,
        )
        .map_err(|_| "exact fit must succeed")?;
        assert_eq!(checked.end(), input.len());
        assert_eq!(work(&account)?, Count::from_u64(ceiling));
        Ok(())
    }

    /// ´test:unit:empty-container-backing-vectors´
    #[test]
    fn empty_container_backing_vectors() -> Result<(), &'static str> {
        for (kind, expected) in [(ContainerKind::Array, 2_571), (ContainerKind::Map, 3_088)] {
            let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
            let account = owner.root().ok_or("root")?;
            let checked = check_container(
                ExtentCursor::new(&[], 0).map_err(|_| "cursor")?,
                &Count::zero(),
                kind,
                &account,
            )
            .map_err(|_| "container")?;
            assert_eq!(checked.end(), 0);
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        Ok(())
    }

    /// ´test:unit:nested-backing-literal-vector´
    #[test]
    fn nested_backing_literal_vector() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let account = owner.root().ok_or("root")?;
        let input = [0x81, 0x81, 0x00];
        let checked = check_container(
            ExtentCursor::new(&input, 1).map_err(|_| "cursor")?,
            &Count::from_u64(1),
            ContainerKind::Array,
            &account,
        )
        .map_err(|_| "container")?;
        assert_eq!(checked.end(), 3);
        let usage = account.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(usage.spent_or_peak.work, Count::from_u64(19_853));
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(128));
        assert_eq!(usage.live_buffer_bytes, Count::zero());
        Ok(())
    }

    /// ´test:unit:nested-backing-every-admission-cut´
    #[test]
    fn nested_backing_every_admission_cut() -> Result<(), &'static str> {
        // Each row is the one-short ceiling, spent work after cleanup, and started request bytes.
        let cuts = [
            (515, 0, 0),
            (1_029, 516, 0),
            (1_543, 1_030, 0),
            (2_057, 1_544, 0),
            (2_571, 2_058, 0),
            (3_084, 2_572, 0),
            (3_600, 3_085, 0),
            (4_114, 3_601, 0),
            (4_629, 4_115, 0),
            (5_143, 4_630, 0),
            (5_657, 5_144, 0),
            (6_170, 5_658, 0),
            (6_684, 6_171, 0),
            (7_198, 6_685, 0),
            (7_712, 7_199, 0),
            (8_226, 7_713, 0),
            (8_740, 8_227, 0),
            (9_257, 8_741, 0),
            (9_771, 9_258, 0),
            (10_288, 9_772, 0),
            (10_832, 10_289, 0),
            (11_376, 10_801, 0),
            (12_144, 11_377, 128),
            (12_658, 12_145, 128),
            (13_172, 12_659, 128),
            (13_685, 13_173, 128),
            (14_201, 13_686, 128),
            (14_715, 14_202, 128),
            (15_230, 14_716, 128),
            (15_744, 15_231, 128),
            (16_258, 15_745, 128),
            (16_771, 16_259, 128),
            (17_285, 16_772, 128),
            (17_798, 17_286, 128),
            (18_312, 17_799, 128),
            (18_825, 18_313, 128),
            (19_339, 18_826, 128),
            (19_852, 19_340, 128),
        ];
        assert_container_cuts(&[0x81, 0x81, 0x00], &cuts)?;
        assert_container_exact_fit(&[0x81, 0x81, 0x00], 19_853)
    }

    /// ´test:unit:indefinite-child-backing-vectors´
    #[test]
    fn indefinite_child_backing_vectors() -> Result<(), &'static str> {
        for (input, expected) in [
            (&[0x81, 0x9f, 0x00, 0xff][..], 23_452),
            (&[0x81, 0xbf, 0xff][..], 17_798),
            (&[0x81, 0x5f, 0x41, 0x61, 0xff][..], 24_994),
        ] {
            let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
            let account = owner.root().ok_or("root")?;
            let checked = check_container(
                ExtentCursor::new(input, 1).map_err(|_| "cursor")?,
                &Count::from_u64(1),
                ContainerKind::Array,
                &account,
            )
            .map_err(|_| "container")?;
            assert_eq!(checked.end(), input.len());
            let usage = account.snapshot().map_err(|_| "snapshot")?;
            assert_eq!(usage.spent_or_peak.work, Count::from_u64(expected));
            assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(128));
            assert_eq!(usage.live_buffer_bytes, Count::zero());
        }
        Ok(())
    }

    /// ´test:unit:indefinite-array-every-admission-cut´
    #[test]
    fn indefinite_array_every_admission_cut() -> Result<(), &'static str> {
        let cuts = [
            (515, 0, 0),
            (1_029, 516, 0),
            (1_543, 1_030, 0),
            (2_057, 1_544, 0),
            (2_571, 2_058, 0),
            (3_084, 2_572, 0),
            (3_600, 3_085, 0),
            (4_114, 3_601, 0),
            (4_629, 4_115, 0),
            (5_143, 4_630, 0),
            (5_657, 5_144, 0),
            (6_170, 5_658, 0),
            (6_684, 6_171, 0),
            (7_198, 6_685, 0),
            (7_712, 7_199, 0),
            (8_229, 7_713, 0),
            (8_743, 8_230, 0),
            (9_260, 8_744, 0),
            (9_804, 9_261, 0),
            (10_348, 9_773, 0),
            (11_116, 10_349, 128),
            (11_629, 11_117, 128),
            (12_143, 11_630, 128),
            (12_657, 12_144, 128),
            (13_173, 12_658, 128),
            (13_687, 13_174, 128),
            (14_202, 13_688, 128),
            (14_716, 14_203, 128),
            (15_230, 14_717, 128),
            (15_743, 15_231, 128),
            (16_257, 15_744, 128),
            (16_770, 16_258, 128),
            (17_283, 16_771, 128),
            (17_797, 17_284, 128),
            (18_311, 17_798, 128),
            (18_827, 18_312, 128),
            (19_341, 18_828, 128),
            (19_856, 19_342, 128),
            (20_370, 19_857, 128),
            (20_884, 20_371, 128),
            (21_397, 20_885, 128),
            (21_911, 21_398, 128),
            (22_424, 21_912, 128),
            (22_938, 22_425, 128),
            (23_451, 22_939, 128),
        ];
        assert_container_cuts(&[0x81, 0x9f, 0x00, 0xff], &cuts)?;
        assert_container_exact_fit(&[0x81, 0x9f, 0x00, 0xff], 23_452)
    }

    /// ´test:unit:indefinite-map-every-admission-cut´
    #[test]
    fn indefinite_map_every_admission_cut() -> Result<(), &'static str> {
        let cuts = [
            (515, 0, 0),
            (1_029, 516, 0),
            (1_543, 1_030, 0),
            (2_057, 1_544, 0),
            (2_571, 2_058, 0),
            (3_084, 2_572, 0),
            (3_600, 3_085, 0),
            (4_114, 3_601, 0),
            (4_629, 4_115, 0),
            (5_143, 4_630, 0),
            (5_657, 5_144, 0),
            (6_170, 5_658, 0),
            (6_684, 6_171, 0),
            (7_198, 6_685, 0),
            (7_712, 7_199, 0),
            (8_229, 7_713, 0),
            (8_743, 8_230, 0),
            (9_260, 8_744, 0),
            (9_804, 9_261, 0),
            (10_348, 9_773, 0),
            (11_116, 10_349, 128),
            (11_629, 11_117, 128),
            (12_143, 11_630, 128),
            (12_657, 12_144, 128),
            (13_173, 12_658, 128),
            (13_687, 13_174, 128),
            (14_202, 13_688, 128),
            (14_716, 14_203, 128),
            (15_230, 14_717, 128),
            (15_743, 15_231, 128),
            (16_257, 15_744, 128),
            (16_770, 16_258, 128),
            (17_284, 16_771, 128),
            (17_797, 17_285, 128),
        ];
        assert_container_cuts(&[0x81, 0xbf, 0xff], &cuts)?;
        assert_container_exact_fit(&[0x81, 0xbf, 0xff], 17_798)
    }

    /// ´test:unit:indefinite-string-every-admission-cut´
    #[test]
    fn indefinite_string_every_admission_cut() -> Result<(), &'static str> {
        let cuts = [
            (515, 0, 0),
            (1_029, 516, 0),
            (1_543, 1_030, 0),
            (2_057, 1_544, 0),
            (2_571, 2_058, 0),
            (3_084, 2_572, 0),
            (3_600, 3_085, 0),
            (4_114, 3_601, 0),
            (4_629, 4_115, 0),
            (5_143, 4_630, 0),
            (5_657, 5_144, 0),
            (6_170, 5_658, 0),
            (6_684, 6_171, 0),
            (7_198, 6_685, 0),
            (7_712, 7_199, 0),
            (8_229, 7_713, 0),
            (8_743, 8_230, 0),
            (9_260, 8_744, 0),
            (9_804, 9_261, 0),
            (10_348, 9_773, 0),
            (11_116, 10_349, 128),
            (11_629, 11_117, 128),
            (12_143, 11_630, 128),
            (12_657, 12_144, 128),
            (13_173, 12_658, 128),
            (13_687, 13_174, 128),
            (14_202, 13_688, 128),
            (14_716, 14_203, 128),
            (15_230, 14_717, 128),
            (15_743, 15_231, 128),
            (16_257, 15_744, 128),
            (16_771, 16_258, 128),
            (17_285, 16_772, 128),
            (17_799, 17_286, 128),
            (18_312, 17_800, 128),
            (18_825, 18_313, 128),
            (19_339, 18_826, 128),
            (19_853, 19_340, 128),
            (20_369, 19_854, 128),
            (20_883, 20_370, 128),
            (21_398, 20_884, 128),
            (21_912, 21_399, 128),
            (22_426, 21_913, 128),
            (22_939, 22_427, 128),
            (23_453, 22_940, 128),
            (23_966, 23_454, 128),
            (24_480, 23_967, 128),
            (24_993, 24_481, 128),
        ];
        assert_container_cuts(&[0x81, 0x5f, 0x41, 0x61, 0xff], &cuts)?;
        assert_container_exact_fit(&[0x81, 0x5f, 0x41, 0x61, 0xff], 24_994)
    }

    /// ´test:unit:malformed-indefinite-backing-vectors´
    #[test]
    fn malformed_indefinite_backing_vectors() -> Result<(), &'static str> {
        for (input, expected) in [
            (&[0x81, 0xbf, 0x00, 0xff][..], 21_912),
            (&[0x81, 0x9f, 0x00][..], 17_798),
            (&[0x81, 0x5f, 0x01, 0xff][..], 16_258),
        ] {
            let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
            let account = owner.root().ok_or("root")?;
            let stopped = check_container(
                ExtentCursor::new(input, 1).map_err(|_| "cursor")?,
                &Count::from_u64(1),
                ContainerKind::Array,
                &account,
            )
            .err()
            .ok_or("expected malformed")?;
            assert_eq!(stopped.class(), FailureClass::Malformed);
            let usage = account.snapshot().map_err(|_| "snapshot")?;
            assert_eq!(usage.spent_or_peak.work, Count::from_u64(expected));
            assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(128));
            assert_eq!(usage.live_buffer_bytes, Count::zero());
        }
        Ok(())
    }

    /// ´test:unit:nested-depth-cut-retains-stack-release´
    #[test]
    fn nested_depth_cut_retains_stack_release() -> Result<(), &'static str> {
        let mut limits = defaults_v0();
        limits.depth = Count::from_u64(2);
        let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
        let account = owner.root().ok_or("root")?;
        let input = [0x81, 0x81, 0x00];
        let stop = check_container(
            ExtentCursor::new(&input, 1).map_err(|_| "cursor")?,
            &Count::from_u64(1),
            ContainerKind::Array,
            &account,
        )
        .err()
        .ok_or("expected depth refusal")?;
        assert_eq!(stop.class(), FailureClass::Exhausted);
        let usage = account.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(usage.spent_or_peak.work, Count::from_u64(13_686));
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(128));
        assert_eq!(usage.live_buffer_bytes, Count::zero());
        Ok(())
    }

    /// ´test:unit:root-depth-cut-precedes-work´
    #[test]
    fn root_depth_cut_precedes_work() -> Result<(), &'static str> {
        let mut limits = defaults_v0();
        limits.depth = Count::zero();
        let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
        let account = owner.root().ok_or("root")?;
        let stop = check_container(
            ExtentCursor::new(&[], 0).map_err(|_| "cursor")?,
            &Count::zero(),
            ContainerKind::Array,
            &account,
        )
        .err()
        .ok_or("expected depth refusal")?;
        assert_eq!(stop.class(), FailureClass::Exhausted);
        assert_eq!(work(&account)?, Count::zero());
        Ok(())
    }

    /// ´test:unit:empty-container-admission-cuts´
    #[test]
    fn empty_container_admission_cuts() -> Result<(), &'static str> {
        for (ceiling, expected) in [(515, 0), (1_029, 516), (1_543, 1_030), (2_057, 1_544), (2_570, 2_058)] {
            let mut limits: Ceilings = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            let stop = check_container(
                ExtentCursor::new(&[], 0).map_err(|_| "cursor")?,
                &Count::zero(),
                ContainerKind::Array,
                &account,
            )
            .err()
            .ok_or("expected admission cut")?;
            assert_eq!(stop.class(), FailureClass::Exhausted);
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        Ok(())
    }

    /// ´test:unit:stack-first-request-and-close-vector´
    #[test]
    fn stack_first_request_and_close_vector() -> Result<(), &'static str> {
        let mut limits = defaults_v0();
        limits.work = Count::from_u64(12_626);
        let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
        let account = owner.root().ok_or("root")?;
        let input = [0x81, 0x81, 0x00];
        let stop = check_container(
            ExtentCursor::new(&input, 1).map_err(|_| "cursor")?,
            &Count::from_u64(1),
            ContainerKind::Array,
            &account,
        )
        .err()
        .ok_or("expected cut after stack append")?;
        assert_eq!(stop.class(), FailureClass::Exhausted);
        let usage = account.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(usage.spent_or_peak.work, Count::from_u64(12_145));
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(128));
        assert_eq!(usage.live_buffer_bytes, Count::zero());
        Ok(())
    }

    /// ´test:unit:stack-physical-failure-selected-site´
    #[cfg(feature = "test-support")]
    #[test]
    fn stack_physical_failure_selected_site() -> Result<(), &'static str> {
        let site = Site {
            owner: "pn-cbor-serde",
            operation: "extent.stack.request",
            point: "backing",
        };
        let mut context = begin(Some(Allowance::Unbounded));
        let mut probe = AccountProbe::attach(&mut context, 256).map_err(|_| "attach")?;
        let mut owner = LaneAccount::new(context);
        let account = owner.root().ok_or("root")?;
        let mut plan = AllocationPlan::new();
        plan.fail_at(site, 1).map_err(|_| "select")?;
        let _scope = plan.install(&mut probe).map_err(|_| "install")?;
        let stop = check_container(
            ExtentCursor::new(&[0x81, 0x81, 0x00], 1).map_err(|_| "cursor")?,
            &Count::from_u64(1),
            ContainerKind::Array,
            &account,
        )
        .err()
        .ok_or("selected request must fail")?;
        assert_eq!(stop.class(), FailureClass::HostResourceFailure);
        let snapshot = probe.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(snapshot.usage.spent_or_peak.work, Count::from_u64(11_345));
        assert_eq!(snapshot.usage.spent_or_peak.allocation_request_bytes, Count::from_u64(128));
        assert_eq!(snapshot.usage.allocation_requests, Count::from_u64(1));
        assert_eq!(snapshot.usage.held.work, Count::zero());
        assert_eq!(snapshot.usage.live_buffer_bytes, Count::zero());
        let events = probe.events().map_err(|_| "events")?;
        let physical: Vec<_> = events
            .iter()
            .filter(|event| event.site == site)
            .map(|event| event.kind)
            .collect();
        assert_eq!(
            physical,
            [
                EventKind::AdmissionRequested,
                EventKind::Admitted,
                EventKind::ActionStarted,
                EventKind::ActionFailed,
            ]
        );
        Ok(())
    }

    /// ´test:unit:external-extent-admission-cuts´
    #[test]
    fn external_extent_admission_cuts() -> Result<(), &'static str> {
        for (ceiling, expected) in [(515, 0), (1_029, 516), (1_542, 1_030)] {
            let mut limits = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            assert!(check_prefix(&Count::from_u64(2), &Count::from_u64(3), &account).is_err());
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        for (ceiling, expected) in [(515, 0), (1_028, 516), (1_541, 1_029)] {
            let mut limits = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            assert!(check_stream(&Count::from_u64(2), false, &Count::from_u64(3), &account).is_err());
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        for (ceiling, expected) in [(515, 0), (1_028, 516), (1_542, 1_029), (2_055, 1_543)] {
            let mut limits = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            assert!(check_stream(&Count::from_u64(3), true, &Count::from_u64(2), &account).is_err());
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        Ok(())
    }

    /// ´test:unit:resident-and-map-admission-cuts´
    #[test]
    fn resident_and_map_admission_cuts() -> Result<(), &'static str> {
        for (ceiling, expected) in [(515, 0), (1_029, 516), (1_543, 1_030), (2_057, 1_544), (2_570, 2_058)] {
            let mut limits = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            assert!(
                check_resident(
                    ExtentCursor::new(&[1, 2, 3], 0).map_err(|_| "cursor")?,
                    &Count::from_u64(3),
                    &account,
                )
                .is_err()
            );
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        for (ceiling, expected) in [
            (515, 0),
            (1_032, 516),
            (1_546, 1_033),
            (2_060, 1_547),
            (2_574, 2_061),
            (3_087, 2_575),
        ] {
            let mut limits = defaults_v0();
            limits.work = Count::from_u64(ceiling);
            let mut owner = LaneAccount::new(begin(Some(Allowance::Bounded(limits))));
            let account = owner.root().ok_or("root")?;
            assert!(
                check_container(
                    ExtentCursor::new(&[], 0).map_err(|_| "cursor")?,
                    &Count::zero(),
                    ContainerKind::Map,
                    &account,
                )
                .is_err()
            );
            assert_eq!(work(&account)?, Count::from_u64(expected));
        }
        Ok(())
    }

    /// ´test:unit:resident-three-literal-vector´
    #[test]
    fn resident_three_literal_vector() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let account = owner.root().ok_or("root")?;
        let cursor = ExtentCursor::new(&[1, 2, 3], 0).map_err(|_| "cursor")?;
        let checked = check_resident(cursor, &Count::from_u64(3), &account).map_err(|_| "resident check")?;
        assert_eq!(checked.start(), 0);
        assert_eq!(checked.end(), 3);
        assert_eq!(work(&account)?, Count::from_u64(2_571));
        Ok(())
    }

    /// ´test:unit:resident-short-literal-vector´
    #[test]
    fn resident_short_literal_vector() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let account = owner.root().ok_or("root")?;
        let cursor = ExtentCursor::new(&[1, 2], 0).map_err(|_| "cursor")?;
        let stopped = check_resident(cursor, &Count::from_u64(3), &account)
            .err()
            .ok_or("missing refusal")?;
        assert_eq!(stopped.class(), FailureClass::Malformed);
        assert_eq!(work(&account)?, Count::from_u64(1_544));
        Ok(())
    }

    /// ´test:unit:prefix-and-stream-literal-vectors´
    #[test]
    fn prefix_and_stream_literal_vectors() -> Result<(), &'static str> {
        let mut prefix_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let prefix = prefix_owner.root().ok_or("prefix root")?;
        check_prefix(&Count::from_u64(2), &Count::from_u64(3), &prefix).map_err(|_| "prefix")?;
        assert_eq!(work(&prefix)?, Count::from_u64(1_543));

        let mut short_prefix_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let short_prefix = short_prefix_owner.root().ok_or("short prefix root")?;
        let refusal = check_prefix(&Count::from_u64(3), &Count::from_u64(2), &short_prefix)
            .err()
            .ok_or("missing prefix refusal")?;
        assert_eq!(refusal.class(), FailureClass::Malformed);
        assert_eq!(work(&short_prefix)?, Count::from_u64(1_030));

        let mut open_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let open = open_owner.root().ok_or("open root")?;
        assert_eq!(
            check_stream(&Count::from_u64(2), false, &Count::from_u64(3), &open).map_err(|_| "open stream")?,
            StreamExtent::Incomplete
        );
        assert_eq!(work(&open)?, Count::from_u64(1_542));

        let mut short_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let short = short_owner.root().ok_or("short root")?;
        let stopped = check_stream(&Count::from_u64(2), true, &Count::from_u64(3), &short)
            .err()
            .ok_or("missing short stream refusal")?;
        assert_eq!(stopped.class(), FailureClass::Malformed);
        assert_eq!(work(&short)?, Count::from_u64(1_543));

        let mut complete_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let complete = complete_owner.root().ok_or("complete root")?;
        assert_eq!(
            check_stream(&Count::from_u64(3), true, &Count::from_u64(2), &complete).map_err(|_| "completed stream")?,
            StreamExtent::Backed
        );
        assert_eq!(work(&complete)?, Count::from_u64(2_056));
        Ok(())
    }

    /// ´test:unit:broken-checked-extent-assertion´
    #[test]
    #[should_panic(expected = "checked extent must end within its input")]
    fn broken_checked_extent_assertion() {
        assert_backed(3, 2);
    }
}
