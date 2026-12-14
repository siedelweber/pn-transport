//! Input-local descriptor primitives before the selected-root public join.

use pn_cbor_serde::account::{
    Count, Counters, HostResourceFailure, Lane, OperationFailure, PrimitiveCost, ReleaseSignalFailure, ReservationKind,
    RetainedReservation, Stop,
};

fn work<'account>(lane: &Lane<'account>, phase: &'static str, base: u64) -> Result<(), Stop<'account>> {
    lane.admit(
        phase,
        PrimitiveCost {
            work: Count::from_u64(base),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
    )?
    .start()
}

/// A lookup uses the logical sequence even if the caller also holds an index.
// Justified: Descriptor preparation will use this lookup under alg:constraints:guide-lookup-expansion.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:constraints:guide-package-requests joins local ID tables to preparation"
    )
)]
pub(super) fn lookup_id<'account>(
    entries: &[&str],
    wanted: &str,
    lane: &Lane<'account>,
) -> Result<Option<usize>, Stop<'account>> {
    let mut index = 0;
    loop {
        work(lane, "descriptor.lookup.length", 2)?;
        if index == entries.len() {
            return Ok(None);
        }
        work(lane, "descriptor.lookup.slot", 1)?;
        let candidate = entries[index];
        work(lane, "descriptor.lookup.id-length", 2)?;
        if candidate.len() == wanted.len() {
            let mut equal = true;
            for (left, right) in candidate.as_bytes().chunks(1_024).zip(wanted.as_bytes().chunks(1_024)) {
                let block = u64::try_from(left.len()).unwrap_or(u64::MAX);
                work(lane, "descriptor.lookup.id-octets", block.saturating_mul(3))?;
                if left != right {
                    equal = false;
                    break;
                }
            }
            if equal {
                return Ok(Some(index));
            }
        }
        work(lane, "descriptor.lookup.increment", 2)?;
        index += 1;
    }
}

/// Completed Boolean truth; operational and operand failures stay terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LocalTruth {
    True,
    False,
    // Justified: The selected-root operand join supplies this terminal value under tab:constraints:descriptor-outcomes.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "tab:constraints:descriptor-outcomes retains operand failure")
    )]
    OperandFailure,
}

/// Evaluate the reached prefix of an `all` or `or` node in source order.
// Justified: Checked operand evaluation will consume this truth under tab:constraints:descriptor-logical-operators.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "tab:constraints:descriptor-logical-operators joins this truth to checked operands"
    )
)]
pub(super) fn fold_logic(values: impl IntoIterator<Item = LocalTruth>, any: bool) -> LocalTruth {
    for value in values {
        match value {
            LocalTruth::OperandFailure => return LocalTruth::OperandFailure,
            LocalTruth::True if any => return LocalTruth::True,
            LocalTruth::False if !any => return LocalTruth::False,
            _ => {}
        }
    }
    if any { LocalTruth::False } else { LocalTruth::True }
}

/// Divide prepared little-significant-first limbs by eight into the fixed
/// four-octet-per-limb workspace. The caller retains its reservation through
/// the enclosing operator and settles it at that operator's checkpoint.
// Justified: The bytes-bit operator will use the fixed workspace under alg:constraints:guide-bit-division.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "alg:constraints:guide-bit-division consumes the fixed quotient workspace"
    )
)]
pub(super) fn divide_bit_index<'account>(
    index: &[u32],
    quotient: &mut [u32],
    lane: &Lane<'account>,
) -> Result<u32, Stop<'account>> {
    if index.is_empty() || index.len() != quotient.len() {
        return Err(lane.fail(pn_cbor_serde::account::OperationFailure::AdapterContractViolation(
            pn_cbor_serde::account::AdapterFailure {
                adapter: "descriptor",
                phase: "bit-index.workspace",
            },
        )));
    }
    let mut cursor = index.len();
    let mut remainder = 0;
    loop {
        work(lane, "descriptor.bit.cursor-compare", 2)?;
        if cursor == 0 {
            break;
        }
        work(lane, "descriptor.bit.continuation", 4)?;
        work(lane, "descriptor.bit.cursor-sub", 2)?;
        cursor -= 1;
        work(lane, "descriptor.bit.input-slot", 1)?;
        let digit = index[cursor];
        work(lane, "descriptor.bit.shift-right", 1)?;
        let high = digit >> 3;
        work(lane, "descriptor.bit.shift-left", 1)?;
        let carry = remainder << 29;
        work(lane, "descriptor.bit.or", 1)?;
        let result = high | carry;
        work(lane, "descriptor.bit.mask", 1)?;
        remainder = digit & 7;
        work(lane, "descriptor.bit.workspace-slot", 1)?;
        work(lane, "descriptor.bit.workspace-write", 4)?;
        quotient[cursor] = result;
        work(lane, "descriptor.bit.continuation-exit", 1)?;
    }
    Ok(remainder)
}

/// A fixed-extent quotient workspace and its original logical reservation.
#[derive(Debug)]
// Justified: The selected-root bytes-bit join will own the workspace fields under alg:constraints:guide-bit-division.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "alg:constraints:guide-bit-division owns the fixed workspace")
)]
pub(super) struct DivisionWorkspace<'account> {
    digits: Vec<u32>,
    reservation: RetainedReservation<'account>,
    physical_recorded: bool,
}

impl<'account> DivisionWorkspace<'account> {
    /// Admit the prepaid release before the request, then back its exact extent.
    // Justified: The bytes-bit operator will acquire this workspace under alg:constraints:guide-bit-division.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "alg:constraints:guide-bit-division calls this at each reached bytes-bit operator"
        )
    )]
    pub(super) fn acquire(limbs: usize, lane: &Lane<'account>) -> Result<Self, Stop<'account>> {
        let Some(bytes) = limbs.checked_mul(4) else {
            return Err(lane.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
                phase: "descriptor.bit.workspace-size",
                requested: None,
            })));
        };
        let Ok(bytes) = u64::try_from(bytes) else {
            return Err(lane.fail(OperationFailure::HostResourceFailure(HostResourceFailure {
                phase: "descriptor.bit.workspace-size",
                requested: None,
            })));
        };
        let capacity = Count::from_u64(bytes);
        let permit = lane.reserve_resource(
            "descriptor.bit.workspace",
            ReservationKind::Resident,
            Count::from_u64(bytes),
            PrimitiveCost {
                work: Count::from_u64(32),
                resolver_calls: Count::zero(),
                allocation_request_bytes: capacity,
                storage_reservation_bytes: Count::zero(),
                proposed_depth: Count::zero(),
            },
            Counters {
                work: Count::from_u64(32),
                resolver_calls: Count::zero(),
                allocation_request_bytes: Count::zero(),
                storage_reservation_bytes: Count::zero(),
                depth: Count::zero(),
            },
        )?;
        let pending = permit.start()?;
        let mut digits = Vec::new();
        if digits.try_reserve_exact(limbs).is_err() {
            return Err(pending.failed(OperationFailure::HostResourceFailure(HostResourceFailure {
                phase: "descriptor.bit.workspace-backing",
                requested: None,
            })));
        }
        digits.resize(limbs, 0);
        Ok(Self {
            digits,
            reservation: pending.acquired(),
            physical_recorded: false,
        })
    }

    /// Give the quotient writer its one slot per input limb.
    // Justified: The bytes-bit division writes every slot under alg:constraints:guide-bit-division.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "alg:constraints:guide-bit-division writes fixed quotient slots")
    )]
    pub(super) fn digits(&mut self) -> &mut [u32] {
        &mut self.digits
    }

    /// Record a physical release before the operator's logical checkpoint.
    // Justified: An early physical release preserves the checkpoint under alg:constraints:guide-recorded-release.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "alg:constraints:guide-recorded-release retains early physical outcomes"
        )
    )]
    pub(super) fn record_release(&mut self, failure: Option<OperationFailure>) -> Result<(), ReleaseSignalFailure> {
        if self.physical_recorded {
            return Err(ReleaseSignalFailure::InvalidState);
        }
        drop(core::mem::take(&mut self.digits));
        self.reservation.record_release(failure)?;
        self.physical_recorded = true;
        Ok(())
    }

    /// Settle the one prepaid release after the enclosing operator.
    // Justified: The bytes-bit operator closes this workspace under alg:constraints:guide-close-quote.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "alg:constraints:guide-close-quote settles the workspace")
    )]
    // Justified: A refused release must return the original reservation owner under sig:execution:account-retained-return-interface.
    #[expect(clippy::result_large_err, reason = "failed close retains the original workspace owner")]
    pub(super) fn close(mut self) -> Result<(), Self> {
        if !self.physical_recorded && self.record_release(None).is_err() {
            return Err(self);
        }
        let cost = PrimitiveCost {
            work: Count::from_u64(32),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        };
        let completed = {
            let Ok(mut permit) = self.reservation.release_permit(cost) else {
                return Err(self);
            };
            permit.complete_recorded()
        };
        match completed {
            Ok(None) => Ok(()),
            Ok(Some(_)) | Err(ReleaseSignalFailure::Duplicate | ReleaseSignalFailure::InvalidState) => Err(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use pn_cbor_serde::account::{Allowance, LaneAccount, OperationFailure, ReleaseSignalFailure, StorageFailure, begin};

    use super::{DivisionWorkspace, LocalTruth, divide_bit_index, fold_logic, lookup_id};

    /// ´test:unit:lookup-and-logic´
    #[test]
    fn lookup_and_logic() -> Result<(), &'static str> {
        // The empty, one-entry hit and unequal-length miss suffixes of
        // tab:constraints:guide-account-vectors, each from a fresh one-limb account.
        let lookups: &[(&[&str], &str, Option<usize>, u64)] = &[
            (&[], "a", None, 514),
            (&["a"], "a", Some(0), 2_056),
            (&["a"], "bb", None, 2_569),
        ];
        for &(entries, wanted, found, spent) in lookups {
            let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
            let lane = owner.root().ok_or("root")?;
            assert_eq!(lookup_id(entries, wanted, &lane).map_err(|_| "lookup")?, found);
            assert_eq!(
                lane.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
                pn_cbor_serde::account::Count::from_u64(spent)
            );
        }
        assert_eq!(fold_logic([], false), LocalTruth::True);
        assert_eq!(fold_logic([], true), LocalTruth::False);
        assert_eq!(
            fold_logic([LocalTruth::False, LocalTruth::OperandFailure], false),
            LocalTruth::False
        );
        assert_eq!(
            fold_logic([LocalTruth::False, LocalTruth::OperandFailure], true),
            LocalTruth::OperandFailure
        );
        Ok(())
    }

    /// ´test:unit:exact-bit-division-boundaries´
    #[test]
    fn exact_bit_division_boundaries() -> Result<(), &'static str> {
        let cases: &[(&[u32], &[u32], u32)] = &[
            (&[0], &[0], 0),
            (&[7], &[0], 7),
            (&[8], &[1], 0),
            (&[0, 1], &[0x2000_0000, 0], 0),
            (&[7, 8], &[0, 1], 7),
        ];
        for &(input, expected, remainder) in cases {
            // tab:constraints:guide-bit-boundaries requests four logical bytes per
            // input limb. After the 1,056 W acquisition, the limb walk of
            // alg:constraints:guide-bit-division spends 21 W in 12 admissions for
            // one limb and 40 W in 23 admissions for two, each admission with
            // 512 W administration.
            let (request, spent) = if input.len() == 1 { (4, 7_221) } else { (8, 12_872) };
            let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
            let lane = owner.root().ok_or("root")?;
            let mut workspace = DivisionWorkspace::acquire(input.len(), &lane).map_err(|_| "acquire")?;
            assert_eq!(
                lane.snapshot()
                    .map_err(|_| "snapshot")?
                    .spent_or_peak
                    .allocation_request_bytes,
                pn_cbor_serde::account::Count::from_u64(request)
            );
            assert_eq!(
                divide_bit_index(input, workspace.digits(), &lane).map_err(|_| "division")?,
                remainder
            );
            let quotient: &[u32] = workspace.digits();
            assert_eq!(quotient, expected);
            assert_eq!(
                lane.snapshot().map_err(|_| "snapshot")?.spent_or_peak.work,
                pn_cbor_serde::account::Count::from_u64(spent)
            );
            workspace.close().map_err(|_| "close")?;
        }
        Ok(())
    }

    /// ´test:unit:fixed-workspace-release-checkpoints´
    #[test]
    fn fixed_workspace_release_checkpoints() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let before = lane.snapshot().map_err(|_| "snapshot")?;
        let mut workspace = DivisionWorkspace::acquire(1, &lane).map_err(|_| "acquire")?;
        assert_eq!(workspace.digits().len(), 1);
        let acquired = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(acquired.held.work, pn_cbor_serde::account::Count::from_u64(32));
        assert_eq!(acquired.live_buffer_bytes, pn_cbor_serde::account::Count::from_u64(4));
        assert_eq!(acquired.spent_or_peak.work, pn_cbor_serde::account::Count::from_u64(1_056));
        assert_eq!(before.spent_or_peak.work, pn_cbor_serde::account::Count::zero());
        workspace.close().map_err(|_| "release")?;
        let released = lane.snapshot().map_err(|_| "snapshot")?;
        assert_eq!(released.spent_or_peak.work, pn_cbor_serde::account::Count::from_u64(1_088));
        assert_eq!(released.held.work, pn_cbor_serde::account::Count::zero());
        assert_eq!(released.live_buffer_bytes, pn_cbor_serde::account::Count::zero());
        Ok(())
    }

    /// ´test:unit:early-recorded-release-keeps-its-checkpoint´
    #[test]
    fn early_recorded_release_keeps_its_checkpoint() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root")?;
        let mut success = DivisionWorkspace::acquire(1, &lane).map_err(|_| "acquire")?;
        success.record_release(None).map_err(|_| "record")?;
        assert_eq!(success.record_release(None), Err(ReleaseSignalFailure::InvalidState));
        assert_eq!(
            lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes,
            pn_cbor_serde::account::Count::from_u64(4)
        );
        success.close().map_err(|_| "close")?;
        assert_eq!(
            lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes,
            pn_cbor_serde::account::Count::zero()
        );

        let mut failed = DivisionWorkspace::acquire(1, &lane).map_err(|_| "acquire")?;
        failed
            .record_release(Some(OperationFailure::Storage(StorageFailure {
                phase: "physical-release",
            })))
            .map_err(|_| "record")?;
        let retained = failed.close().err().ok_or("failed release accepted")?;
        assert_eq!(retained.reservation.capacity(), &pn_cbor_serde::account::Count::from_u64(4));
        assert_eq!(
            lane.snapshot().map_err(|_| "snapshot")?.live_buffer_bytes,
            pn_cbor_serde::account::Count::from_u64(4)
        );
        Ok(())
    }
}
