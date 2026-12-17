//! One cumulative logical account for admitted CBOR work.

#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

#[cfg(feature = "test-support")]
use std::cell::Cell;
use std::cell::{Ref, RefCell, RefMut};
use std::cmp::Ordering;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

pub use crate::count::{Count, CountInputFailure, HostResourceFailure};

/// A caller's finite or unbounded allowance selection.
#[derive(Debug, Eq, PartialEq)]
// Justified: The frozen public allowance carries finite ceilings directly without a fallible box request.
#[expect(
    clippy::large_enum_variant,
    reason = "The frozen public selection carries Ceilings directly without a fallible box allocation."
)]
pub enum Allowance {
    /// Apply these five exact ceilings.
    Bounded(Ceilings),
    /// Continue counting without finite ceilings.
    Unbounded,
}

/// Exact finite limits in each account dimension.
#[derive(Debug, Eq, PartialEq)]
pub struct Ceilings {
    /// Maximum cumulative work.
    pub work: Count,
    /// Maximum resolver invocations.
    pub resolver_calls: Count,
    /// Maximum cumulative allocation requests.
    pub allocation_request_bytes: Count,
    /// Maximum cumulative storage reservations.
    pub storage_reservation_bytes: Count,
    /// Maximum semantic depth.
    pub depth: Count,
}

/// The origin of the root's allowance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection {
    /// Finite defaults selected by absence.
    DefaultsV0,
    /// Explicit finite ceilings.
    ExplicitBounded,
    /// Explicitly unbounded counting.
    ExplicitUnbounded,
}

/// Five logical quantities charged or held together.
#[derive(Debug, Eq, PartialEq)]
pub struct Counters {
    /// Work units.
    pub work: Count,
    /// Resolver calls.
    pub resolver_calls: Count,
    /// Allocation request bytes.
    pub allocation_request_bytes: Count,
    /// Storage reservation bytes.
    pub storage_reservation_bytes: Count,
    /// Semantic depth.
    pub depth: Count,
}

impl Counters {
    /// Construct five zeros without allocation.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            work: Count::zero(),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            depth: Count::zero(),
        }
    }

    fn copy(&self) -> Result<Self, HostResourceFailure> {
        Ok(Self {
            work: self.work.try_clone()?,
            resolver_calls: self.resolver_calls.try_clone()?,
            allocation_request_bytes: self.allocation_request_bytes.try_clone()?,
            storage_reservation_bytes: self.storage_reservation_bytes.try_clone()?,
            depth: self.depth.try_clone()?,
        })
    }

    fn add(&self, rhs: &Self) -> Result<Self, HostResourceFailure> {
        Ok(Self {
            work: self.work.try_add(&rhs.work)?,
            resolver_calls: self.resolver_calls.try_add(&rhs.resolver_calls)?,
            allocation_request_bytes: self.allocation_request_bytes.try_add(&rhs.allocation_request_bytes)?,
            storage_reservation_bytes: self.storage_reservation_bytes.try_add(&rhs.storage_reservation_bytes)?,
            depth: self.depth.try_add(&rhs.depth)?,
        })
    }

    fn sub_known(&self, rhs: &Self) -> Result<Self, HostResourceFailure> {
        Ok(Self {
            work: self.work.try_sub_known(&rhs.work)?,
            resolver_calls: self.resolver_calls.try_sub_known(&rhs.resolver_calls)?,
            allocation_request_bytes: self.allocation_request_bytes.try_sub_known(&rhs.allocation_request_bytes)?,
            storage_reservation_bytes: self.storage_reservation_bytes.try_sub_known(&rhs.storage_reservation_bytes)?,
            depth: self.depth.try_sub_known(&rhs.depth)?,
        })
    }

    fn contains(&self, rhs: &Self) -> bool {
        self.work.cmp_exact(&rhs.work) != Ordering::Less
            && self.resolver_calls.cmp_exact(&rhs.resolver_calls) != Ordering::Less
            && self.allocation_request_bytes.cmp_exact(&rhs.allocation_request_bytes) != Ordering::Less
            && self.storage_reservation_bytes.cmp_exact(&rhs.storage_reservation_bytes) != Ordering::Less
            && self.depth.cmp_exact(&rhs.depth) != Ordering::Less
    }

    fn sub_assign_known(&mut self, rhs: &Self) -> bool {
        self.work.sub_assign_known(&rhs.work)
            && self.resolver_calls.sub_assign_known(&rhs.resolver_calls)
            && self.allocation_request_bytes.sub_assign_known(&rhs.allocation_request_bytes)
            && self
                .storage_reservation_bytes
                .sub_assign_known(&rhs.storage_reservation_bytes)
            && self.depth.sub_assign_known(&rhs.depth)
    }

    fn add_prepared(&mut self, rhs: &Self) -> Result<(), HostResourceFailure> {
        self.work.add_prepared(&rhs.work)?;
        self.resolver_calls.add_prepared(&rhs.resolver_calls)?;
        self.allocation_request_bytes.add_prepared(&rhs.allocation_request_bytes)?;
        self.storage_reservation_bytes.add_prepared(&rhs.storage_reservation_bytes)?;
        self.depth.add_prepared(&rhs.depth)?;
        Ok(())
    }

    fn prepare_widths(&mut self, upper: &Self) -> Result<(), HostResourceFailure> {
        self.work.prepare_width(upper.work.logical_width())?;
        self.resolver_calls.prepare_width(upper.resolver_calls.logical_width())?;
        self.allocation_request_bytes
            .prepare_width(upper.allocation_request_bytes.logical_width())?;
        self.storage_reservation_bytes
            .prepare_width(upper.storage_reservation_bytes.logical_width())?;
        self.depth.prepare_width(upper.depth.logical_width())?;
        Ok(())
    }

    fn widths(&self) -> Option<usize> {
        self.work
            .logical_width()
            .checked_add(self.resolver_calls.logical_width())?
            .checked_add(self.allocation_request_bytes.logical_width())?
            .checked_add(self.storage_reservation_bytes.logical_width())?
            .checked_add(self.depth.logical_width())
    }
}

/// Account expenditure, outstanding holds and logical capacity observations.
#[derive(Debug, Eq, PartialEq)]
pub struct Usage {
    /// Cumulative spent quantities, with depth interpreted as a peak.
    pub spent_or_peak: Counters,
    /// Admitted credit not yet spent or released.
    pub held: Counters,
    /// Current semantic depth.
    pub current_depth: Count,
    /// Started logical allocation requests.
    pub allocation_requests: Count,
    /// Started logical storage requests.
    pub storage_requests: Count,
    /// Live resident logical bytes.
    pub live_buffer_bytes: Count,
    /// Peak resident logical bytes.
    pub peak_buffer_bytes: Count,
    /// Schedule edition assigned to this operation.
    pub schedule_edition: u32,
    /// Original selection.
    pub selection: Selection,
}

impl Usage {
    fn zero(selection: Selection) -> Self {
        Self {
            spent_or_peak: Counters::zero(),
            held: Counters::zero(),
            current_depth: Count::zero(),
            allocation_requests: Count::zero(),
            storage_requests: Count::zero(),
            live_buffer_bytes: Count::zero(),
            peak_buffer_bytes: Count::zero(),
            schedule_edition: 0,
            selection,
        }
    }

    fn copy(&self) -> Result<Self, HostResourceFailure> {
        Ok(Self {
            spent_or_peak: self.spent_or_peak.copy()?,
            held: self.held.copy()?,
            current_depth: self.current_depth.try_clone()?,
            allocation_requests: self.allocation_requests.try_clone()?,
            storage_requests: self.storage_requests.try_clone()?,
            live_buffer_bytes: self.live_buffer_bytes.try_clone()?,
            peak_buffer_bytes: self.peak_buffer_bytes.try_clone()?,
            schedule_edition: self.schedule_edition,
            selection: self.selection,
        })
    }
}

/// The whole productive primitive to admit before work starts.
#[derive(Debug, Eq, PartialEq)]
pub struct PrimitiveCost {
    /// Base work, before meter administration.
    pub work: Count,
    /// Resolver call delta.
    pub resolver_calls: Count,
    /// Allocation request delta.
    pub allocation_request_bytes: Count,
    /// Storage reservation delta.
    pub storage_reservation_bytes: Count,
    /// Absolute proposed semantic depth.
    pub proposed_depth: Count,
}

impl PrimitiveCost {
    fn counters(&self) -> Result<Counters, HostResourceFailure> {
        Ok(Counters {
            work: self.work.try_clone()?,
            resolver_calls: self.resolver_calls.try_clone()?,
            allocation_request_bytes: self.allocation_request_bytes.try_clone()?,
            storage_reservation_bytes: self.storage_reservation_bytes.try_clone()?,
            depth: Count::zero(),
        })
    }
}

/// The five finite ceiling identities in refusal order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dimension {
    /// Work.
    Work,
    /// Resolver calls.
    ResolverCalls,
    /// Allocation requests.
    AllocationRequestBytes,
    /// Storage reservations.
    StorageReservationBytes,
    /// Semantic depth.
    Depth,
}

/// Original bounded selection in an exhaustion carrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundedOrigin {
    /// A finite default.
    DefaultsV0,
    /// An explicitly bounded selection.
    Explicit,
}

/// An exact optional byte offset.
#[derive(Debug, Eq, PartialEq)]
pub struct Location {
    /// Input byte offset, if known.
    pub offset: Option<Count>,
}

impl Location {
    fn copy(&self) -> Result<Self, HostResourceFailure> {
        Ok(Self {
            offset: self.offset.as_ref().map(Count::try_clone).transpose()?,
        })
    }
}

/// A finite refusal with exact pre-refusal state.
#[derive(Debug, Eq, PartialEq)]
pub struct Exhaustion {
    /// Edition that assigned the cost.
    pub schedule_edition: u32,
    /// Default or explicit origin.
    pub origin: BoundedOrigin,
    /// First failed dimension.
    pub dimension: Dimension,
    /// Exact finite limit.
    pub limit: Count,
    /// Usage before refusal.
    pub at_refusal: Usage,
    /// Already held quantity in this dimension.
    pub held_in_dimension: Count,
    /// Full proposed delta or absolute depth.
    pub attempted: Count,
    /// Declared phase.
    pub phase: &'static str,
    /// Available input location.
    pub location: Option<Location>,
}

/// A violated canonical or semantic constraint.
#[derive(Debug, Eq, PartialEq)]
pub struct ConstraintFailure {
    /// Location of the violation.
    pub location: Location,
    /// Contract identity.
    pub contract: &'static str,
}

/// An unsupported operation contract.
#[derive(Debug, Eq, PartialEq)]
pub struct UnsupportedContract {
    /// Contract identity.
    pub identifier: &'static str,
}

/// Required evidence that could not be obtained.
#[derive(Debug, Eq, PartialEq)]
pub struct EvidenceNeed {
    /// Evidence identity.
    pub identifier: &'static str,
}

/// A supplier violated its declared interface.
#[derive(Debug, Eq, PartialEq)]
pub struct AdapterFailure {
    /// Supplier identity.
    pub adapter: &'static str,
    /// Failed phase.
    pub phase: &'static str,
}

/// A source failed during an admitted action.
#[derive(Debug, Eq, PartialEq)]
pub struct SourceFailure {
    /// Failed phase.
    pub phase: &'static str,
}

/// Storage failed during an admitted action.
#[derive(Debug, Eq, PartialEq)]
pub struct StorageFailure {
    /// Failed phase.
    pub phase: &'static str,
}

/// A declared cancellation.
#[derive(Debug, Eq, PartialEq)]
pub struct Cancellation {
    /// Cancelled phase.
    pub phase: &'static str,
}

/// A prepared logical action occurrence.
#[derive(Debug, Eq, PartialEq)]
pub struct ActionId {
    occurrence: Count,
}

/// A finite action stopped at its admitted attempt bound.
#[derive(Debug, Eq, PartialEq)]
pub struct ActionEnd {
    /// Ended phase.
    pub phase: &'static str,
    /// Prepared action identity.
    pub action: ActionId,
    /// Exact positive attempt bound.
    pub bound: Count,
}

/// The retained cause of an incomplete operation.
#[derive(Debug, Eq, PartialEq)]
// Justified: The frozen failure variant retains its prepared exhaustion carrier inline after refusal.
#[expect(
    clippy::large_enum_variant,
    reason = "The frozen failure declaration retains the prepared exhaustion carrier inline after refusal."
)]
pub enum OperationFailure {
    /// A finite ceiling refused admission.
    Exhausted(Exhaustion),
    /// Content did not complete a declared extent.
    Malformed(Location),
    /// Content violated the selected profile.
    Nonconforming(ConstraintFailure),
    /// No implementation supports the request.
    Unsupported(UnsupportedContract),
    /// Required evidence is unavailable.
    EvidenceUnavailable(EvidenceNeed),
    /// A supplier violated its declaration.
    AdapterContractViolation(AdapterFailure),
    /// Host backing failed.
    HostResourceFailure(HostResourceFailure),
    /// A source failed.
    Source(SourceFailure),
    /// Storage failed.
    Storage(StorageFailure),
    /// The operation was cancelled.
    Cancelled(Cancellation),
    /// A finite action ended.
    ActionEnded(ActionEnd),
}

/// The stable class of a borrowed stop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureClass {
    /// Finite allowance exhaustion.
    Exhausted,
    /// Malformed input.
    Malformed,
    /// Nonconforming input.
    Nonconforming,
    /// Unsupported contract.
    Unsupported,
    /// Missing evidence.
    EvidenceUnavailable,
    /// Adapter contract violation.
    AdapterContractViolation,
    /// Host resource failure.
    HostResourceFailure,
    /// Source failure.
    Source,
    /// Storage failure.
    Storage,
    /// Cancellation.
    Cancelled,
    /// Finite action ending.
    ActionEnded,
}

impl OperationFailure {
    fn class(&self) -> FailureClass {
        match self {
            Self::Exhausted(_) => FailureClass::Exhausted,
            Self::Malformed(_) => FailureClass::Malformed,
            Self::Nonconforming(_) => FailureClass::Nonconforming,
            Self::Unsupported(_) => FailureClass::Unsupported,
            Self::EvidenceUnavailable(_) => FailureClass::EvidenceUnavailable,
            Self::AdapterContractViolation(_) => FailureClass::AdapterContractViolation,
            Self::HostResourceFailure(_) => FailureClass::HostResourceFailure,
            Self::Source(_) => FailureClass::Source,
            Self::Storage(_) => FailureClass::Storage,
            Self::Cancelled(_) => FailureClass::Cancelled,
            Self::ActionEnded(_) => FailureClass::ActionEnded,
        }
    }

    fn copy(&self) -> Result<Self, HostResourceFailure> {
        Ok(match self {
            Self::Exhausted(value) => Self::Exhausted(Exhaustion {
                schedule_edition: value.schedule_edition,
                origin: value.origin,
                dimension: value.dimension,
                limit: value.limit.try_clone()?,
                at_refusal: value.at_refusal.copy()?,
                held_in_dimension: value.held_in_dimension.try_clone()?,
                attempted: value.attempted.try_clone()?,
                phase: value.phase,
                location: value.location.as_ref().map(Location::copy).transpose()?,
            }),
            Self::Malformed(value) => Self::Malformed(value.copy()?),
            Self::Nonconforming(value) => Self::Nonconforming(ConstraintFailure {
                location: value.location.copy()?,
                contract: value.contract,
            }),
            Self::Unsupported(value) => Self::Unsupported(UnsupportedContract {
                identifier: value.identifier,
            }),
            Self::EvidenceUnavailable(value) => Self::EvidenceUnavailable(EvidenceNeed {
                identifier: value.identifier,
            }),
            Self::AdapterContractViolation(value) => Self::AdapterContractViolation(AdapterFailure {
                adapter: value.adapter,
                phase: value.phase,
            }),
            Self::HostResourceFailure(value) => Self::HostResourceFailure(HostResourceFailure {
                phase: value.phase,
                requested: value.requested.as_ref().map(Count::try_clone).transpose()?,
            }),
            Self::Source(value) => Self::Source(SourceFailure { phase: value.phase }),
            Self::Storage(value) => Self::Storage(StorageFailure { phase: value.phase }),
            Self::Cancelled(value) => Self::Cancelled(Cancellation { phase: value.phase }),
            Self::ActionEnded(value) => Self::ActionEnded(ActionEnd {
                phase: value.phase,
                action: ActionId {
                    occurrence: value.action.occurrence.try_clone()?,
                },
                bound: value.bound.try_clone()?,
            }),
        })
    }
}

/// A report after all borrowed authority ends.
#[derive(Debug, Eq, PartialEq)]
pub struct AccountReport {
    /// Final logical usage.
    pub usage: Usage,
    /// First account-wide cause.
    pub failure: Option<OperationFailure>,
    /// First closing cause.
    pub close_failure: Option<OperationFailure>,
    /// First report-encoding cause.
    pub report_failure: Option<OperationFailure>,
}

#[derive(Debug)]
struct AccountState {
    usage: Usage,
    ceiling: Option<Ceilings>,
    failure: Option<OperationFailure>,
    close_failure: Option<OperationFailure>,
    report_failure: Option<OperationFailure>,
    outstanding: usize,
    pending_resident: Count,
    reservations: Vec<ReservationRecord>,
    widest: [usize; 15],
    growth_backing: [Vec<u32>; 15],
}

#[derive(Debug)]
struct AccountCell {
    state: RefCell<AccountState>,
    #[cfg(feature = "test-support")]
    observer: RefCell<Option<Rc<dyn AllocationObserver>>>,
}

impl AccountCell {
    fn new(state: AccountState) -> Self {
        Self {
            state: RefCell::new(state),
            #[cfg(feature = "test-support")]
            observer: RefCell::new(None),
        }
    }

    fn borrow(&self) -> Ref<'_, AccountState> {
        self.state.borrow()
    }

    fn borrow_mut(&self) -> AccountEdit<'_> {
        AccountEdit {
            state: self.state.borrow_mut(),
            #[cfg(feature = "test-support")]
            observer: self.observer.borrow().as_ref().cloned(),
        }
    }

    fn into_inner(self) -> AccountState {
        self.state.into_inner()
    }
}

struct AccountEdit<'a> {
    state: RefMut<'a, AccountState>,
    #[cfg(feature = "test-support")]
    observer: Option<Rc<dyn AllocationObserver>>,
}

impl Deref for AccountEdit<'_> {
    type Target = AccountState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for AccountEdit<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

impl Drop for AccountEdit<'_> {
    fn drop(&mut self) {
        #[cfg(feature = "test-support")]
        if let Some(observer) = &self.observer {
            observer.observe(AccountView::from_state(&self.state, false));
        }
    }
}

#[cfg(feature = "test-support")]
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct AccountView {
    pub(crate) usage: Usage,
    pub(crate) allowance: Option<Allowance>,
    pub(crate) failure: Option<OperationFailure>,
    pub(crate) close_failure: Option<OperationFailure>,
    pub(crate) report_failure: Option<OperationFailure>,
    pub(crate) closed: bool,
}

#[cfg(feature = "test-support")]
impl AccountView {
    pub(crate) fn try_copy(&self) -> Result<Self, HostResourceFailure> {
        let allowance = match &self.allowance {
            None => None,
            Some(Allowance::Unbounded) => Some(Allowance::Unbounded),
            Some(Allowance::Bounded(ceiling)) => Some(Allowance::Bounded(Ceilings {
                work: ceiling.work.try_clone()?,
                resolver_calls: ceiling.resolver_calls.try_clone()?,
                allocation_request_bytes: ceiling.allocation_request_bytes.try_clone()?,
                storage_reservation_bytes: ceiling.storage_reservation_bytes.try_clone()?,
                depth: ceiling.depth.try_clone()?,
            })),
        };
        Ok(Self {
            usage: self.usage.copy()?,
            allowance,
            failure: self.failure.as_ref().map(OperationFailure::copy).transpose()?,
            close_failure: self.close_failure.as_ref().map(OperationFailure::copy).transpose()?,
            report_failure: self.report_failure.as_ref().map(OperationFailure::copy).transpose()?,
            closed: self.closed,
        })
    }

    fn from_state(state: &AccountState, closed: bool) -> Result<Self, HostResourceFailure> {
        let allowance = match state.usage.selection {
            Selection::DefaultsV0 => None,
            Selection::ExplicitUnbounded => Some(Allowance::Unbounded),
            Selection::ExplicitBounded => {
                let Some(ceiling) = &state.ceiling else {
                    return Err(HostResourceFailure {
                        phase: "account.observe",
                        requested: None,
                    });
                };
                Some(Allowance::Bounded(Ceilings {
                    work: ceiling.work.try_clone()?,
                    resolver_calls: ceiling.resolver_calls.try_clone()?,
                    allocation_request_bytes: ceiling.allocation_request_bytes.try_clone()?,
                    storage_reservation_bytes: ceiling.storage_reservation_bytes.try_clone()?,
                    depth: ceiling.depth.try_clone()?,
                }))
            }
        };
        Ok(Self {
            usage: state.usage.copy()?,
            allowance,
            failure: state.failure.as_ref().map(OperationFailure::copy).transpose()?,
            close_failure: state.close_failure.as_ref().map(OperationFailure::copy).transpose()?,
            report_failure: state.report_failure.as_ref().map(OperationFailure::copy).transpose()?,
            closed,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReservationPhase {
    Prepared,
    Acquired,
    Settled,
}

#[derive(Debug)]
struct ReservationRecord {
    kind: ReservationKind,
    capacity: Count,
    close_quote: Counters,
    phase: ReservationPhase,
    physical: PhysicalOutcome,
    release_started: bool,
    transferred_to_close: bool,
}

struct GrowthPlan {
    work: Count,
    request_bytes: Count,
    live_buffer_bytes: Count,
    peak_buffer_bytes: Count,
    steps: Vec<GrowthStep>,
}

struct GrowthStep {
    identity: usize,
    width: usize,
    spent: Counters,
    allocation_requests: Count,
    live_buffer_bytes: Count,
    peak_buffer_bytes: Count,
}

struct PreparedAdmission {
    base: Counters,
    next_spent: Counters,
    next_held: Counters,
    growth: GrowthPlan,
    spent_upper: Counters,
}

#[cfg(feature = "test-support")]
pub(crate) trait AllocationObserver: std::fmt::Debug {
    fn observe(&self, view: Result<AccountView, HostResourceFailure>);
    fn account_requested(&self, phase: &'static str) -> Option<u64>;
    fn account_admitted(&self, ticket: Option<u64>);
    fn account_started(&self, ticket: Option<u64>);
    fn account_refused(&self, ticket: Option<u64>);
    fn account_hold(&self, ticket: Option<u64>);
    fn account_released(&self, ticket: Option<u64>);
    fn account_settled(&self, ticket: Option<u64>);
    fn account_closed(&self, ticket: Option<u64>);
    fn account_dropped(&self, ticket: Option<u64>);
    fn requested(&self, point: &'static str) -> Option<u64>;
    fn admitted(&self, ticket: Option<u64>);
    fn started(&self, ticket: Option<u64>) -> bool;
    fn completed(&self, ticket: Option<u64>);
    fn failed(&self, ticket: Option<u64>);
    fn refused(&self, ticket: Option<u64>);
    fn internal_requested(&self, phase: &'static str, point: &'static str) -> Option<u64>;
    fn take_annotation(&self) -> Option<(&'static str, &'static str)>;
    fn restore_annotation(&self, annotation: Option<(&'static str, &'static str)>);
}

#[cfg(feature = "test-support")]
struct AdmissionObservation {
    observer: Option<Rc<dyn AllocationObserver>>,
    ticket: Option<u64>,
    admitted: bool,
}

#[cfg(feature = "test-support")]
impl AdmissionObservation {
    fn new(context: &Context, phase: &'static str) -> Self {
        let observer = if context.account_events_suspended.get() {
            None
        } else {
            context.allocation_observer.borrow().as_ref().cloned()
        };
        let ticket = observer.as_ref().and_then(|observer| observer.account_requested(phase));
        Self {
            observer,
            ticket,
            admitted: false,
        }
    }

    fn admitted(&mut self) {
        self.admitted = true;
        if let Some(observer) = &self.observer {
            observer.account_admitted(self.ticket);
        }
    }
}

#[cfg(feature = "test-support")]
impl Drop for AdmissionObservation {
    fn drop(&mut self) {
        if !self.admitted
            && let Some(observer) = &self.observer
        {
            observer.account_refused(self.ticket);
        }
    }
}

#[cfg(feature = "test-support")]
struct AccountEventSuppression<'a> {
    flag: &'a Cell<bool>,
    prior: bool,
}

#[cfg(feature = "test-support")]
impl<'a> AccountEventSuppression<'a> {
    fn new(context: &'a Context) -> Self {
        let flag = &context.account_events_suspended;
        let prior = flag.replace(true);
        Self { flag, prior }
    }
}

#[cfg(feature = "test-support")]
impl Drop for AccountEventSuppression<'_> {
    fn drop(&mut self) {
        self.flag.set(self.prior);
    }
}

#[cfg(feature = "test-support")]
#[derive(Debug)]
struct SuspendedAllocationAnnotation {
    observer: Rc<dyn AllocationObserver>,
    prior: Option<(&'static str, &'static str)>,
}

#[cfg(feature = "test-support")]
impl SuspendedAllocationAnnotation {
    fn new(observer: Rc<dyn AllocationObserver>) -> Self {
        let prior = observer.take_annotation();
        Self { observer, prior }
    }
}

#[cfg(feature = "test-support")]
impl Drop for SuspendedAllocationAnnotation {
    fn drop(&mut self) {
        self.observer.restore_annotation(self.prior.take());
    }
}

/// One root's cumulative account with shared serial loans.
#[derive(Debug)]
pub struct Context {
    state: AccountCell,
    #[cfg(feature = "test-support")]
    allocation_observer: RefCell<Option<Rc<dyn AllocationObserver>>>,
    #[cfg(feature = "test-support")]
    account_events_suspended: Cell<bool>,
}

/// Owns the serial root lane and the account it advances.
#[derive(Debug)]
pub struct LaneAccount {
    context: Context,
}

/// The selected productive receiver for one serial account lane.
#[derive(Debug)]
pub struct Lane<'a> {
    context: &'a Context,
    coordinate: LaneCoordinate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LaneCoordinate {
    Root,
}

/// A non-authorizing identity for one account and logical lane.
#[derive(Debug)]
pub struct LaneIdentity<'a> {
    context: &'a Context,
    coordinate: LaneCoordinate,
    local_only: PhantomData<Rc<()>>,
}

impl<'a> LaneIdentity<'a> {
    /// Compare the account object and logical lane, independent of handle address.
    #[must_use]
    pub fn matches(&self, lane: &Lane<'_>) -> bool {
        std::ptr::eq(self.context, lane.context) && self.coordinate == lane.coordinate
    }

    /// Borrow the account-wide stop, if one is retained.
    #[must_use]
    pub fn stopped(&self) -> Option<Stop<'a>> {
        self.context.stopped()
    }
}

impl LaneAccount {
    /// Move one context into its serial lane owner.
    #[must_use]
    pub fn new(context: Context) -> Self {
        Self { context }
    }

    /// Borrow the serial root until the lane and its borrowed results end.
    pub fn root(&mut self) -> Option<Lane<'_>> {
        Some(Lane {
            context: &self.context,
            coordinate: LaneCoordinate::Root,
        })
    }

    /// Transfer the reached account report after the root loan ends.
    #[must_use]
    pub fn finish(self) -> AccountReport {
        self.context.finish()
    }

    /// Return the account owner while a borrowed closing obligation remains.
    ///
    /// # Errors
    /// Returns this owner if its serial account has an unsettled obligation.
    // Justified: The frozen checked-finish declaration returns the original inline owner on refusal.
    #[expect(
        clippy::result_large_err,
        reason = "The original inline account owner must survive a refused final transfer."
    )]
    pub fn try_finish(self) -> Result<AccountReport, Self> {
        if self.context.has_outstanding() {
            Err(self)
        } else {
            Ok(self.finish())
        }
    }

    /// Borrow the first account-wide cause without copying its payload.
    #[must_use]
    pub fn stopped(&self) -> Option<Stop<'_>> {
        self.context.stopped()
    }

    /// Borrow the first closing cause without copying its payload.
    #[must_use]
    pub fn closing_failure(&self) -> Option<Stop<'_>> {
        self.context.closing_failure()
    }

    /// Borrow the first reporting cause without copying its payload.
    #[must_use]
    pub fn reporting_failure(&self) -> Option<Stop<'_>> {
        self.context.reporting_failure()
    }
}

impl<'a> Lane<'a> {
    /// Retain the selected account and logical lane without productive authority.
    #[must_use]
    pub fn identity(&self) -> LaneIdentity<'a> {
        LaneIdentity {
            context: self.context,
            coordinate: self.coordinate,
            local_only: PhantomData,
        }
    }

    #[cfg(feature = "test-support")]
    pub(crate) fn has_observer(&self, observer: &Rc<dyn AllocationObserver>) -> bool {
        self.context.has_observer(observer)
    }

    /// Return the root's allowance selection.
    #[must_use]
    pub fn selection(&self) -> Selection {
        self.context.selection()
    }

    /// Fallibly copy the reached account state.
    ///
    /// # Errors
    /// Returns host failure when a wide observation cannot be copied.
    pub fn snapshot(&self) -> Result<Usage, HostResourceFailure> {
        self.context.snapshot()
    }

    /// Fallibly copy the account-wide cause.
    ///
    /// # Errors
    /// Returns host failure when a wide cause cannot be copied.
    pub fn failure(&self) -> Result<Option<OperationFailure>, HostResourceFailure> {
        self.context.failure()
    }

    /// Latch a required serial operational cause in this account.
    #[must_use]
    pub fn fail(&self, cause: OperationFailure) -> Stop<'a> {
        self.context.fail(cause)
    }

    /// Admit a productive primitive on this selected lane.
    ///
    /// # Panics
    /// Panics only if the internal checked-sum invariant is violated after
    /// successful admission, which a caller cannot arrange.
    ///
    /// # Errors
    /// Returns a borrowed stop on a finite refusal, prior latch or backing failure.
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'a>, Stop<'a>> {
        self.context.admit(phase, cost)
    }

    /// Reserve closing work on this lane before resource acquisition.
    ///
    /// # Errors
    /// Returns the account stop if the quote cannot be admitted.
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'a>, Stop<'a>> {
        self.context.hold_close(phase, cost)
    }

    /// Reserve reporting work on this lane before a requested carrier.
    ///
    /// # Errors
    /// Returns the account stop if the quote cannot be admitted.
    pub fn hold_report(&self, phase: &'static str, cost: Counters) -> Result<ReportReservation<'a>, Stop<'a>> {
        self.context.hold_report(phase, cost)
    }

    #[cfg(feature = "value")]
    pub(crate) fn current_depth(&self) -> Result<Count, HostResourceFailure> {
        self.context.current_depth()
    }
}

impl<'a> AtomicPermit<'a> {
    /// Spend every declared workspace request before the first backing attempt.
    ///
    /// # Errors
    /// Returns the account stop if bookkeeping backing or a prior latch prevents preparation.
    pub fn prepare(self) -> Result<AtomicWorkspace<'a>, Stop<'a>> {
        let Self {
            account,
            permit,
            call,
            depth,
            requests,
            resources,
            coordinate,
        } = self;
        let count = resources.len();
        let mut slots = Vec::new();
        if slots.try_reserve(count).is_err() {
            return Err(account.fail(host(HostResourceFailure {
                phase: "atomic.prepare",
                requested: None,
            })));
        }
        let (records, pending, allocation_count, storage_count) = account.prepare_atomic_records(&resources)?;
        {
            let prepared = (|| {
                let state = account.state.borrow();
                if state.failure.is_some() {
                    return Ok(None);
                }
                Ok(Some((
                    state.usage.spent_or_peak.add(&requests)?,
                    state.usage.held.sub_known(&requests)?,
                    state.usage.allocation_requests.try_add(&allocation_count)?,
                    state.usage.storage_requests.try_add(&storage_count)?,
                    state.outstanding.checked_add(count).ok_or(HostResourceFailure {
                        phase: "atomic.prepare",
                        requested: None,
                    })?,
                )))
            })();
            let Some((next_spent, next_held, next_allocation_count, next_storage_count, next_outstanding)) =
                prepared.map_err(|cause| account.fail(host(cause)))?
            else {
                return Err(Stop {
                    account,
                    slot: FailureSlot::Productive,
                });
            };
            let mut state = account.state.borrow_mut();
            state.usage.spent_or_peak = next_spent;
            state.usage.held = next_held;
            state.usage.allocation_requests = next_allocation_count;
            state.usage.storage_requests = next_storage_count;
            state.outstanding = next_outstanding;
        }
        let _held = permit.into_hold();
        for ((resource, record), pending) in resources.into_iter().zip(records).zip(pending) {
            let key = account.install_reservation_record(record);
            let lease = ClosingLease {
                account,
                remaining: resource.close,
                physical: PhysicalOutcome::Pending,
                acquisition_pending: true,
                reservation_key: Some(key),
                closed: false,
                #[cfg(feature = "test-support")]
                observation: None,
            };
            slots.push(AtomicSlot {
                reservation: Some(RetainedReservation {
                    account,
                    lease,
                    capacity: resource.capacity,
                    settlement_lane: coordinate,
                    physical: PhysicalOutcome::Pending,
                    completed: false,
                    release_started: false,
                }),
                pending,
                acquired: false,
                retained_result: resource.retained_result,
            });
        }
        Ok(AtomicWorkspace {
            account,
            call,
            depth,
            call_held: true,
            slots,
            next_backing: 0,
            phase: AtomicPhase::Prepared,
            finished: false,
        })
    }
}

#[derive(Clone, Copy, Debug)]
enum FailureSlot {
    Productive,
    Closing,
    Reporting,
}

/// A borrowed read-only handle to the first retained failure in its slot.
#[derive(Debug)]
pub struct Stop<'a> {
    account: &'a Context,
    slot: FailureSlot,
}

impl Stop<'_> {
    /// Class of the retained first cause.
    #[must_use]
    pub fn class(&self) -> FailureClass {
        let state = self.account.state.borrow();
        let failure = match self.slot {
            FailureSlot::Productive => state.failure.as_ref(),
            FailureSlot::Closing => state.close_failure.as_ref(),
            FailureSlot::Reporting => state.report_failure.as_ref(),
        };
        failure.map_or(FailureClass::HostResourceFailure, OperationFailure::class)
    }

    /// Fallibly copy the retained cause outside the productive path.
    ///
    /// # Errors
    /// Returns host failure if wide cause backing cannot be copied.
    pub fn snapshot(&self) -> Result<OperationFailure, HostResourceFailure> {
        let state = self.account.state.borrow();
        let failure = match self.slot {
            FailureSlot::Productive => state.failure.as_ref(),
            FailureSlot::Closing => state.close_failure.as_ref(),
            FailureSlot::Reporting => state.report_failure.as_ref(),
        };
        match failure {
            Some(failure) => failure.copy(),
            None => Err(HostResourceFailure {
                phase: "account.stop",
                requested: None,
            }),
        }
    }
}

/// Finite defaults for schedule edition zero in the producing revision.
#[must_use]
pub fn defaults_v0() -> Ceilings {
    Ceilings {
        work: Count::from_u64(67_108_864),
        resolver_calls: Count::from_u64(256),
        allocation_request_bytes: Count::from_u64(33_554_432),
        storage_reservation_bytes: Count::from_u64(268_435_456),
        depth: Count::from_u64(4_096),
    }
}

/// Select one allowance for a new root, without a productive charge.
#[must_use]
pub fn begin(allowance: Option<Allowance>) -> Context {
    let (selection, ceiling) = match allowance {
        None => (Selection::DefaultsV0, Some(defaults_v0())),
        Some(Allowance::Bounded(ceiling)) => (Selection::ExplicitBounded, Some(ceiling)),
        Some(Allowance::Unbounded) => (Selection::ExplicitUnbounded, None),
    };
    Context {
        state: AccountCell::new(AccountState {
            usage: Usage::zero(selection),
            ceiling,
            failure: None,
            close_failure: None,
            report_failure: None,
            outstanding: 0,
            pending_resident: Count::zero(),
            reservations: Vec::new(),
            widest: [1; 15],
            growth_backing: std::array::from_fn(|_| Vec::new()),
        }),
        #[cfg(feature = "test-support")]
        allocation_observer: RefCell::new(None),
        #[cfg(feature = "test-support")]
        account_events_suspended: Cell::new(false),
    }
}

impl Context {
    #[cfg(feature = "test-support")]
    pub(crate) fn attach_observer(&mut self, observer: Rc<dyn AllocationObserver>) -> bool {
        if self.allocation_observer.get_mut().is_some() {
            return false;
        }
        observer.observe(AccountView::from_state(self.state.state.get_mut(), false));
        *self.state.observer.get_mut() = Some(Rc::clone(&observer));
        *self.allocation_observer.get_mut() = Some(observer);
        true
    }

    #[cfg(feature = "test-support")]
    fn has_observer(&self, observer: &Rc<dyn AllocationObserver>) -> bool {
        self.allocation_observer
            .borrow()
            .as_ref()
            .is_some_and(|attached| Rc::ptr_eq(attached, observer))
    }

    fn has_outstanding(&self) -> bool {
        self.state.borrow().outstanding != 0
    }

    /// Borrow the first account-wide cause without copying its payload.
    #[must_use]
    pub fn stopped(&self) -> Option<Stop<'_>> {
        self.state.borrow().failure.as_ref()?;
        Some(Stop {
            account: self,
            slot: FailureSlot::Productive,
        })
    }

    /// Borrow the first closing cause without copying its payload.
    #[must_use]
    pub fn closing_failure(&self) -> Option<Stop<'_>> {
        self.state.borrow().close_failure.as_ref()?;
        Some(Stop {
            account: self,
            slot: FailureSlot::Closing,
        })
    }

    /// Borrow the first reporting cause without copying its payload.
    #[must_use]
    pub fn reporting_failure(&self) -> Option<Stop<'_>> {
        self.state.borrow().report_failure.as_ref()?;
        Some(Stop {
            account: self,
            slot: FailureSlot::Reporting,
        })
    }

    /// Move the final report only when the serial account has no obligation.
    ///
    /// # Errors
    /// Returns this context while an admitted closing obligation is unsettled.
    // Justified: The frozen checked-finish declaration returns the original inline context on refusal.
    #[expect(
        clippy::result_large_err,
        reason = "The original inline context must survive a refused final transfer."
    )]
    pub fn try_finish(self) -> Result<AccountReport, Self> {
        if self.has_outstanding() {
            Err(self)
        } else {
            Ok(self.finish())
        }
    }

    /// Return the original root selection.
    #[must_use]
    pub fn selection(&self) -> Selection {
        self.state.borrow().usage.selection
    }

    /// Fallibly copy all account counters and observations.
    ///
    /// # Errors
    /// Returns host failure if wide counter backing cannot be copied.
    pub fn snapshot(&self) -> Result<Usage, HostResourceFailure> {
        self.state.borrow().usage.copy()
    }

    #[cfg(feature = "value")]
    pub(crate) fn current_depth(&self) -> Result<Count, HostResourceFailure> {
        self.state.borrow().usage.current_depth.try_clone()
    }

    /// Fallibly copy the first account-wide cause.
    ///
    /// # Errors
    /// Returns host failure if a wide cause cannot be copied.
    pub fn failure(&self) -> Result<Option<OperationFailure>, HostResourceFailure> {
        self.state.borrow().failure.as_ref().map(OperationFailure::copy).transpose()
    }

    /// Latch an already prepared required serial failure.
    pub fn fail(&self, cause: OperationFailure) -> Stop<'_> {
        let mut state = self.state.borrow_mut();
        if state.failure.is_none() {
            state.failure = Some(cause);
        }
        Stop {
            account: self,
            slot: FailureSlot::Productive,
        }
    }

    /// Admit the whole quoted primitive before the caller starts its work.
    ///
    /// # Panics
    /// Panics only if the internal checked-sum invariant is violated after
    /// successful admission, which a caller cannot arrange.
    ///
    /// # Errors
    /// Returns the borrowed stop on a finite refusal, prior latch or host backing failure.
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'_>, Stop<'_>> {
        #[cfg(feature = "test-support")]
        let mut observation = AdmissionObservation::new(self, phase);
        let mut state = self.state.borrow_mut();
        if state.failure.is_some() {
            return Err(Stop {
                account: self,
                slot: FailureSlot::Productive,
            });
        }
        assert_unstopped(&state);
        let prepared = prepare_admission(&state, phase, &cost);
        let mut prepared = match prepared {
            Ok(value) => value,
            Err(cause) => {
                state.failure = Some(cause);
                return Err(Stop {
                    account: self,
                    slot: FailureSlot::Productive,
                });
            }
        };
        if let Err(cause) = prepare_admission_backing(&state, &mut prepared, phase) {
            state.failure = Some(host(cause));
            return Err(Stop {
                account: self,
                slot: FailureSlot::Productive,
            });
        }
        state.usage.spent_or_peak = prepared.next_spent;
        state.usage.held = prepared.next_held;
        #[cfg(feature = "test-support")]
        observation.admitted();
        if let Err(cause) = settle_growth(
            &mut state,
            phase,
            &prepared.base,
            prepared.growth.steps,
            #[cfg(feature = "test-support")]
            observation.observer.as_ref(),
        ) {
            state.failure = Some(match cause {
                GrowthError::Host(cause) => host(cause),
                GrowthError::HoldInvariant => OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "meter.growth.release",
                }),
            });
            return Err(Stop {
                account: self,
                slot: FailureSlot::Productive,
            });
        }
        state.usage.live_buffer_bytes = prepared.growth.live_buffer_bytes;
        state.usage.peak_buffer_bytes = prepared.growth.peak_buffer_bytes;
        Ok(Permit {
            account: self,
            base: prepared.base,
            depth: cost.proposed_depth,
            request_kind: None,
            started: false,
            #[cfg(feature = "test-support")]
            observation: observation
                .observer
                .as_ref()
                .map(|observer| (Rc::clone(observer), observation.ticket)),
        })
    }

    /// Move final usage and causes after all borrowed capabilities end.
    #[must_use]
    pub fn finish(self) -> AccountReport {
        let mut state = self.state.into_inner();
        if state.outstanding != 0 && state.close_failure.is_none() {
            state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "finish.unsettled",
            }));
        }
        #[cfg(feature = "test-support")]
        if let Some(observer) = self.allocation_observer.into_inner() {
            observer.observe(AccountView::from_state(&state, true));
        }
        AccountReport {
            usage: state.usage,
            failure: state.failure,
            close_failure: state.close_failure,
            report_failure: state.report_failure,
        }
    }
}

// Justified: The prepared failure stays inline so a ceiling refusal needs no allocation.
#[expect(
    clippy::result_large_err,
    reason = "The prepared failure stays inline so a ceiling refusal needs no allocation."
)]
fn check_admission_ceiling(
    state: &AccountState,
    ceiling: &Ceilings,
    proposed: &Counters,
    attempted: &Counters,
    depth: &Count,
    phase: &'static str,
) -> Result<(), OperationFailure> {
    let failed = [
        (
            Dimension::Work,
            &proposed.work,
            &ceiling.work,
            &state.usage.held.work,
            &attempted.work,
        ),
        (
            Dimension::ResolverCalls,
            &proposed.resolver_calls,
            &ceiling.resolver_calls,
            &state.usage.held.resolver_calls,
            &attempted.resolver_calls,
        ),
        (
            Dimension::AllocationRequestBytes,
            &proposed.allocation_request_bytes,
            &ceiling.allocation_request_bytes,
            &state.usage.held.allocation_request_bytes,
            &attempted.allocation_request_bytes,
        ),
        (
            Dimension::StorageReservationBytes,
            &proposed.storage_reservation_bytes,
            &ceiling.storage_reservation_bytes,
            &state.usage.held.storage_reservation_bytes,
            &attempted.storage_reservation_bytes,
        ),
        (Dimension::Depth, depth, &ceiling.depth, &state.usage.held.depth, depth),
    ];
    for (dimension, total, limit, held, delta) in failed {
        if total.cmp_exact(limit) == Ordering::Greater {
            return Err(OperationFailure::Exhausted(Exhaustion {
                schedule_edition: 0,
                origin: if state.usage.selection == Selection::DefaultsV0 {
                    BoundedOrigin::DefaultsV0
                } else {
                    BoundedOrigin::Explicit
                },
                dimension,
                limit: limit.try_clone().map_err(host)?,
                at_refusal: state.usage.copy().map_err(host)?,
                held_in_dimension: held.try_clone().map_err(host)?,
                attempted: delta.try_clone().map_err(host)?,
                phase,
                location: None,
            }));
        }
    }
    assert_within_ceiling(proposed, depth, ceiling);
    Ok(())
}

fn prepare_admission_backing(
    state: &AccountState,
    prepared: &mut PreparedAdmission,
    phase: &'static str,
) -> Result<(), HostResourceFailure> {
    prepared.next_spent.prepare_widths(&prepared.spent_upper)?;
    for step in &mut prepared.growth.steps {
        step.spent.prepare_widths(&prepared.spent_upper)?;
    }
    if state.pending_resident.cmp_exact(&Count::zero()) != Ordering::Equal {
        let resident_upper = prepared.growth.live_buffer_bytes.try_add(&state.pending_resident)?;
        let resident_width = resident_upper
            .logical_width()
            .checked_add(1)
            .ok_or(HostResourceFailure { phase, requested: None })?;
        prepared.growth.live_buffer_bytes.prepare_width(resident_width)?;
        prepared.growth.peak_buffer_bytes.prepare_width(resident_width)?;
    }
    Ok(())
}

enum GrowthError {
    Host(HostResourceFailure),
    HoldInvariant,
}

fn settle_growth(
    state: &mut AccountState,
    phase: &'static str,
    base: &Counters,
    steps: Vec<GrowthStep>,
    #[cfg(feature = "test-support")] observer: Option<&Rc<dyn AllocationObserver>>,
) -> Result<(), GrowthError> {
    #[cfg(not(feature = "test-support"))]
    let _ = phase;
    for step in steps {
        state.usage.spent_or_peak = step.spent;
        state.usage.allocation_requests = step.allocation_requests;
        state.usage.live_buffer_bytes = step.live_buffer_bytes;
        state.usage.peak_buffer_bytes = step.peak_buffer_bytes;
        if let Some(recorded) = state.widest.get_mut(step.identity) {
            *recorded = step.width;
        }
        #[cfg(feature = "test-support")]
        let growth_observation = observer.map(|observer| {
            let ticket = observer.internal_requested(phase, "meter-growth");
            observer.admitted(ticket);
            let inject = observer.started(ticket);
            (observer, ticket, inject)
        });
        let physical = if step.width > 4 {
            state.growth_backing.get_mut(step.identity).map_or(
                Err(HostResourceFailure {
                    phase: "meter.growth",
                    requested: None,
                }),
                |backing| {
                    #[cfg(feature = "test-support")]
                    if growth_observation.as_ref().is_some_and(|(_, _, inject)| *inject) {
                        return Err(HostResourceFailure {
                            phase: "meter.growth",
                            requested: None,
                        });
                    }
                    backing
                        .try_reserve_exact(step.width.saturating_sub(backing.len()))
                        .map_err(|_| HostResourceFailure {
                            phase: "meter.growth",
                            requested: None,
                        })
                },
            )
        } else {
            Ok(())
        };
        if let Err(cause) = physical {
            #[cfg(feature = "test-support")]
            if let Some((observer, ticket, _)) = growth_observation {
                observer.failed(ticket);
            }
            return if state.usage.held.sub_assign_known(base) {
                Err(GrowthError::Host(cause))
            } else {
                Err(GrowthError::HoldInvariant)
            };
        }
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket, _)) = growth_observation {
            observer.completed(ticket);
        }
    }
    Ok(())
}

fn host(cause: HostResourceFailure) -> OperationFailure {
    OperationFailure::HostResourceFailure(cause)
}

// Justified: The prepared failure stays inline so a refused admission needs no new allocation.
#[expect(
    clippy::result_large_err,
    reason = "The prepared failure is retained inline so refusal needs no new allocation."
)]
fn prepare_admission(
    state: &AccountState,
    phase: &'static str,
    cost: &PrimitiveCost,
) -> Result<PreparedAdmission, OperationFailure> {
    let base = cost.counters().map_err(host)?;
    let widths = state
        .usage
        .spent_or_peak
        .widths()
        .and_then(|value| value.checked_add(state.usage.held.widths()?))
        .and_then(|value| value.checked_add(base.widths()?))
        .and_then(|value| value.checked_add(1))
        .ok_or_else(|| host(HostResourceFailure { phase, requested: None }))?;
    let width_count = Count::from_u64(u64::try_from(widths).map_err(|_| host(HostResourceFailure { phase, requested: None }))?);
    let base_admin = width_count.try_mul(&Count::from_u64(32)).map_err(host)?;
    let next_held = state.usage.held.add(&base).map_err(host)?;
    let used = state.usage.spent_or_peak.add(&state.usage.held).map_err(host)?;
    let before_growth = used.add(&base).map_err(host)?;
    let growth = plan_growth(state, cost, &before_growth, &next_held, &base_admin).map_err(host)?;
    let admin = Counters {
        work: base_admin.try_add(&growth.work).map_err(host)?,
        allocation_request_bytes: growth.request_bytes.try_clone().map_err(host)?,
        ..Counters::zero()
    };
    let attempted = base.add(&admin).map_err(host)?;
    let proposed = used.add(&attempted).map_err(host)?;
    if let Some(ceiling) = &state.ceiling {
        check_admission_ceiling(state, ceiling, &proposed, &attempted, &cost.proposed_depth, phase)?;
    }
    let next_spent = state
        .usage
        .spent_or_peak
        .add(&Counters {
            work: base_admin,
            ..Counters::zero()
        })
        .map_err(host)?;
    let spent_upper = if let Some(last) = growth.steps.last() {
        last.spent.add(&next_held).map_err(host)?
    } else {
        next_spent.add(&next_held).map_err(host)?
    };
    Ok(PreparedAdmission {
        base,
        next_spent,
        next_held,
        growth,
        spent_upper,
    })
}

fn assert_unstopped(state: &AccountState) {
    // inv:execution:exhaustion-cannot-masquerade-as-completion
    assert!(state.failure.is_none(), "productive admission after account stop");
}

fn assert_within_ceiling(proposed: &Counters, depth: &Count, ceiling: &Ceilings) {
    // inv:execution:the-allowance-bounds-accounted-work-and-resolver-calls
    assert!(
        proposed.work.cmp_exact(&ceiling.work) != Ordering::Greater
            && proposed.resolver_calls.cmp_exact(&ceiling.resolver_calls) != Ordering::Greater
            && proposed.allocation_request_bytes.cmp_exact(&ceiling.allocation_request_bytes) != Ordering::Greater
            && proposed
                .storage_reservation_bytes
                .cmp_exact(&ceiling.storage_reservation_bytes)
                != Ordering::Greater
            && depth.cmp_exact(&ceiling.depth) != Ordering::Greater,
        "admitted charge exceeds a finite ceiling"
    );
}

fn plan_growth(
    state: &AccountState,
    cost: &PrimitiveCost,
    proposed: &Counters,
    next_held: &Counters,
    base_admin: &Count,
) -> Result<GrowthPlan, HostResourceFailure> {
    let widths = [
        proposed.work.logical_width(),
        proposed.resolver_calls.logical_width(),
        proposed.allocation_request_bytes.logical_width(),
        proposed.storage_reservation_bytes.logical_width(),
        proposed.depth.logical_width().max(cost.proposed_depth.logical_width()),
        next_held.work.logical_width(),
        next_held.resolver_calls.logical_width(),
        next_held.allocation_request_bytes.logical_width(),
        next_held.storage_reservation_bytes.logical_width(),
        next_held.depth.logical_width(),
        cost.proposed_depth.logical_width(),
        state.usage.allocation_requests.logical_width(),
        state.usage.storage_requests.logical_width(),
        state.usage.live_buffer_bytes.logical_width(),
        state.usage.peak_buffer_bytes.logical_width(),
    ];
    let mut widest = state.widest;
    let mut count = 0u64;
    let mut bytes = Count::zero();
    let mut spent = state.usage.spent_or_peak.add(&Counters {
        work: base_admin.try_clone()?,
        ..Counters::zero()
    })?;
    let mut allocation_requests = state.usage.allocation_requests.try_clone()?;
    let mut live_buffer_bytes = state.usage.live_buffer_bytes.try_clone()?;
    let mut peak_buffer_bytes = state.usage.peak_buffer_bytes.try_clone()?;
    let mut steps = Vec::new();
    steps.try_reserve_exact(widest.len()).map_err(|_| HostResourceFailure {
        phase: "meter.growth",
        requested: None,
    })?;
    for (identity, (recorded, proposed_width)) in widest.iter_mut().zip(widths).enumerate() {
        if proposed_width > *recorded && proposed_width > 2 {
            let new_bytes = Count::from_u64(u64::try_from(proposed_width).map_err(|_| HostResourceFailure {
                phase: "meter.growth",
                requested: None,
            })?)
            .try_mul(&Count::from_u64(4))?;
            let old_bytes = if *recorded > 2 {
                Count::from_u64(u64::try_from(*recorded).map_err(|_| HostResourceFailure {
                    phase: "meter.growth",
                    requested: None,
                })?)
                .try_mul(&Count::from_u64(4))?
            } else {
                Count::zero()
            };
            let live_delta = new_bytes.try_sub_known(&old_bytes)?;
            bytes = bytes.try_add(&new_bytes)?;
            count = count.checked_add(1).ok_or(HostResourceFailure {
                phase: "meter.growth",
                requested: None,
            })?;
            spent.work = spent.work.try_add(&Count::from_u64(32))?;
            spent.allocation_request_bytes = spent.allocation_request_bytes.try_add(&new_bytes)?;
            allocation_requests = allocation_requests.try_add(&Count::from_u64(1))?;
            live_buffer_bytes = live_buffer_bytes.try_add(&live_delta)?;
            if live_buffer_bytes.cmp_exact(&peak_buffer_bytes) == Ordering::Greater {
                peak_buffer_bytes = live_buffer_bytes.try_clone()?;
            }
            steps.push(GrowthStep {
                identity,
                width: proposed_width,
                spent: spent.copy()?,
                allocation_requests: allocation_requests.try_clone()?,
                live_buffer_bytes: live_buffer_bytes.try_clone()?,
                peak_buffer_bytes: peak_buffer_bytes.try_clone()?,
            });
            *recorded = proposed_width;
        }
    }
    let work = Count::from_u64(count).try_mul(&Count::from_u64(32))?;
    Ok(GrowthPlan {
        work,
        request_bytes: bytes,
        live_buffer_bytes,
        peak_buffer_bytes,
        steps,
    })
}

/// Where a logical resource request is accumulated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservationKind {
    /// Resident allocation capacity.
    Resident,
    /// Nonresident storage capacity.
    Nonresident,
}

/// A single admitted primitive with an unspent productive hold.
#[derive(Debug)]
pub struct Permit<'a> {
    account: &'a Context,
    base: Counters,
    depth: Count,
    request_kind: Option<ReservationKind>,
    started: bool,
    #[cfg(feature = "test-support")]
    observation: Option<(Rc<dyn AllocationObserver>, Option<u64>)>,
}

impl<'a> Permit<'a> {
    fn into_hold(mut self) -> Counters {
        self.started = true;
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            observer.account_hold(*ticket);
        }
        std::mem::replace(&mut self.base, Counters::zero())
    }

    /// Start the admitted primitive exactly once.
    ///
    /// # Errors
    /// Returns the account stop if an earlier required failure latched or prepared backing fails.
    pub fn start(mut self) -> Result<(), Stop<'a>> {
        let mut state = self.account.state.borrow_mut();
        if state.failure.is_some() {
            return Err(Stop {
                account: self.account,
                slot: FailureSlot::Productive,
            });
        }
        let next_requests = match self.request_kind {
            Some(ReservationKind::Resident) => state.usage.allocation_requests.try_add(&Count::from_u64(1)),
            Some(ReservationKind::Nonresident) => state.usage.storage_requests.try_add(&Count::from_u64(1)),
            None => Ok(Count::zero()),
        };
        let next_requests = match next_requests {
            Ok(value) => value,
            Err(cause) => {
                state.failure = Some(host(cause));
                return Err(Stop {
                    account: self.account,
                    slot: FailureSlot::Productive,
                });
            }
        };
        let next_depth = match self.depth.try_clone() {
            Ok(value) => value,
            Err(cause) => {
                state.failure = Some(host(cause));
                return Err(Stop {
                    account: self.account,
                    slot: FailureSlot::Productive,
                });
            }
        };
        let next_peak_depth = if self.depth.cmp_exact(&state.usage.spent_or_peak.depth) == Ordering::Greater {
            match self.depth.try_clone() {
                Ok(value) => Some(value),
                Err(cause) => {
                    state.failure = Some(host(cause));
                    return Err(Stop {
                        account: self.account,
                        slot: FailureSlot::Productive,
                    });
                }
            }
        } else {
            None
        };
        if !state.usage.held.sub_assign_known(&self.base) {
            state.failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "permit.start",
            }));
            return Err(Stop {
                account: self.account,
                slot: FailureSlot::Productive,
            });
        }
        if let Err(cause) = state.usage.spent_or_peak.add_prepared(&self.base) {
            state.failure = Some(host(cause));
            return Err(Stop {
                account: self.account,
                slot: FailureSlot::Productive,
            });
        }
        if let Some(depth) = next_peak_depth {
            state.usage.spent_or_peak.depth = depth;
        }
        state.usage.current_depth = next_depth;
        match self.request_kind {
            Some(ReservationKind::Resident) => state.usage.allocation_requests = next_requests,
            Some(ReservationKind::Nonresident) => state.usage.storage_requests = next_requests,
            None => {}
        }
        self.started = true;
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            observer.account_started(*ticket);
        }
        Ok(())
    }
}

/// Admit one prescribed consumer resolver invocation on a selected lane.
///
/// # Errors
/// Returns the account stop before the consumer is called on refusal.
pub fn admit_resolver_call<'a>(account: &Lane<'a>, phase: &'static str) -> Result<Permit<'a>, Stop<'a>> {
    account.admit(
        phase,
        PrimitiveCost {
            work: Count::from_u64(64),
            resolver_calls: Count::from_u64(1),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
    )
}

/// Admit one full logical resident allocation request on a selected lane.
///
/// # Errors
/// Returns the account stop before the host request on refusal.
pub fn admit_allocation<'a>(account: &Lane<'a>, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>> {
    let mut permit = account.admit(
        phase,
        PrimitiveCost {
            work: Count::from_u64(32),
            resolver_calls: Count::zero(),
            allocation_request_bytes: requested,
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
    )?;
    permit.request_kind = Some(ReservationKind::Resident);
    Ok(permit)
}

/// Admit one full logical nonresident storage reservation on a selected lane.
///
/// # Errors
/// Returns the account stop before the store request on refusal.
pub fn admit_storage_reservation<'a>(account: &Lane<'a>, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>> {
    let mut permit = account.admit(
        phase,
        PrimitiveCost {
            work: Count::from_u64(32),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: requested,
            proposed_depth: Count::zero(),
        },
    )?;
    permit.request_kind = Some(ReservationKind::Nonresident);
    Ok(permit)
}

/// Perform one actual host allocation after its logical request is admitted and started.
///
/// # Errors
/// Returns the same account stop on admission refusal or a latched host failure.
pub fn request_allocation<'a, T>(
    account: &Lane<'a>,
    phase: &'static str,
    point: &'static str,
    requested: Count,
    request: impl FnOnce() -> Result<T, HostResourceFailure>,
) -> Result<T, Stop<'a>> {
    #[cfg(feature = "test-support")]
    let observer = account.context.allocation_observer.borrow().as_ref().cloned();
    #[cfg(feature = "test-support")]
    let ticket = observer.as_ref().and_then(|observer| observer.requested(point));
    #[cfg(feature = "test-support")]
    let suppression = AccountEventSuppression::new(account.context);
    #[cfg(not(feature = "test-support"))]
    let _ = point;

    let permit = match admit_allocation(account, phase, requested) {
        Ok(permit) => permit,
        Err(stop) => {
            #[cfg(feature = "test-support")]
            if let Some(observer) = &observer {
                observer.refused(ticket);
            }
            return Err(stop);
        }
    };
    #[cfg(feature = "test-support")]
    if let Some(observer) = &observer {
        observer.admitted(ticket);
    }
    #[cfg(feature = "test-support")]
    if let Err(stop) = permit.start() {
        if let Some(observer) = &observer {
            observer.refused(ticket);
        }
        return Err(stop);
    }
    #[cfg(not(feature = "test-support"))]
    permit.start()?;
    #[cfg(feature = "test-support")]
    drop(suppression);
    #[cfg(feature = "test-support")]
    if let Some(observer) = &observer
        && observer.started(ticket)
    {
        observer.failed(ticket);
        return Err(account.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
            phase,
            requested: None,
        })));
    }
    #[cfg(feature = "test-support")]
    let suspension = observer.map(SuspendedAllocationAnnotation::new);
    match request() {
        Ok(value) => {
            #[cfg(feature = "test-support")]
            if let Some(observer) = &suspension {
                observer.observer.completed(ticket);
            }
            Ok(value)
        }
        Err(cause) => {
            #[cfg(feature = "test-support")]
            if let Some(observer) = &suspension {
                observer.observer.failed(ticket);
            }
            Err(account.fail(OperationFailure::HostResourceFailure(cause)))
        }
    }
}

/// Observe one physical request whose logical request has already started.
/// The caller retains the pending reservation and settles any failure.
#[cfg(feature = "value")]
pub(crate) fn perform_admitted_allocation<T>(
    account: &Lane<'_>,
    phase: &'static str,
    point: &'static str,
    request: impl FnOnce() -> Result<T, HostResourceFailure>,
) -> Result<T, HostResourceFailure> {
    #[cfg(feature = "test-support")]
    let observer = account.context.allocation_observer.borrow().as_ref().cloned();
    #[cfg(feature = "test-support")]
    let ticket = observer
        .as_ref()
        .and_then(|observer| observer.internal_requested(phase, point));
    #[cfg(feature = "test-support")]
    if let Some(observer) = &observer {
        observer.admitted(ticket);
        if observer.started(ticket) {
            observer.failed(ticket);
            return Err(HostResourceFailure { phase, requested: None });
        }
    }
    #[cfg(not(feature = "test-support"))]
    let _ = (account, phase, point);
    let result = request();
    #[cfg(feature = "test-support")]
    if let Some(observer) = &observer {
        match &result {
            Ok(_) => observer.completed(ticket),
            Err(_) => observer.failed(ticket),
        }
    }
    result
}

/// A resource's previously admitted closing authority.
#[derive(Debug)]
pub struct ClosingLease<'a> {
    account: &'a Context,
    remaining: Counters,
    physical: PhysicalOutcome,
    acquisition_pending: bool,
    reservation_key: Option<usize>,
    closed: bool,
    #[cfg(feature = "test-support")]
    observation: Option<(Rc<dyn AllocationObserver>, Option<u64>)>,
}

impl Context {
    /// Reserve closing work before acquiring the resource it will settle.
    ///
    /// # Errors
    /// Returns the borrowed stop if the quote cannot be admitted.
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'_>, Stop<'_>> {
        if cost.depth.cmp_exact(&Count::zero()) != Ordering::Equal {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase,
            })));
        }
        let quote = PrimitiveCost {
            work: cost.work,
            resolver_calls: cost.resolver_calls,
            allocation_request_bytes: cost.allocation_request_bytes,
            storage_reservation_bytes: cost.storage_reservation_bytes,
            proposed_depth: Count::zero(),
        };
        let permit = self.admit(phase, quote)?;
        let mut state = self.state.borrow_mut();
        let Some(next) = state.outstanding.checked_add(1) else {
            drop(state);
            return Err(self.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
                phase,
                requested: None,
            })));
        };
        state.outstanding = next;
        drop(state);
        #[cfg(feature = "test-support")]
        let observation = permit
            .observation
            .as_ref()
            .map(|(observer, ticket)| (Rc::clone(observer), *ticket));
        Ok(ClosingLease {
            account: self,
            remaining: permit.into_hold(),
            physical: PhysicalOutcome::Pending,
            acquisition_pending: false,
            reservation_key: None,
            closed: false,
            #[cfg(feature = "test-support")]
            observation,
        })
    }
}

impl<'a> ClosingLease<'a> {
    /// Borrow the retained closing cause, if one has been recorded.
    #[must_use]
    pub fn failure(&self) -> Option<Stop<'a>> {
        self.account.state.borrow().close_failure.as_ref()?;
        Some(Stop {
            account: self.account,
            slot: FailureSlot::Closing,
        })
    }

    /// Record one actual physical release without settling its logical checkpoint.
    ///
    /// # Errors
    /// Refuses a duplicate or completed physical signal.
    pub fn record_release(&mut self, failure: Option<OperationFailure>) -> Result<(), ReleaseSignalFailure> {
        if self.closed {
            return Err(ReleaseSignalFailure::Duplicate);
        }
        if self.physical != PhysicalOutcome::Pending {
            return Err(ReleaseSignalFailure::InvalidState);
        }
        self.physical = if let Some(cause) = failure {
            self.fail(cause);
            PhysicalOutcome::Failed
        } else {
            PhysicalOutcome::Succeeded
        };
        if let Some(key) = self.reservation_key {
            let mut state = self.account.state.borrow_mut();
            let Some(record) = state.reservations.get_mut(key) else {
                return Err(ReleaseSignalFailure::InvalidState);
            };
            record.physical = self.physical;
        }
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            observer.account_closed(*ticket);
        }
        Ok(())
    }

    /// Return the original lease until physical release and its checkpoint are settled.
    ///
    /// # Errors
    /// Returns the same lease while its recorded release is absent or failed.
    // Justified: the declared retained close returns its original prepaid lease while pending.
    #[expect(
        clippy::result_large_err,
        reason = "A pending close must retain its original inline authority."
    )]
    pub fn try_close(mut self) -> Result<(), Self> {
        if self.physical != PhysicalOutcome::Succeeded || !self.release_unused() {
            Err(self)
        } else {
            Ok(())
        }
    }

    fn release_unused(&mut self) -> bool {
        if self.closed {
            return false;
        }
        let mut state = self.account.state.borrow_mut();
        if !state.usage.held.contains(&self.remaining) || state.outstanding == 0 {
            return false;
        }
        if let Some(key) = self.reservation_key {
            let Some(record) = state.reservations.get(key) else {
                return false;
            };
            if record.phase == ReservationPhase::Settled
                || (record.phase == ReservationPhase::Acquired && record.physical != PhysicalOutcome::Succeeded)
                || !record.close_quote.contains(&self.remaining)
                || (record.phase == ReservationPhase::Acquired && !record.release_started && !record.transferred_to_close)
            {
                return false;
            }
            if record.phase == ReservationPhase::Acquired
                && record.kind == ReservationKind::Resident
                && state.usage.live_buffer_bytes.cmp_exact(&record.capacity) == Ordering::Less
            {
                return false;
            }
        }
        if !state.usage.held.sub_assign_known(&self.remaining) {
            return false;
        }
        if let Some(key) = self.reservation_key {
            let AccountState { usage, reservations, .. } = &mut *state;
            let Some(record) = reservations.get_mut(key) else {
                return false;
            };
            if record.phase == ReservationPhase::Acquired
                && record.kind == ReservationKind::Resident
                && !usage.live_buffer_bytes.sub_assign_known(&record.capacity)
            {
                return false;
            }
            record.phase = ReservationPhase::Settled;
        }
        // The entry check refused a zero outstanding count, so this is an exact decrement.
        state.outstanding = state.outstanding.saturating_sub(1);
        self.closed = true;
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            observer.account_settled(*ticket);
        }
        true
    }

    /// Admit additional closing credit before a resource extension.
    ///
    /// # Errors
    /// Returns the account stop without changing the existing close authority on refusal.
    pub fn enlarge(&mut self, cost: Counters) -> Result<(), Stop<'a>> {
        if cost.depth.cmp_exact(&Count::zero()) != Ordering::Equal {
            return Err(self.account.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "close.enlarge",
            })));
        }
        let next = match self.remaining.add(&cost) {
            Ok(value) => value,
            Err(cause) => return Err(self.account.fail(host(cause))),
        };
        let next_record_quote = if let Some(key) = self.reservation_key {
            let result = {
                let state = self.account.state.borrow();
                state.reservations.get(key).map(|record| record.close_quote.add(&cost))
            };
            match result {
                Some(Ok(value)) => Some(value),
                Some(Err(cause)) => return Err(self.account.fail(host(cause))),
                None => {
                    return Err(self.account.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                        adapter: "account",
                        phase: "reservation.identity",
                    })));
                }
            }
        } else {
            None
        };
        let quote = PrimitiveCost {
            work: cost.work,
            resolver_calls: cost.resolver_calls,
            allocation_request_bytes: cost.allocation_request_bytes,
            storage_reservation_bytes: cost.storage_reservation_bytes,
            proposed_depth: Count::zero(),
        };
        let permit = self.account.admit("close.enlarge", quote)?;
        self.remaining = next;
        if let (Some(key), Some(next_quote)) = (self.reservation_key, next_record_quote)
            && let Some(record) = self.account.state.borrow_mut().reservations.get_mut(key)
        {
            record.close_quote = next_quote;
        }
        drop(permit.into_hold());
        Ok(())
    }

    /// Spend only an already admitted portion of this lease.
    ///
    /// # Errors
    /// Returns a closing stop if the quote exceeds this lease or settlement backing fails.
    // Justified: The frozen public lease method consumes its complete quoted primitive value.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "The frozen capability interface consumes a complete primitive cost."
    )]
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'a>> {
        let base = match cost.counters() {
            Ok(value) => value,
            Err(cause) => return Err(self.account.fail(host(cause))),
        };
        if !self.remaining.contains(&base) {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "close.settle",
            })));
        }
        let mut state = self.account.state.borrow_mut();
        let next_spent = state.usage.spent_or_peak.add(&base);
        let next_held = state.usage.held.sub_known(&base);
        let next_remaining = self.remaining.sub_known(&base);
        match next_spent.and_then(|spent| next_held.and_then(|held| next_remaining.map(|remaining| (spent, held, remaining)))) {
            Ok((spent, held, remaining)) => {
                state.usage.spent_or_peak = spent;
                state.usage.held = held;
                self.remaining = remaining;
                Ok(())
            }
            Err(cause) => {
                if state.close_failure.is_none() {
                    state.close_failure = Some(host(cause));
                }
                Err(Stop {
                    account: self.account,
                    slot: FailureSlot::Closing,
                })
            }
        }
    }

    /// Retain the first failed release cause without losing this lease.
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a> {
        let mut state = self.account.state.borrow_mut();
        if state.close_failure.is_none() {
            state.close_failure = Some(cause);
        }
        Stop {
            account: self.account,
            slot: FailureSlot::Closing,
        }
    }

    /// End the obligation after its owner's declared release checkpoint.
    ///
    /// # Errors
    /// Returns a closing stop if held-credit settlement detects an invalid obligation.
    pub fn close(mut self) -> Result<(), Stop<'a>> {
        let mut state = self.account.state.borrow_mut();
        if !state.usage.held.sub_assign_known(&self.remaining) {
            if state.close_failure.is_none() {
                state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "close.finish",
                }));
            }
            return Err(Stop {
                account: self.account,
                slot: FailureSlot::Closing,
            });
        }
        let Some(next) = state.outstanding.checked_sub(1) else {
            if state.close_failure.is_none() {
                state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "close.finish",
                }));
            }
            return Err(Stop {
                account: self.account,
                slot: FailureSlot::Closing,
            });
        };
        state.outstanding = next;
        self.closed = true;
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            observer.account_settled(*ticket);
        }
        if state.close_failure.is_some() {
            Err(Stop {
                account: self.account,
                slot: FailureSlot::Closing,
            })
        } else {
            Ok(())
        }
    }
}

impl Drop for ClosingLease<'_> {
    fn drop(&mut self) {
        if self.closed {
            return;
        }
        if self.acquisition_pending && self.release_unused() {
            return;
        }
        let mut state = self.account.state.borrow_mut();
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            observer.account_dropped(*ticket);
        }
        if state.close_failure.is_none() {
            state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "close.unsettled",
            }));
        }
    }
}

impl Context {
    fn prepare_atomic_records<'a>(
        &'a self,
        resources: &[AtomicResource],
    ) -> Result<(Vec<ReservationRecord>, Vec<PendingResident<'a>>, Count, Count), Stop<'a>> {
        let count = resources.len();
        let mut records = Vec::new();
        let mut pending = Vec::new();
        if records.try_reserve(count).is_err() || pending.try_reserve(count).is_err() {
            return Err(self.fail(host(HostResourceFailure {
                phase: "atomic.prepare",
                requested: None,
            })));
        }
        {
            let mut state = self.state.borrow_mut();
            if state.reservations.len().checked_add(count).is_none()
                || state.outstanding.checked_add(count).is_none()
                || state.reservations.try_reserve(count).is_err()
            {
                drop(state);
                return Err(self.fail(host(HostResourceFailure {
                    phase: "atomic.prepare",
                    requested: None,
                })));
            }
        }
        let mut allocation_count = Count::zero();
        let mut storage_count = Count::zero();
        for resource in resources {
            records.push(self.prepare_reservation_record(
                "atomic.prepare",
                resource.kind,
                &resource.capacity,
                &resource.close,
            )?);
            let capacity = if resource.kind == ReservationKind::Resident {
                allocation_count = allocation_count
                    .try_add(&Count::from_u64(1))
                    .map_err(|cause| self.fail(host(cause)))?;
                Some(
                    self.prepare_resident(&resource.capacity)
                        .map_err(|cause| self.fail(host(cause)))?,
                )
            } else {
                storage_count = storage_count
                    .try_add(&Count::from_u64(1))
                    .map_err(|cause| self.fail(host(cause)))?;
                None
            };
            pending.push(PendingResident { account: self, capacity });
        }
        Ok((records, pending, allocation_count, storage_count))
    }

    fn prepare_reservation_record(
        &self,
        phase: &'static str,
        kind: ReservationKind,
        capacity: &Count,
        close: &Counters,
    ) -> Result<ReservationRecord, Stop<'_>> {
        let capacity = capacity.try_clone().map_err(|cause| self.fail(host(cause)))?;
        let close_quote = close.copy().map_err(|cause| self.fail(host(cause)))?;
        let mut state = self.state.borrow_mut();
        if state.reservations.len() == usize::MAX || state.reservations.try_reserve(1).is_err() {
            drop(state);
            return Err(self.fail(host(HostResourceFailure { phase, requested: None })));
        }
        Ok(ReservationRecord {
            kind,
            capacity,
            close_quote,
            phase: ReservationPhase::Prepared,
            physical: PhysicalOutcome::Pending,
            release_started: false,
            transferred_to_close: false,
        })
    }

    fn install_reservation_record(&self, record: ReservationRecord) -> usize {
        let mut state = self.state.borrow_mut();
        let key = state.reservations.len();
        state.reservations.push(record);
        key
    }

    fn record_acquired(&self, key: Option<usize>) {
        let mut state = self.state.borrow_mut();
        let AccountState {
            usage,
            reservations,
            close_failure,
            ..
        } = &mut *state;
        let Some(record) = key.and_then(|key| reservations.get_mut(key)) else {
            if close_failure.is_none() {
                *close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "reservation.identity",
                }));
            }
            return;
        };
        if record.phase != ReservationPhase::Prepared {
            if close_failure.is_none() {
                *close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "reservation.acquisition-duplicate",
                }));
            }
            return;
        }
        record.phase = ReservationPhase::Acquired;
        if record.kind == ReservationKind::Resident {
            usage.live_buffer_bytes.add_acquired(&record.capacity);
            if usage.live_buffer_bytes.cmp_exact(&usage.peak_buffer_bytes) == Ordering::Greater {
                usage.peak_buffer_bytes.assign_prepared(&usage.live_buffer_bytes);
            }
        }
    }

    fn prepare_resident(&self, capacity: &Count) -> Result<Count, HostResourceFailure> {
        let guard_capacity = capacity.try_clone()?;
        let mut state = self.state.borrow_mut();
        let next_pending = state.pending_resident.try_add(capacity)?;
        let upper = state.usage.live_buffer_bytes.try_add(&next_pending)?;
        let width = upper.logical_width().checked_add(1).ok_or(HostResourceFailure {
            phase: "reservation.prepare",
            requested: None,
        })?;
        state.usage.live_buffer_bytes.prepare_width(width)?;
        state.usage.peak_buffer_bytes.prepare_width(width)?;
        state.pending_resident = next_pending;
        Ok(guard_capacity)
    }

    fn release_pending(&self, capacity: &Count) {
        let mut state = self.state.borrow_mut();
        if !state.pending_resident.sub_assign_known(capacity) && state.close_failure.is_none() {
            state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "reservation.pending",
            }));
        }
    }

    /// Admit a logical request together with its already quoted closing authority.
    ///
    /// # Errors
    /// Returns the account stop if the request quote, closing hold, or observation backing fails.
    pub fn reserve_resource(
        &self,
        phase: &'static str,
        kind: ReservationKind,
        capacity: Count,
        cost: PrimitiveCost,
        close: Counters,
    ) -> Result<ReservationPermit<'_>, Stop<'_>> {
        let zero = Count::zero();
        let valid = match kind {
            ReservationKind::Resident => {
                cost.allocation_request_bytes.cmp_exact(&capacity) == Ordering::Equal
                    && cost.storage_reservation_bytes.cmp_exact(&zero) == Ordering::Equal
            }
            ReservationKind::Nonresident => {
                cost.storage_reservation_bytes.cmp_exact(&capacity) == Ordering::Equal
                    && cost.allocation_request_bytes.cmp_exact(&zero) == Ordering::Equal
            }
        };
        if !valid {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase,
            })));
        }
        let record = self.prepare_reservation_record(phase, kind, &capacity, &close)?;
        let mut lease = self.hold_close(phase, close)?;
        let mut permit = match self.admit(phase, cost) {
            Ok(value) => value,
            Err(stop) => {
                lease.release_unused();
                return Err(stop);
            }
        };
        permit.request_kind = Some(kind);
        let pending_capacity = if kind == ReservationKind::Resident {
            match self.prepare_resident(&capacity) {
                Ok(value) => Some(value),
                Err(cause) => {
                    lease.release_unused();
                    return Err(self.fail(host(cause)));
                }
            }
        } else {
            None
        };
        lease.reservation_key = Some(self.install_reservation_record(record));
        lease.acquisition_pending = true;
        Ok(ReservationPermit {
            account: self,
            permit,
            lease,
            capacity,
            kind,
            coordinate: LaneCoordinate::Root,
            pending: PendingResident {
                account: self,
                capacity: pending_capacity,
            },
        })
    }

    /// Admit retention of existing caller-owned content without inventing a request.
    ///
    /// # Errors
    /// Returns the account stop before custody transfers if the quote or backing fails.
    pub fn admit_custody(
        &self,
        phase: &'static str,
        kind: ReservationKind,
        capacity: Count,
        cost: PrimitiveCost,
        close: Counters,
    ) -> Result<CustodyPermit<'_>, Stop<'_>> {
        if cost.allocation_request_bytes.cmp_exact(&Count::zero()) != Ordering::Equal
            || cost.storage_reservation_bytes.cmp_exact(&Count::zero()) != Ordering::Equal
        {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase,
            })));
        }
        let record = self.prepare_reservation_record(phase, kind, &capacity, &close)?;
        let mut lease = self.hold_close(phase, close)?;
        let permit = match self.admit(phase, cost) {
            Ok(value) => value,
            Err(stop) => {
                lease.release_unused();
                return Err(stop);
            }
        };
        let pending_capacity = if kind == ReservationKind::Resident {
            match self.prepare_resident(&capacity) {
                Ok(value) => Some(value),
                Err(cause) => {
                    lease.release_unused();
                    return Err(self.fail(host(cause)));
                }
            }
        } else {
            None
        };
        lease.reservation_key = Some(self.install_reservation_record(record));
        lease.acquisition_pending = true;
        Ok(CustodyPermit {
            account: self,
            permit,
            lease,
            capacity,
            kind,
            coordinate: LaneCoordinate::Root,
            pending: PendingResident {
                account: self,
                capacity: pending_capacity,
            },
        })
    }
}

impl<'a> Lane<'a> {
    /// Admit a resource request on this selected lane.
    ///
    /// # Errors
    /// Returns the borrowed stop before the physical request on refusal.
    pub fn reserve_resource(
        &self,
        phase: &'static str,
        kind: ReservationKind,
        capacity: Count,
        cost: PrimitiveCost,
        close: Counters,
    ) -> Result<ReservationPermit<'a>, Stop<'a>> {
        let mut permit = self.context.reserve_resource(phase, kind, capacity, cost, close)?;
        permit.coordinate = self.coordinate;
        Ok(permit)
    }

    /// Admit custody of an existing resource on this selected lane.
    ///
    /// # Errors
    /// Returns the borrowed stop without taking the caller's resource on refusal.
    pub fn admit_custody(
        &self,
        phase: &'static str,
        kind: ReservationKind,
        capacity: Count,
        cost: PrimitiveCost,
        close: Counters,
    ) -> Result<CustodyPermit<'a>, Stop<'a>> {
        let mut permit = self.context.admit_custody(phase, kind, capacity, cost, close)?;
        permit.coordinate = self.coordinate;
        Ok(permit)
    }
}

#[derive(Debug)]
struct PendingResident<'a> {
    account: &'a Context,
    capacity: Option<Count>,
}

impl PendingResident<'_> {
    fn release(&mut self) {
        if let Some(capacity) = self.capacity.take() {
            self.account.release_pending(&capacity);
        }
    }
}

impl Drop for PendingResident<'_> {
    fn drop(&mut self) {
        self.release();
    }
}

/// A request whose cost and closing authority are admitted but not started.
#[derive(Debug)]
pub struct ReservationPermit<'a> {
    account: &'a Context,
    permit: Permit<'a>,
    lease: ClosingLease<'a>,
    capacity: Count,
    kind: ReservationKind,
    coordinate: LaneCoordinate,
    pending: PendingResident<'a>,
}

impl<'a> ReservationPermit<'a> {
    /// Spend the admitted logical request before backing is attempted.
    ///
    /// # Errors
    /// Returns the account stop if the request cannot start.
    pub fn start(self) -> Result<PendingReservation<'a>, Stop<'a>> {
        let Self {
            account,
            permit,
            mut lease,
            capacity,
            kind,
            coordinate,
            pending,
        } = self;
        permit.start()?;
        lease.acquisition_pending = false;
        Ok(PendingReservation {
            account,
            lease,
            capacity,
            kind,
            coordinate,
            pending,
        })
    }
}

/// A started request awaiting its actual backing outcome.
#[derive(Debug)]
pub struct PendingReservation<'a> {
    account: &'a Context,
    lease: ClosingLease<'a>,
    capacity: Count,
    kind: ReservationKind,
    coordinate: LaneCoordinate,
    pending: PendingResident<'a>,
}

impl<'a> PendingReservation<'a> {
    /// Record actual acquisition without a second request charge.
    #[must_use]
    pub fn acquired(self) -> RetainedReservation<'a> {
        let Self {
            account,
            lease,
            capacity,
            kind,
            coordinate,
            mut pending,
        } = self;
        if kind == ReservationKind::Resident {
            pending.release();
        }
        account.record_acquired(lease.reservation_key);
        RetainedReservation {
            account,
            lease,
            capacity,
            settlement_lane: coordinate,
            physical: PhysicalOutcome::Pending,
            completed: false,
            release_started: false,
        }
    }

    /// Record a returned backing failure without adding live capacity.
    #[must_use]
    pub fn failed(self, cause: OperationFailure) -> Stop<'a> {
        let Self {
            account,
            mut lease,
            mut pending,
            ..
        } = self;
        pending.release();
        lease.release_unused();
        account.fail(cause)
    }
}

/// Admission to retain caller-owned content after it is accepted.
#[derive(Debug)]
pub struct CustodyPermit<'a> {
    account: &'a Context,
    permit: Permit<'a>,
    lease: ClosingLease<'a>,
    capacity: Count,
    kind: ReservationKind,
    coordinate: LaneCoordinate,
    pending: PendingResident<'a>,
}

impl<'a> CustodyPermit<'a> {
    /// Accept custody after the admitted content action starts.
    ///
    /// # Errors
    /// Returns a borrowed stop without transferring custody on a start refusal.
    pub fn accept(self) -> Result<RetainedReservation<'a>, Stop<'a>> {
        let Self {
            account,
            permit,
            mut lease,
            capacity,
            kind,
            coordinate,
            mut pending,
        } = self;
        permit.start()?;
        lease.acquisition_pending = false;
        if kind == ReservationKind::Resident {
            pending.release();
        }
        account.record_acquired(lease.reservation_key);
        Ok(RetainedReservation {
            account,
            lease,
            capacity,
            settlement_lane: coordinate,
            physical: PhysicalOutcome::Pending,
            completed: false,
            release_started: false,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PhysicalOutcome {
    Pending,
    Succeeded,
    Failed,
}

/// A retained logical reservation and its original closing authority.
#[derive(Debug)]
pub struct RetainedReservation<'a> {
    account: &'a Context,
    lease: ClosingLease<'a>,
    capacity: Count,
    settlement_lane: LaneCoordinate,
    physical: PhysicalOutcome,
    completed: bool,
    release_started: bool,
}

/// A bookkeeping-input refusal, separate from a productive stop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseSignalFailure {
    /// The release permit has already completed its one settlement.
    Duplicate,
    /// The physical outcome is already recorded or absent for this signal.
    InvalidState,
}

/// The prepaid release transition at its prescribed checkpoint.
#[derive(Debug)]
pub struct ReleasePermit<'r, 'a> {
    reservation: &'r mut RetainedReservation<'a>,
    completed: bool,
}

impl<'a> RetainedReservation<'a> {
    /// Borrow the original logical capacity without copying it.
    #[must_use]
    pub fn capacity(&self) -> &Count {
        &self.capacity
    }

    /// Check the current settlement lane without moving this authority.
    #[must_use]
    pub fn belongs_to(&self, lane: &Lane<'_>) -> bool {
        std::ptr::eq(self.account, lane.context) && self.settlement_lane == lane.coordinate
    }

    /// Transfer the reservation's original closing authority to a borrowed result.
    #[must_use]
    pub fn into_close(self) -> ClosingLease<'a> {
        let Self { lease, .. } = self;
        if let Some(key) = lease.reservation_key
            && let Some(record) = lease.account.state.borrow_mut().reservations.get_mut(key)
        {
            record.transferred_to_close = true;
        }
        lease
    }

    /// Record one actual physical release outcome before its logical checkpoint.
    ///
    /// # Errors
    /// Returns a bookkeeping refusal for a duplicate or completed signal.
    pub fn record_release(&mut self, failure: Option<OperationFailure>) -> Result<(), ReleaseSignalFailure> {
        if self.completed {
            return Err(ReleaseSignalFailure::Duplicate);
        }
        if self.physical != PhysicalOutcome::Pending {
            return Err(ReleaseSignalFailure::InvalidState);
        }
        self.lease.record_release(failure)?;
        self.physical = self.lease.physical;
        Ok(())
    }

    /// Start only the already held release work at its declared checkpoint.
    ///
    /// # Errors
    /// Returns the retained closing stop if the release cost exceeds its hold.
    pub fn release_permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReleasePermit<'r, 'a>, Stop<'a>> {
        if self.completed || self.release_started {
            return Err(self.account.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "reservation.release-duplicate",
            })));
        }
        self.lease.settle(cost)?;
        self.release_started = true;
        if let Some(key) = self.lease.reservation_key
            && let Some(record) = self.account.state.borrow_mut().reservations.get_mut(key)
        {
            record.release_started = true;
        }
        Ok(ReleasePermit {
            reservation: self,
            completed: false,
        })
    }
}

impl<'a> ReleasePermit<'_, 'a> {
    fn complete_success(&mut self) -> Result<(), ReleaseSignalFailure> {
        let reservation = &mut *self.reservation;
        if !reservation.lease.release_unused() {
            return Err(ReleaseSignalFailure::InvalidState);
        }
        reservation.completed = true;
        self.completed = true;
        Ok(())
    }

    /// Record a new physical success and complete its prepaid release once.
    ///
    /// # Errors
    /// Returns `InvalidState` after a recorded outcome or `Duplicate` after completion.
    pub fn succeeded(&mut self) -> Result<(), ReleaseSignalFailure> {
        if self.completed {
            return Err(ReleaseSignalFailure::Duplicate);
        }
        if self.reservation.physical != PhysicalOutcome::Pending {
            return Err(ReleaseSignalFailure::InvalidState);
        }
        self.reservation.record_release(None)?;
        self.complete_success()
    }

    /// Record a new physical failure and retain its closing cause.
    ///
    /// # Errors
    /// Returns `InvalidState` after a recorded outcome or `Duplicate` after completion.
    pub fn failed(&mut self, cause: OperationFailure) -> Result<Stop<'a>, ReleaseSignalFailure> {
        if self.completed {
            return Err(ReleaseSignalFailure::Duplicate);
        }
        if self.reservation.physical != PhysicalOutcome::Pending {
            return Err(ReleaseSignalFailure::InvalidState);
        }
        self.reservation.record_release(Some(cause))?;
        self.reservation.completed = true;
        self.completed = true;
        Ok(Stop {
            account: self.reservation.account,
            slot: FailureSlot::Closing,
        })
    }

    /// Complete a previously recorded physical outcome without another signal.
    ///
    /// # Errors
    /// Returns `InvalidState` without a record or `Duplicate` after completion.
    pub fn complete_recorded(&mut self) -> Result<Option<Stop<'a>>, ReleaseSignalFailure> {
        if self.completed {
            return Err(ReleaseSignalFailure::Duplicate);
        }
        match self.reservation.physical {
            PhysicalOutcome::Pending => Err(ReleaseSignalFailure::InvalidState),
            PhysicalOutcome::Succeeded => self.complete_success().map(|()| None),
            PhysicalOutcome::Failed => {
                self.completed = true;
                self.reservation.completed = true;
                Ok(self.reservation.lease.failure())
            }
        }
    }
}

/// One declared logical workspace reservation in an atomic call.
#[derive(Debug)]
pub struct AtomicResource {
    /// The fixed request dimension for this resource.
    pub kind: ReservationKind,
    /// Its full logical capacity, independent of host backing.
    pub capacity: Count,
    /// The prepaid release quote for its lifetime.
    pub close: Counters,
    /// Whether a returned call may transfer this reservation.
    pub retained_result: bool,
}

/// A refused bookkeeping signal for one atomic workspace entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AtomicSignalFailure {
    /// The supplied position is outside the declared roster.
    OutOfRoster,
    /// The same backing success was already recorded.
    Duplicate,
    /// The call is in a state that does not accept this signal.
    InvalidState,
}

/// One aggregate admission before any workspace backing or call dispatch.
#[derive(Debug)]
pub struct AtomicPermit<'a> {
    account: &'a Context,
    permit: Permit<'a>,
    call: Counters,
    depth: Count,
    requests: Counters,
    resources: Vec<AtomicResource>,
    coordinate: LaneCoordinate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AtomicPhase {
    Prepared,
    Entered,
    Returned,
    Stopped,
    Abandoned,
}

#[derive(Debug)]
struct AtomicSlot<'a> {
    reservation: Option<RetainedReservation<'a>>,
    pending: PendingResident<'a>,
    acquired: bool,
    retained_result: bool,
}

/// A prepared ordered roster whose requests are spent before backing.
#[derive(Debug)]
pub struct AtomicWorkspace<'a> {
    account: &'a Context,
    call: Counters,
    depth: Count,
    call_held: bool,
    slots: Vec<AtomicSlot<'a>>,
    next_backing: usize,
    phase: AtomicPhase,
    finished: bool,
}

/// A call already entered after every declared workspace acquisition.
#[derive(Debug)]
pub struct AtomicCall<'w, 'a> {
    workspace: &'w mut AtomicWorkspace<'a>,
    returned: bool,
}

impl<'a> AtomicWorkspace<'a> {
    /// Record one actual backing success in roster order.
    ///
    /// # Errors
    /// Refuses a duplicate, an outside position, or a signal out of order without mutation.
    pub fn acquired(&mut self, index: usize) -> Result<(), AtomicSignalFailure> {
        if index >= self.slots.len() {
            return Err(AtomicSignalFailure::OutOfRoster);
        }
        if self.phase != AtomicPhase::Prepared {
            return Err(AtomicSignalFailure::InvalidState);
        }
        if index < self.next_backing {
            return Err(AtomicSignalFailure::Duplicate);
        }
        if index != self.next_backing {
            return Err(AtomicSignalFailure::InvalidState);
        }
        let Some(next_backing) = self.next_backing.checked_add(1) else {
            return Err(AtomicSignalFailure::InvalidState);
        };
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(AtomicSignalFailure::OutOfRoster);
        };
        let Some(reservation) = slot.reservation.as_mut() else {
            return Err(AtomicSignalFailure::InvalidState);
        };
        slot.pending.release();
        reservation.lease.acquisition_pending = false;
        self.account.record_acquired(reservation.lease.reservation_key);
        slot.acquired = true;
        self.next_backing = next_backing;
        Ok(())
    }

    /// Record a backing failure without entering the opaque call.
    #[must_use]
    pub fn failed(&mut self, cause: OperationFailure) -> Stop<'a> {
        if self.phase != AtomicPhase::Prepared {
            return self.account.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "atomic.failed-state",
            }));
        }
        self.phase = AtomicPhase::Stopped;
        self.account.fail(cause)
    }

    /// Spend the admitted call cost once, after all backing succeeds.
    ///
    /// # Errors
    /// Refuses entry after a stopped call or incomplete roster.
    pub fn enter(&mut self) -> Result<AtomicCall<'_, 'a>, Stop<'a>> {
        if self.phase != AtomicPhase::Prepared || self.next_backing != self.slots.len() {
            return Err(self.account.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "atomic.enter-state",
            })));
        }
        let prepared = (|| {
            let state = self.account.state.borrow();
            if state.failure.is_some() {
                return Ok(None);
            }
            let spent = state.usage.spent_or_peak.add(&self.call)?;
            let held = state.usage.held.sub_known(&self.call)?;
            let depth = self.depth.try_clone()?;
            let peak_depth = if self.depth.cmp_exact(&state.usage.spent_or_peak.depth) == Ordering::Greater {
                Some(self.depth.try_clone()?)
            } else {
                None
            };
            Ok(Some((spent, held, depth, peak_depth)))
        })();
        let Some((spent, held, depth, peak_depth)) = prepared.map_err(|cause| self.account.fail(host(cause)))? else {
            return Err(Stop {
                account: self.account,
                slot: FailureSlot::Productive,
            });
        };
        {
            let mut state = self.account.state.borrow_mut();
            state.usage.spent_or_peak = spent;
            state.usage.held = held;
            if let Some(depth) = peak_depth {
                state.usage.spent_or_peak.depth = depth;
            }
            state.usage.current_depth = depth;
        }
        self.call_held = false;
        self.phase = AtomicPhase::Entered;
        Ok(AtomicCall {
            workspace: self,
            returned: false,
        })
    }

    /// Borrow an acquired reservation only after return or a stopped backing attempt.
    pub fn reservation(&mut self, index: usize) -> Option<&mut RetainedReservation<'a>> {
        if !matches!(self.phase, AtomicPhase::Returned | AtomicPhase::Stopped) {
            return None;
        }
        let slot = self.slots.get_mut(index)?;
        if slot.acquired { slot.reservation.as_mut() } else { None }
    }

    /// Transfer one declared retained result without a second acquisition.
    pub fn take_retained(&mut self, index: usize) -> Option<RetainedReservation<'a>> {
        if !matches!(self.phase, AtomicPhase::Returned | AtomicPhase::Stopped) {
            return None;
        }
        let slot = self.slots.get_mut(index)?;
        if slot.acquired && slot.retained_result {
            slot.reservation.take()
        } else {
            None
        }
    }

    /// Release unused holds only when no workspace obligation remains.
    ///
    /// # Errors
    /// Returns this workspace unchanged while a live or unfinished obligation remains.
    // Justified: the declared atomic finish returns its original workspace on refusal.
    #[expect(
        clippy::result_large_err,
        reason = "The complete workspace remains with its caller on refused finish."
    )]
    pub fn finish(mut self) -> Result<(), Self> {
        if matches!(self.phase, AtomicPhase::Entered | AtomicPhase::Abandoned)
            || self
                .slots
                .iter()
                .any(|slot| slot.acquired && slot.reservation.as_ref().is_some_and(|reservation| !reservation.lease.closed))
        {
            return Err(self);
        }
        if self.call_held {
            let next_held = {
                let state = self.account.state.borrow();
                state.usage.held.sub_known(&self.call)
            };
            let Ok(next_held) = next_held else {
                let mut state = self.account.state.borrow_mut();
                if state.close_failure.is_none() {
                    state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                        adapter: "account",
                        phase: "atomic.finish-hold",
                    }));
                }
                return Err(self);
            };
            self.account.state.borrow_mut().usage.held = next_held;
            self.call_held = false;
        }
        self.finished = true;
        Ok(())
    }
}

impl<'a> AtomicCall<'_, 'a> {
    /// Record the actual call return, including a returned operational cause.
    ///
    /// # Errors
    /// Returns the retained account stop for a returned failure.
    pub fn returned(mut self, failure: Option<OperationFailure>) -> Result<(), Stop<'a>> {
        self.returned = true;
        self.workspace.phase = AtomicPhase::Returned;
        if let Some(cause) = failure {
            Err(self.workspace.account.fail(cause))
        } else {
            Ok(())
        }
    }
}

impl Drop for AtomicCall<'_, '_> {
    fn drop(&mut self) {
        if !self.returned {
            self.workspace.phase = AtomicPhase::Abandoned;
            let mut state = self.workspace.account.state.borrow_mut();
            if state.close_failure.is_none() {
                state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "atomic.call-unreturned",
                }));
            }
        }
    }
}

impl Drop for AtomicWorkspace<'_> {
    fn drop(&mut self) {
        if !self.finished {
            let mut state = self.account.state.borrow_mut();
            if state.close_failure.is_none() {
                state.close_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase: "atomic.workspace-unsettled",
                }));
            }
        }
    }
}

impl Context {
    /// Admit one atomic call and its complete ordered workspace roster.
    ///
    /// # Errors
    /// Returns a borrowed stop before backing or dispatch on a malformed or refused quote.
    pub fn admit_atomic(
        &self,
        phase: &'static str,
        call: PrimitiveCost,
        workspace: Vec<AtomicResource>,
    ) -> Result<AtomicPermit<'_>, Stop<'_>> {
        if call.allocation_request_bytes.cmp_exact(&Count::zero()) != Ordering::Equal
            || call.storage_reservation_bytes.cmp_exact(&Count::zero()) != Ordering::Equal
        {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase,
            })));
        }
        let count =
            u64::try_from(workspace.len()).map_err(|_| self.fail(host(HostResourceFailure { phase, requested: None })))?;
        let request_work = Count::from_u64(count)
            .try_mul(&Count::from_u64(32))
            .map_err(|cause| self.fail(host(cause)))?;
        let mut requests = Counters {
            work: request_work,
            ..Counters::zero()
        };
        let mut close_total = Counters::zero();
        for resource in &workspace {
            if resource.close.depth.cmp_exact(&Count::zero()) != Ordering::Equal {
                return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                    adapter: "account",
                    phase,
                })));
            }
            close_total = close_total.add(&resource.close).map_err(|cause| self.fail(host(cause)))?;
            let dimension = match resource.kind {
                ReservationKind::Resident => &mut requests.allocation_request_bytes,
                ReservationKind::Nonresident => &mut requests.storage_reservation_bytes,
            };
            *dimension = dimension
                .try_add(&resource.capacity)
                .map_err(|cause| self.fail(host(cause)))?;
        }
        let call_base = call.counters().map_err(|cause| self.fail(host(cause)))?;
        let aggregate = call_base
            .add(&requests)
            .and_then(|value| value.add(&close_total))
            .map_err(|cause| self.fail(host(cause)))?;
        let depth = call.proposed_depth.try_clone().map_err(|cause| self.fail(host(cause)))?;
        let permit = self.admit(
            phase,
            PrimitiveCost {
                work: aggregate.work,
                resolver_calls: aggregate.resolver_calls,
                allocation_request_bytes: aggregate.allocation_request_bytes,
                storage_reservation_bytes: aggregate.storage_reservation_bytes,
                proposed_depth: call.proposed_depth,
            },
        )?;
        Ok(AtomicPermit {
            account: self,
            permit,
            call: call_base,
            depth,
            requests,
            resources: workspace,
            coordinate: LaneCoordinate::Root,
        })
    }
}

impl<'a> Lane<'a> {
    /// Admit one atomic call on this selected lane.
    ///
    /// # Errors
    /// Returns the borrowed stop before physical backing or dispatch.
    pub fn admit_atomic(
        &self,
        phase: &'static str,
        call: PrimitiveCost,
        workspace: Vec<AtomicResource>,
    ) -> Result<AtomicPermit<'a>, Stop<'a>> {
        let mut permit = self.context.admit_atomic(phase, call, workspace)?;
        permit.coordinate = self.coordinate;
        Ok(permit)
    }
}

/// A separate prepaid reservation for constructing a failure carrier.
#[derive(Debug)]
pub struct ReportReservation<'a> {
    account: &'a Context,
    remaining: Counters,
    released: bool,
}

/// One started report-encoding action borrowing its reservation.
#[derive(Debug)]
pub struct ReportPermit<'r, 'a> {
    reservation: &'r mut ReportReservation<'a>,
    bytes_remaining: Count,
}

impl Context {
    /// Reserve a requested failure carrier before productive widening.
    ///
    /// # Errors
    /// Returns the borrowed stop if the carrier quote cannot be admitted.
    pub fn hold_report(&self, phase: &'static str, cost: Counters) -> Result<ReportReservation<'_>, Stop<'_>> {
        if cost.depth.cmp_exact(&Count::zero()) != Ordering::Equal {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase,
            })));
        }
        let quote = PrimitiveCost {
            work: cost.work,
            resolver_calls: cost.resolver_calls,
            allocation_request_bytes: cost.allocation_request_bytes,
            storage_reservation_bytes: cost.storage_reservation_bytes,
            proposed_depth: Count::zero(),
        };
        let permit = self.admit(phase, quote)?;
        Ok(ReportReservation {
            account: self,
            remaining: permit.into_hold(),
            released: false,
        })
    }
}

impl<'a> ReportReservation<'a> {
    /// Start one encoding action entirely within the existing report hold.
    ///
    /// # Errors
    /// Returns a reporting stop if the action exceeds its hold or backing fails.
    // Justified: The frozen public report method consumes its complete quoted primitive value.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "The frozen report-permit interface consumes its complete quoted primitive."
    )]
    pub fn permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReportPermit<'r, 'a>, Stop<'a>> {
        let base = match cost.counters() {
            Ok(value) => value,
            Err(cause) => return Err(self.fail(host(cause))),
        };
        if !self.remaining.contains(&base) {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "report.permit",
            })));
        }
        let mut state = self.account.state.borrow_mut();
        let spent = state.usage.spent_or_peak.add(&base);
        let held = state.usage.held.sub_known(&base);
        let remaining = self.remaining.sub_known(&base);
        let (spent, held, remaining) =
            match spent.and_then(|spent| held.and_then(|held| remaining.map(|remaining| (spent, held, remaining)))) {
                Ok(value) => value,
                Err(cause) => {
                    if state.report_failure.is_none() {
                        state.report_failure = Some(host(cause));
                    }
                    return Err(Stop {
                        account: self.account,
                        slot: FailureSlot::Reporting,
                    });
                }
            };
        state.usage.spent_or_peak = spent;
        state.usage.held = held;
        self.remaining = remaining;
        drop(state);
        Ok(ReportPermit {
            reservation: self,
            bytes_remaining: base.allocation_request_bytes,
        })
    }

    /// Release any unspent report credit without clearing a productive latch.
    pub fn release(mut self) {
        self.release_inner();
    }

    fn fail(&self, cause: OperationFailure) -> Stop<'a> {
        let mut state = self.account.state.borrow_mut();
        if state.report_failure.is_none() {
            state.report_failure = Some(cause);
        }
        Stop {
            account: self.account,
            slot: FailureSlot::Reporting,
        }
    }

    fn release_inner(&mut self) {
        if self.released {
            return;
        }
        let mut state = self.account.state.borrow_mut();
        if !state.usage.held.sub_assign_known(&self.remaining) && state.report_failure.is_none() {
            state.report_failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "report.release",
            }));
        }
        self.released = true;
    }
}

impl Drop for ReportReservation<'_> {
    fn drop(&mut self) {
        self.release_inner();
    }
}

impl<'a> ReportPermit<'_, 'a> {
    /// Retain the first failed encoding cause separately from productive failure.
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a> {
        self.reservation.fail(cause)
    }

    pub(crate) fn claim_octets(&mut self, amount: usize) -> Result<(), Stop<'a>> {
        let amount = match u64::try_from(amount) {
            Ok(value) => Count::from_u64(value),
            Err(_) => {
                return Err(self.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
                    phase: "report.bytes",
                    requested: None,
                })));
            }
        };
        if self.bytes_remaining.cmp_exact(&amount) == Ordering::Less {
            return Err(self.fail(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "report.bytes",
            })));
        }
        match self.bytes_remaining.try_sub_known(&amount) {
            Ok(remaining) => {
                self.bytes_remaining = remaining;
                Ok(())
            }
            Err(cause) => Err(self.fail(host(cause))),
        }
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        if self.started {
            return;
        }
        let mut state = self.account.state.borrow_mut();
        #[cfg(feature = "test-support")]
        let refused = state.failure.is_some();
        if !state.usage.held.sub_assign_known(&self.base) && state.failure.is_none() {
            state.failure = Some(OperationFailure::AdapterContractViolation(AdapterFailure {
                adapter: "account",
                phase: "permit.drop",
            }));
        }
        #[cfg(feature = "test-support")]
        if let Some((observer, ticket)) = &self.observation {
            if refused {
                observer.account_refused(*ticket);
            }
            observer.account_released(*ticket);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Allowance, Ceilings, Count, Counters, Dimension, FailureClass, LaneAccount, OperationFailure, PrimitiveCost,
        ReleaseSignalFailure, ReservationKind, Selection, StorageFailure, assert_unstopped, assert_within_ceiling, begin,
        defaults_v0,
    };

    fn entry() -> PrimitiveCost {
        PrimitiveCost {
            work: Count::from_u64(4),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::from_u64(1),
        }
    }

    fn ceiling(work: u64) -> Ceilings {
        let mut result = defaults_v0();
        result.work = Count::from_u64(work);
        result
    }

    fn resident_cost() -> PrimitiveCost {
        PrimitiveCost {
            work: Count::from_u64(32),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::from_u64(3),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        }
    }

    fn release_cost() -> PrimitiveCost {
        PrimitiveCost {
            work: Count::from_u64(32),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        }
    }

    fn resident<'a>(lane: &super::Lane<'a>) -> Result<super::RetainedReservation<'a>, &'static str> {
        Ok(lane
            .reserve_resource(
                "resident",
                ReservationKind::Resident,
                Count::from_u64(3),
                resident_cost(),
                Counters {
                    work: Count::from_u64(32),
                    ..Counters::zero()
                },
            )
            .map_err(|_| "reserve")?
            .start()
            .map_err(|_| "start")?
            .acquired())
    }

    /// ´test:unit:serial-lane-identity-is-account-bound´
    #[test]
    fn serial_lane_identity_is_account_bound() -> Result<(), &'static str> {
        let mut first = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let mut second = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        {
            let lane = first.root().ok_or("first root")?;
            let foreign = second.root().ok_or("second root")?;
            let before = lane.snapshot().map_err(|_| "before")?;
            let foreign_before = foreign.snapshot().map_err(|_| "foreign before")?;
            let identity = lane.identity();
            assert!(identity.matches(&lane));
            let same_coordinate = super::Lane {
                context: lane.context,
                coordinate: super::LaneCoordinate::Root,
            };
            assert!(identity.matches(&same_coordinate));
            assert!(!identity.matches(&foreign));
            assert!(identity.stopped().is_none());
            let mut reservation = resident(&lane)?;
            assert!(reservation.belongs_to(&lane));
            assert!(!reservation.belongs_to(&foreign));
            reservation
                .release_permit(release_cost())
                .map_err(|_| "release")?
                .succeeded()
                .map_err(|_| "settle")?;
            assert_eq!(foreign.snapshot().map_err(|_| "foreign after")?, foreign_before);
            assert_eq!(
                lane.snapshot().map_err(|_| "after")?.spent_or_peak.work,
                Count::from_u64(1_088)
            );
            assert_eq!(before.spent_or_peak.work, Count::zero());
            assert!(identity.stopped().is_none());
        }
        {
            let identity = {
                let lane = first.root().ok_or("reissued root")?;
                let retained = lane.fail(OperationFailure::Storage(StorageFailure { phase: "identity" }));
                assert_eq!(retained.class(), FailureClass::Storage);
                lane.identity()
            };
            assert_eq!(identity.stopped().ok_or("retained stop")?.class(), FailureClass::Storage);
        }
        assert!(first.try_finish().is_ok());
        assert!(second.try_finish().is_ok());
        Ok(())
    }

    /// ´test:unit:meter-width-three-literal-vector´
    #[test]
    fn meter_width_three_literal_vector() -> Result<(), &'static str> {
        let context = begin(Some(Allowance::Unbounded));
        {
            let mut state = context.state.borrow_mut();
            state.usage.spent_or_peak.work = Count::from_be_bytes(&[255; 8]).map_err(|_| "initial")?;
            state.widest[0] = 2;
        }
        let mut owner = LaneAccount::new(context);
        let lane = owner.root().ok_or("root")?;
        lane.admit("meter.width.three", entry())
            .map_err(|_| "admit")?
            .start()
            .map_err(|_| "start")?;
        let usage = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(
            usage.spent_or_peak.work,
            Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 2, 67]).map_err(|_| "expected")?
        );
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(12));
        assert_eq!(usage.allocation_requests, Count::from_u64(1));
        Ok(())
    }

    /// ´test:unit:meter-next-literal-vector´
    #[test]
    fn meter_next_literal_vector() -> Result<(), &'static str> {
        let context = begin(Some(Allowance::Unbounded));
        {
            let mut state = context.state.borrow_mut();
            state.usage.spent_or_peak.work = Count::from_be_bytes(&[255; 8]).map_err(|_| "initial")?;
            state.widest[0] = 2;
        }
        let mut owner = LaneAccount::new(context);
        let lane = owner.root().ok_or("root")?;
        lane.admit("meter.first", entry())
            .map_err(|_| "first")?
            .start()
            .map_err(|_| "first start")?;
        lane.admit("meter.next", entry())
            .map_err(|_| "next")?
            .start()
            .map_err(|_| "next start")?;
        let usage = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(
            usage.spent_or_peak.work,
            Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 4, 135]).map_err(|_| "expected")?
        );
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(12));
        assert_eq!(usage.allocation_requests, Count::from_u64(1));
        Ok(())
    }

    /// ´test:unit:growth-byte-ceiling-refuses-before-admission´
    #[test]
    fn growth_byte_ceiling_refuses_before_admission() -> Result<(), &'static str> {
        let mut limits = defaults_v0();
        limits.work = Count::from_be_bytes(&[2, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|_| "ceiling")?;
        limits.allocation_request_bytes = Count::from_u64(11);
        let context = begin(Some(Allowance::Bounded(limits)));
        {
            let mut state = context.state.borrow_mut();
            state.usage.spent_or_peak.work = Count::from_be_bytes(&[255; 8]).map_err(|_| "initial")?;
            state.widest[0] = 2;
        }
        let mut owner = LaneAccount::new(context);
        let lane = owner.root().ok_or("root")?;
        let stop = lane.admit("meter.byte.cut", entry()).err().ok_or("expected refusal")?;
        assert_eq!(stop.class(), FailureClass::Exhausted);
        let usage = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(
            usage.spent_or_peak.work,
            Count::from_be_bytes(&[255; 8]).map_err(|_| "expected")?
        );
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::zero());
        assert_eq!(usage.allocation_requests, Count::zero());
        Ok(())
    }

    /// ´test:unit:growth-backing-fault-retains-started-request´
    #[cfg(feature = "test-support")]
    #[test]
    fn growth_backing_fault_retains_started_request() -> Result<(), &'static str> {
        use crate::test_support::{AccountProbe, AllocationPlan, Site};

        let mut context = begin(Some(Allowance::Unbounded));
        {
            let mut state = context.state.borrow_mut();
            state.usage.spent_or_peak.work = Count::from_be_bytes(&[255; 16]).map_err(|_| "initial")?;
            state.widest[0] = 4;
        }
        let mut probe = AccountProbe::attach(&mut context, 16).map_err(|_| "attach")?;
        let mut owner = LaneAccount::new(context);
        let lane = owner.root().ok_or("root")?;
        let mut plan = AllocationPlan::new();
        plan.fail_at(
            Site {
                owner: "pn-cbor-serde",
                operation: "meter.fault",
                point: "meter-growth",
            },
            1,
        )
        .map_err(|_| "plan")?;
        let scope = plan.install(&mut probe).map_err(|_| "install")?;
        let stop = lane.admit("meter.fault", entry()).err().ok_or("expected failure")?;
        assert_eq!(stop.class(), FailureClass::HostResourceFailure);
        let usage = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(
            usage.spent_or_peak.work,
            Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 127]).map_err(|_| "expected")?
        );
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(20));
        assert_eq!(usage.allocation_requests, Count::from_u64(1));
        assert_eq!(usage.held, Counters::zero());
        drop(scope);
        Ok(())
    }

    /// ´test:unit:later-physical-fault-retains-virtual-predecessor´
    #[cfg(feature = "test-support")]
    #[test]
    fn later_physical_fault_retains_virtual_predecessor() -> Result<(), &'static str> {
        use crate::test_support::{AccountProbe, AllocationPlan, Site};

        let mut context = begin(Some(Allowance::Unbounded));
        {
            let mut state = context.state.borrow_mut();
            state.usage.spent_or_peak.work = Count::from_be_bytes(&[255; 8]).map_err(|_| "initial")?;
            state.widest[0] = 2;
        }
        let mut probe = AccountProbe::attach(&mut context, 24).map_err(|_| "attach")?;
        let mut owner = LaneAccount::new(context);
        let lane = owner.root().ok_or("root")?;
        let mut plan = AllocationPlan::new();
        plan.fail_at(
            Site {
                owner: "pn-cbor-serde",
                operation: "meter.later",
                point: "meter-growth",
            },
            2,
        )
        .map_err(|_| "plan")?;
        let scope = plan.install(&mut probe).map_err(|_| "install")?;
        let depth = Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|_| "depth")?;
        let stop = lane
            .admit(
                "meter.later",
                PrimitiveCost {
                    work: Count::from_u64(4),
                    resolver_calls: Count::zero(),
                    allocation_request_bytes: Count::zero(),
                    storage_reservation_bytes: Count::zero(),
                    proposed_depth: depth,
                },
            )
            .err()
            .ok_or("expected failure")?;
        assert_eq!(stop.class(), FailureClass::HostResourceFailure);
        let usage = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(
            usage.spent_or_peak.work,
            Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 2, 95]).map_err(|_| "expected")?
        );
        assert_eq!(usage.spent_or_peak.depth, Count::zero());
        assert_eq!(usage.spent_or_peak.allocation_request_bytes, Count::from_u64(32));
        assert_eq!(usage.allocation_requests, Count::from_u64(2));
        assert_eq!(usage.live_buffer_bytes, Count::from_u64(32));
        assert_eq!(usage.held, Counters::zero());
        drop(scope);
        Ok(())
    }

    /// ´test:unit:release-signal-direct-and-recorded-success´
    #[test]
    fn release_signal_direct_and_recorded_success() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let mut first = resident(&lane)?;
        assert_eq!(
            lane.snapshot().map_err(|_| "snapshot")?.allocation_requests,
            Count::from_u64(1)
        );
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        {
            let mut release = first.release_permit(release_cost()).map_err(|_| "release")?;
            assert!(matches!(release.complete_recorded(), Err(ReleaseSignalFailure::InvalidState)));
            release.succeeded().map_err(|_| "success")?;
            assert_eq!(release.succeeded(), Err(ReleaseSignalFailure::Duplicate));
            assert!(matches!(release.complete_recorded(), Err(ReleaseSignalFailure::Duplicate)));
            assert_eq!(
                release
                    .failed(OperationFailure::Storage(StorageFailure { phase: "late" }))
                    .err(),
                Some(ReleaseSignalFailure::Duplicate)
            );
        }
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::zero());
        assert_eq!(first.record_release(None), Err(ReleaseSignalFailure::Duplicate));

        let mut second = resident(&lane)?;
        second.record_release(None).map_err(|_| "record")?;
        assert_eq!(second.record_release(None), Err(ReleaseSignalFailure::InvalidState));
        {
            let mut release = second.release_permit(release_cost()).map_err(|_| "release")?;
            assert_eq!(release.succeeded(), Err(ReleaseSignalFailure::InvalidState));
            assert_eq!(
                release
                    .failed(OperationFailure::Storage(StorageFailure { phase: "contradiction" }))
                    .err(),
                Some(ReleaseSignalFailure::InvalidState)
            );
            assert!(release.complete_recorded().map_err(|_| "complete record")?.is_none());
            assert!(matches!(release.complete_recorded(), Err(ReleaseSignalFailure::Duplicate)));
        }
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::zero());
        drop(first);
        drop(second);
        assert!(owner.try_finish().is_ok());
        Ok(())
    }

    /// ´test:unit:release-signal-recorded-failure-and-abandonment´
    #[test]
    fn release_signal_recorded_failure_and_abandonment() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let mut failed = resident(&lane)?;
        failed
            .record_release(Some(OperationFailure::Storage(StorageFailure { phase: "physical" })))
            .map_err(|_| "record failure")?;
        {
            let mut release = failed.release_permit(release_cost()).map_err(|_| "release")?;
            assert_eq!(release.succeeded(), Err(ReleaseSignalFailure::InvalidState));
            assert_eq!(
                release
                    .failed(OperationFailure::Storage(StorageFailure { phase: "late" }))
                    .err(),
                Some(ReleaseSignalFailure::InvalidState)
            );
            let stop = release
                .complete_recorded()
                .map_err(|_| "complete failure")?
                .ok_or("missing stop")?;
            assert_eq!(stop.class(), FailureClass::Storage);
            assert_eq!(release.complete_recorded().err(), Some(ReleaseSignalFailure::Duplicate));
        }
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        let mut abandoned = resident(&lane)?;
        {
            let _release = abandoned.release_permit(release_cost()).map_err(|_| "release")?;
        }
        drop(abandoned);
        drop(failed);
        assert!(owner.try_finish().is_err());
        Ok(())
    }

    /// ´test:unit:release-signal-direct-failure-retains-capacity´
    #[test]
    fn release_signal_direct_failure_retains_capacity() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let mut resource = resident(&lane)?;
        let mut release = resource.release_permit(release_cost()).map_err(|_| "release")?;
        let stop = release
            .failed(OperationFailure::Storage(StorageFailure { phase: "physical" }))
            .map_err(|_| "failure signal")?;
        assert_eq!(stop.class(), FailureClass::Storage);
        assert_eq!(
            release
                .failed(OperationFailure::Storage(StorageFailure { phase: "late" }))
                .err(),
            Some(ReleaseSignalFailure::Duplicate)
        );
        assert!(matches!(release.complete_recorded(), Err(ReleaseSignalFailure::Duplicate)));
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        drop(resource);
        assert!(owner.try_finish().is_err());
        Ok(())
    }

    /// ´test:unit:borrowed-retained-close-keeps-original-authority´
    #[test]
    fn borrowed_retained_close_keeps_original_authority() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let resource = resident(&lane)?;
        let pending = resource.into_close().try_close().err().ok_or("pending lease lost")?;
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        let mut pending = pending;
        pending.record_release(None).map_err(|_| "release")?;
        pending.try_close().map_err(|_| "close")?;
        let observed = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(observed.live_buffer_bytes, Count::zero());
        assert_eq!(observed.peak_buffer_bytes, Count::from_u64(3));
        assert!(owner.try_finish().is_ok());
        Ok(())
    }

    /// ´test:unit:atomic-workspace-orders-requests-and-call´
    #[test]
    fn atomic_workspace_orders_requests_and_call() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let close = || Counters {
            work: Count::from_u64(32),
            ..Counters::zero()
        };
        let call = PrimitiveCost {
            work: Count::from_u64(7),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        };
        let mut workspace = lane
            .admit_atomic(
                "atomic",
                call,
                vec![
                    super::AtomicResource {
                        kind: ReservationKind::Resident,
                        capacity: Count::from_u64(3),
                        close: close(),
                        retained_result: false,
                    },
                    super::AtomicResource {
                        kind: ReservationKind::Nonresident,
                        capacity: Count::from_u64(5),
                        close: close(),
                        retained_result: false,
                    },
                ],
            )
            .map_err(|_| "admit")?
            .prepare()
            .map_err(|_| "prepare")?;
        assert_eq!(workspace.acquired(2), Err(super::AtomicSignalFailure::OutOfRoster));
        assert_eq!(workspace.acquired(1), Err(super::AtomicSignalFailure::InvalidState));
        workspace.acquired(0).map_err(|_| "first backing")?;
        assert_eq!(workspace.acquired(0), Err(super::AtomicSignalFailure::Duplicate));
        workspace.acquired(1).map_err(|_| "second backing")?;
        assert_eq!(
            lane.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
            Count::from_u64(576)
        );
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        workspace.enter().map_err(|_| "enter")?.returned(None).map_err(|_| "return")?;
        for index in 0..2 {
            workspace
                .reservation(index)
                .ok_or("reservation")?
                .release_permit(release_cost())
                .map_err(|_| "release")?
                .succeeded()
                .map_err(|_| "settle")?;
        }
        workspace.finish().map_err(|_| "finish")?;
        let observed = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(observed.spent_or_peak.work, Count::from_u64(647));
        assert_eq!(observed.spent_or_peak.allocation_request_bytes, Count::from_u64(3));
        assert_eq!(observed.spent_or_peak.storage_reservation_bytes, Count::from_u64(5));
        assert_eq!(observed.allocation_requests, Count::from_u64(1));
        assert_eq!(observed.storage_requests, Count::from_u64(1));
        assert_eq!(observed.live_buffer_bytes, Count::zero());
        assert!(owner.try_finish().is_ok());
        Ok(())
    }

    /// ´test:unit:atomic-backing-failure-keeps-prior-custody´
    #[test]
    fn atomic_backing_failure_keeps_prior_custody() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let resource = |capacity| super::AtomicResource {
            kind: ReservationKind::Resident,
            capacity: Count::from_u64(capacity),
            close: Counters {
                work: Count::from_u64(32),
                ..Counters::zero()
            },
            retained_result: false,
        };
        let mut workspace = lane
            .admit_atomic(
                "atomic.failure",
                PrimitiveCost {
                    work: Count::from_u64(7),
                    resolver_calls: Count::zero(),
                    allocation_request_bytes: Count::zero(),
                    storage_reservation_bytes: Count::zero(),
                    proposed_depth: Count::zero(),
                },
                vec![resource(3), resource(5)],
            )
            .map_err(|_| "admit")?
            .prepare()
            .map_err(|_| "prepare")?;
        workspace.acquired(0).map_err(|_| "first backing")?;
        let stopped = workspace.failed(OperationFailure::Storage(StorageFailure { phase: "backing" }));
        assert_eq!(stopped.class(), FailureClass::Storage);
        assert_eq!(workspace.acquired(1), Err(super::AtomicSignalFailure::InvalidState));
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        workspace
            .reservation(0)
            .ok_or("prior custody")?
            .release_permit(release_cost())
            .map_err(|_| "release")?
            .succeeded()
            .map_err(|_| "settle")?;
        workspace.finish().map_err(|_| "finish")?;
        let observed = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(observed.spent_or_peak.work, Count::from_u64(608));
        assert_eq!(observed.live_buffer_bytes, Count::zero());
        assert_eq!(observed.held.work, Count::zero());
        assert_eq!(observed.allocation_requests, Count::from_u64(2));
        Ok(())
    }

    /// ´test:unit:atomic-failed-release-keeps-workspace-unfinished´
    #[test]
    fn atomic_failed_release_keeps_workspace_unfinished() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let resource = |capacity| super::AtomicResource {
            kind: ReservationKind::Resident,
            capacity: Count::from_u64(capacity),
            close: Counters {
                work: Count::from_u64(32),
                ..Counters::zero()
            },
            retained_result: false,
        };
        let mut workspace = lane
            .admit_atomic(
                "atomic.release-failure",
                PrimitiveCost {
                    work: Count::from_u64(7),
                    resolver_calls: Count::zero(),
                    allocation_request_bytes: Count::zero(),
                    storage_reservation_bytes: Count::zero(),
                    proposed_depth: Count::zero(),
                },
                vec![resource(3), resource(5)],
            )
            .map_err(|_| "admit")?
            .prepare()
            .map_err(|_| "prepare")?;
        workspace.acquired(0).map_err(|_| "first backing")?;
        let _stopped = workspace.failed(OperationFailure::Storage(StorageFailure { phase: "backing" }));
        let closing = workspace
            .reservation(0)
            .ok_or("prior custody")?
            .release_permit(release_cost())
            .map_err(|_| "release")?
            .failed(OperationFailure::Storage(StorageFailure { phase: "release" }))
            .map_err(|_| "release signal")?;
        assert_eq!(closing.class(), FailureClass::Storage);
        // A failed release retains its reservation, so the workspace still owns an obligation.
        let workspace = workspace.finish().err().ok_or("finish accepted a failed release")?;
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        drop(workspace);
        assert!(owner.try_finish().is_err());
        Ok(())
    }

    /// ´test:unit:atomic-retained-result-keeps-close-obligation´
    #[test]
    fn atomic_retained_result_keeps_close_obligation() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let mut workspace = lane
            .admit_atomic(
                "atomic.retained",
                PrimitiveCost {
                    work: Count::from_u64(7),
                    resolver_calls: Count::zero(),
                    allocation_request_bytes: Count::zero(),
                    storage_reservation_bytes: Count::zero(),
                    proposed_depth: Count::zero(),
                },
                vec![super::AtomicResource {
                    kind: ReservationKind::Resident,
                    capacity: Count::from_u64(3),
                    close: Counters {
                        work: Count::from_u64(32),
                        ..Counters::zero()
                    },
                    retained_result: true,
                }],
            )
            .map_err(|_| "admit")?
            .prepare()
            .map_err(|_| "prepare")?;
        workspace.acquired(0).map_err(|_| "backing")?;
        workspace.enter().map_err(|_| "enter")?.returned(None).map_err(|_| "return")?;
        let mut retained = workspace.take_retained(0).ok_or("retained")?;
        assert!(retained.belongs_to(&lane));
        workspace.finish().map_err(|_| "workspace finish")?;
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        retained
            .release_permit(release_cost())
            .map_err(|_| "release")?
            .succeeded()
            .map_err(|_| "settle")?;
        assert_eq!(
            lane.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
            Count::from_u64(583)
        );
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::zero());
        drop(retained);
        assert!(owner.try_finish().is_ok());
        Ok(())
    }

    /// ´test:unit:external-allocation-starts-before-host-call´
    #[test]
    fn external_allocation_starts_before_host_call() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let mut calls = 0_u8;
        let value = super::request_allocation(&lane, "host", "buffer", Count::from_u64(3), || {
            calls = calls.saturating_add(1);
            Ok(7)
        })
        .map_err(|_| "request")?;
        assert_eq!(value, 7);
        assert_eq!(calls, 1);
        let observed = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(observed.spent_or_peak.work, Count::from_u64(544));
        assert_eq!(observed.spent_or_peak.allocation_request_bytes, Count::from_u64(3));
        assert_eq!(observed.allocation_requests, Count::from_u64(1));

        let mut failed_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let failed_lane = failed_owner.root().ok_or("failed root")?;
        let mut failure_calls = 0_u8;
        let stop = super::request_allocation(&failed_lane, "failed host", "buffer", Count::from_u64(5), || {
            failure_calls = failure_calls.saturating_add(1);
            Err::<(), _>(super::HostResourceFailure {
                phase: "host",
                requested: None,
            })
        })
        .err()
        .ok_or("missing failure")?;
        assert_eq!(stop.class(), FailureClass::HostResourceFailure);
        assert_eq!(failure_calls, 1);
        assert_eq!(
            failed_lane.snapshot().map_err(|_| "snapshot")?.allocation_requests,
            Count::from_u64(1)
        );
        Ok(())
    }

    /// ´test:unit:interleaved-reservations-preserve-logical-peak´
    #[test]
    fn interleaved_reservations_preserve_logical_peak() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let close = || Counters {
            work: Count::from_u64(32),
            ..Counters::zero()
        };
        let first = lane
            .reserve_resource(
                "first",
                ReservationKind::Resident,
                Count::from_u64(3),
                resident_cost(),
                close(),
            )
            .map_err(|_| "first reserve")?
            .start()
            .map_err(|_| "first start")?;
        let second = lane
            .reserve_resource(
                "second",
                ReservationKind::Resident,
                Count::from_u64(3),
                resident_cost(),
                close(),
            )
            .map_err(|_| "second reserve")?
            .start()
            .map_err(|_| "second start")?;
        let mut first = first.acquired();
        let mut second = second.acquired();
        let observed = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(observed.live_buffer_bytes, Count::from_u64(6));
        assert_eq!(observed.peak_buffer_bytes, Count::from_u64(6));
        assert_eq!(observed.allocation_requests, Count::from_u64(2));
        first
            .release_permit(release_cost())
            .map_err(|_| "first release")?
            .succeeded()
            .map_err(|_| "first close")?;
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::from_u64(3));
        second
            .release_permit(release_cost())
            .map_err(|_| "second release")?
            .succeeded()
            .map_err(|_| "second close")?;
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.peak_buffer_bytes, Count::from_u64(6));
        Ok(())
    }

    /// ´test:unit:custody-and-nonresident-request-are-distinct´
    #[test]
    fn custody_and_nonresident_request_are_distinct() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let close = || Counters {
            work: Count::from_u64(32),
            ..Counters::zero()
        };
        let custody_cost = PrimitiveCost {
            work: Count::from_u64(4),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        };
        let mut resident = lane
            .admit_custody(
                "custody",
                ReservationKind::Resident,
                Count::from_u64(3),
                custody_cost,
                close(),
            )
            .map_err(|_| "custody admit")?
            .accept()
            .map_err(|_| "custody accept")?;
        assert!(resident.belongs_to(&lane));
        let storage_cost = PrimitiveCost {
            work: Count::from_u64(32),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::from_u64(5),
            proposed_depth: Count::zero(),
        };
        let mut storage = lane
            .reserve_resource(
                "storage",
                ReservationKind::Nonresident,
                Count::from_u64(5),
                storage_cost,
                close(),
            )
            .map_err(|_| "storage admit")?
            .start()
            .map_err(|_| "storage start")?
            .acquired();
        let observed = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(observed.allocation_requests, Count::zero());
        assert_eq!(observed.storage_requests, Count::from_u64(1));
        assert_eq!(observed.live_buffer_bytes, Count::from_u64(3));
        resident
            .release_permit(release_cost())
            .map_err(|_| "resident release")?
            .succeeded()
            .map_err(|_| "resident close")?;
        storage
            .release_permit(release_cost())
            .map_err(|_| "storage release")?
            .succeeded()
            .map_err(|_| "storage close")?;
        assert_eq!(lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes, Count::zero());
        Ok(())
    }

    /// ´test:unit:structural-event-516-and-selection´
    #[test]
    fn structural_event_516_and_selection() -> Result<(), &'static str> {
        let default = begin(None);
        assert_eq!(default.selection(), Selection::DefaultsV0);
        default
            .admit("entry", entry())
            .map_err(|_| "default admission")?
            .start()
            .map_err(|_| "default start")?;
        assert_eq!(
            default.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
            Count::from_u64(516)
        );

        let bounded = begin(Some(Allowance::Bounded(ceiling(516))));
        bounded
            .admit("entry", entry())
            .map_err(|_| "bounded admission")?
            .start()
            .map_err(|_| "bounded start")?;
        assert_eq!(
            bounded.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
            Count::from_u64(516)
        );

        let refused = begin(Some(Allowance::Bounded(ceiling(515))));
        let stop = refused.admit("entry", entry()).err().ok_or("missing refusal")?;
        assert_eq!(stop.class(), FailureClass::Exhausted);
        assert_eq!(refused.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work, Count::zero());

        let unlimited = begin(Some(Allowance::Unbounded));
        unlimited
            .admit("entry", entry())
            .map_err(|_| "unbounded admission")?
            .start()
            .map_err(|_| "unbounded start")?;
        assert_eq!(
            unlimited.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
            Count::from_u64(516)
        );
        Ok(())
    }

    /// ´test:unit:unstarted-entry-retains-512-administration´
    #[test]
    fn unstarted_entry_retains_512_administration() -> Result<(), &'static str> {
        let account = begin(Some(Allowance::Unbounded));
        let permit = account.admit("entry", entry()).map_err(|_| "admission")?;
        drop(permit);
        let usage = account.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(usage.spent_or_peak.work, Count::from_u64(512));
        assert_eq!(usage.held.work, Count::zero());
        Ok(())
    }

    /// ´test:unit:unsettled-closing-remains-a-separate-failure´
    #[test]
    fn unsettled_closing_remains_a_separate_failure() -> Result<(), &'static str> {
        let account = begin(Some(Allowance::Unbounded));
        let lease = account
            .hold_close(
                "resource.close",
                Counters {
                    work: Count::from_u64(32),
                    ..Counters::zero()
                },
            )
            .map_err(|_| "close admission")?;
        drop(lease);
        let report = account.finish();
        assert!(report.failure.is_none());
        assert!(matches!(
            report.close_failure,
            Some(OperationFailure::AdapterContractViolation(_))
        ));
        assert_eq!(report.usage.held.work, Count::from_u64(32));
        Ok(())
    }

    /// ´test:unit:checked-finish-retains-unsettled-owner´
    #[test]
    fn checked_finish_retains_unsettled_owner() -> Result<(), &'static str> {
        let account = begin(Some(Allowance::Unbounded));
        let lease = account
            .hold_close(
                "resource.close",
                Counters {
                    work: Count::from_u64(32),
                    ..Counters::zero()
                },
            )
            .map_err(|_| "close admission")?;
        drop(lease);
        let account = account.try_finish().err().ok_or("unfinished context returned report")?;
        assert_eq!(
            account.closing_failure().ok_or("missing close cause")?.class(),
            FailureClass::AdapterContractViolation
        );
        assert_eq!(account.finish().usage.held.work, Count::from_u64(32));
        Ok(())
    }

    /// ´test:unit:one-short-latch-refuses-zero-delta´
    #[test]
    fn one_short_latch_refuses_zero_delta() -> Result<(), &'static str> {
        let account = begin(Some(Allowance::Bounded(ceiling(515))));
        let first = account.admit("entry", entry()).err().ok_or("missing first refusal")?;
        assert_eq!(first.class(), FailureClass::Exhausted);
        let zero = PrimitiveCost {
            work: Count::zero(),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        };
        let later = account.admit("later", zero).err().ok_or("missing latched refusal")?;
        assert_eq!(later.class(), FailureClass::Exhausted);
        assert_eq!(account.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work, Count::zero());
        Ok(())
    }

    fn every_dimension_cost() -> PrimitiveCost {
        PrimitiveCost {
            work: Count::from_u64(64),
            resolver_calls: Count::from_u64(1),
            allocation_request_bytes: Count::from_u64(3),
            storage_reservation_bytes: Count::from_u64(5),
            proposed_depth: Count::from_u64(2),
        }
    }

    fn every_dimension_exact() -> Ceilings {
        // Work is the 64 W base plus 512 W administration: sixteen one-limb widths at 32 W each.
        Ceilings {
            work: Count::from_u64(576),
            resolver_calls: Count::from_u64(1),
            allocation_request_bytes: Count::from_u64(3),
            storage_reservation_bytes: Count::from_u64(5),
            depth: Count::from_u64(2),
        }
    }

    /// ´test:unit:each-dimension-exact-fit-and-one-short´
    #[test]
    fn each_dimension_exact_fit_and_one_short() -> Result<(), &'static str> {
        let exact = begin(Some(Allowance::Bounded(every_dimension_exact())));
        exact
            .admit("every", every_dimension_cost())
            .map_err(|_| "exact admission")?
            .start()
            .map_err(|_| "exact start")?;
        let spent = exact.snapshot().map_err(|_| "exact snapshot")?.spent_or_peak;
        assert_eq!(spent.work, Count::from_u64(576));
        assert_eq!(spent.resolver_calls, Count::from_u64(1));
        assert_eq!(spent.allocation_request_bytes, Count::from_u64(3));
        assert_eq!(spent.storage_reservation_bytes, Count::from_u64(5));
        assert_eq!(spent.depth, Count::from_u64(2));

        // Each row lowers one ceiling to one short of its exact fit and keeps the others exact.
        let cases = [
            (Dimension::Work, 575, 576),
            (Dimension::ResolverCalls, 0, 1),
            (Dimension::AllocationRequestBytes, 2, 3),
            (Dimension::StorageReservationBytes, 4, 5),
            (Dimension::Depth, 1, 2),
        ];
        for (dimension, short, attempted) in cases {
            let mut limits = every_dimension_exact();
            let limit = match dimension {
                Dimension::Work => &mut limits.work,
                Dimension::ResolverCalls => &mut limits.resolver_calls,
                Dimension::AllocationRequestBytes => &mut limits.allocation_request_bytes,
                Dimension::StorageReservationBytes => &mut limits.storage_reservation_bytes,
                Dimension::Depth => &mut limits.depth,
            };
            *limit = Count::from_u64(short);
            let account = begin(Some(Allowance::Bounded(limits)));
            let stop = account
                .admit("every", every_dimension_cost())
                .err()
                .ok_or("missing refusal")?;
            assert_eq!(stop.class(), FailureClass::Exhausted);
            let Some(OperationFailure::Exhausted(exhaustion)) = account.failure().map_err(|_| "failure copy")? else {
                return Err("missing exhaustion");
            };
            assert_eq!(exhaustion.dimension, dimension);
            assert_eq!(exhaustion.limit, Count::from_u64(short));
            assert_eq!(exhaustion.attempted, Count::from_u64(attempted));
            let usage = account.snapshot().map_err(|_| "refused snapshot")?;
            assert_eq!(usage.spent_or_peak.work, Count::zero());
            assert_eq!(usage.spent_or_peak.resolver_calls, Count::zero());
        }
        Ok(())
    }

    /// ´test:unit:broken-admission-ceiling-assertion´
    #[test]
    #[should_panic(expected = "admitted charge exceeds a finite ceiling")]
    fn broken_admission_ceiling_assertion() {
        let mut limits = ceiling(515);
        limits.depth = Count::from_u64(1);
        let proposed = Counters {
            work: Count::from_u64(516),
            ..Counters::zero()
        };
        assert_within_ceiling(&proposed, &Count::from_u64(1), &limits);
    }

    /// ´test:unit:broken-stopped-admission-assertion´
    #[test]
    #[should_panic(expected = "productive admission after account stop")]
    fn broken_stopped_admission_assertion() {
        let context = begin(Some(Allowance::Unbounded));
        let _ = context.fail(OperationFailure::Cancelled(super::Cancellation { phase: "control" }));
        let state = context.state.borrow();
        assert_unstopped(&state);
    }
}
