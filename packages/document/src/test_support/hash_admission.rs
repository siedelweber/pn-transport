//! Test-only supplied FNV-1a hash admission and call observations.

use core::convert::Infallible;
use std::cell::Cell;

use pn_cbor_serde::account::{Count, Counters, OperationFailure, PrimitiveCost, ReservationKind};
use pn_hash::{ByteAlgorithm, ByteHashState};

use crate::adapters::hashing::{
    HashAdmission, HashCalls, HashCosts, HashEvidence, HashEvidenceClass, HashOperands, HashQuote, HashQuoteFailure,
    HashResourceRole, HashVector, SuppliedHashCosts,
};

/// A test-only eight-byte FNV-1a algorithm.
#[derive(Debug)]
pub(crate) struct FnvAlgorithm;

/// One test-only FNV-1a state.
#[derive(Debug)]
pub(crate) struct FnvState(u64);

impl ByteAlgorithm for FnvAlgorithm {
    type Digest = [u8; 8];
    type Error = Infallible;
    type State = FnvState;
    const ID: &'static str = "org.example.test.fnv1a64";
    const OUTPUT_LEN: usize = 8;

    fn start() -> Result<Self::State, Self::Error> {
        Ok(FnvState(0xcbf2_9ce4_8422_2325))
    }
}

impl ByteHashState for FnvState {
    type Digest = [u8; 8];
    type Error = Infallible;

    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }

    fn finish(self) -> Result<Self::Digest, Self::Error> {
        Ok(self.0.to_be_bytes())
    }
}

thread_local! {
    static STARTS: Cell<u64> = const { Cell::new(0) };
}

fn start() -> Result<FnvState, Infallible> {
    STARTS.with(|starts| starts.set(starts.get().saturating_add(1)));
    FnvAlgorithm::start()
}

// Justified: The guide's close callback type requires a fallible signature for every algorithm.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible close callback signature"
)]
fn close(_: &mut FnvState) -> Result<(), Infallible> {
    Ok(())
}

fn failure(never: Infallible) -> OperationFailure {
    match never {}
}

fn quote(work: Count) -> HashQuote {
    HashQuote {
        action: PrimitiveCost {
            work,
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
        workspace: Vec::new(),
        close: Counters::zero(),
    }
}

// Justified: The guide's quote callback type requires a fallible signature for fixed costs.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible quote callback signature"
)]
fn initialize_quote(_: &HashOperands) -> Result<HashQuote, HashQuoteFailure> {
    Ok(quote(Count::from_u64(64)))
}

fn write_quote(operands: &HashOperands) -> Result<HashQuote, HashQuoteFailure> {
    let bytes = operands
        .block_len
        .try_mul(&Count::from_u64(8))
        .and_then(|value| value.try_add(&Count::from_u64(64)))
        .map_err(|_| HashQuoteFailure::HostResourceFailure)?;
    Ok(quote(bytes))
}

// Justified: The guide's quote callback type requires a fallible signature for fixed costs.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible quote callback signature"
)]
fn finish_quote(_: &HashOperands) -> Result<HashQuote, HashQuoteFailure> {
    Ok(quote(Count::from_u64(64)))
}

// Justified: The guide's quote callback type requires a fallible signature for fixed costs.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible quote callback signature"
)]
fn close_quote(_: &HashOperands) -> Result<HashQuote, HashQuoteFailure> {
    Ok(quote(Count::from_u64(32)))
}

// Justified: The guide's finite bound callback type requires a fallible signature.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible finite-bound callback signature"
)]
fn finite_bound(_: &HashOperands) -> Result<Count, HashQuoteFailure> {
    Ok(Count::from_u64(8256))
}

// Justified: The guide's resource callback type requires a fallible signature for fixed capacity.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible resource callback signature"
)]
fn wrapper_capacity(_: &HashOperands) -> Result<Count, HashQuoteFailure> {
    Ok(Count::from_u64(128))
}

// Justified: The guide's resource callback type requires a fallible signature for fixed capacity.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible resource callback signature"
)]
fn digest_capacity(_: &HashOperands) -> Result<Count, HashQuoteFailure> {
    Ok(Count::from_u64(8))
}

// Justified: The guide's resource callback type requires a fallible signature for fixed close credit.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible resource callback signature"
)]
fn resource_close(_: &HashOperands) -> Result<Counters, HashQuoteFailure> {
    Ok(Counters {
        work: Count::from_u64(32),
        ..Counters::zero()
    })
}

const ROSTER: [HashResourceRole; 2] = [
    HashResourceRole {
        name: "wrapper",
        kind: ReservationKind::Resident,
        capacity: wrapper_capacity,
        close: resource_close,
    },
    HashResourceRole {
        name: "digest",
        kind: ReservationKind::Resident,
        capacity: digest_capacity,
        close: resource_close,
    },
];

const VECTORS: [HashVector; 3] = [
    HashVector {
        input: b"",
        expected: &[0xcb, 0xf2, 0x9c, 0xe4, 0x84, 0x22, 0x23, 0x25],
    },
    HashVector {
        input: b"a",
        expected: &[0xaf, 0x63, 0xdc, 0x4c, 0x86, 0x01, 0xec, 0x8c],
    },
    HashVector {
        input: b"foobar",
        expected: &[0x85, 0x94, 0x41, 0x71, 0xf7, 0x39, 0x67, 0xe8],
    },
];

/// Inspect the test algorithm's independent literal rows.
pub(crate) const fn vectors() -> &'static [HashVector] {
    &VECTORS
}

/// Build one supplied declaration for the public admission controls.
pub(crate) fn declaration() -> HashAdmission<FnvState, [u8; 8], Infallible> {
    HashAdmission {
        algorithm_id: FnvAlgorithm::ID,
        cost_edition: 0,
        output_len: 8,
        vectors: &VECTORS,
        operations: &["hash/close", "hash/finish", "hash/quote", "hash/start", "hash/write"],
        evidence: HashEvidence {
            semantic_domain: Some(FnvAlgorithm::ID),
            selected_cost_identity: Some(0),
            quote_trace: Some(&[]),
            finite_bound: Some(finite_bound),
            resource_roster: Some(&ROSTER),
            close_contract: Some(resource_close),
            class: HashEvidenceClass::SupplierWarrant,
        },
        calls: HashCalls {
            start,
            write: FnvState::write,
            finish: FnvState::finish,
            close,
            failure,
        },
        costs: HashCosts::Supplied(SuppliedHashCosts {
            initialize: initialize_quote,
            write: write_quote,
            finish: finish_quote,
            close: close_quote,
        }),
    }
}

/// Inspect the start callback count after construction.
pub(crate) fn starts() -> u64 {
    STARTS.with(Cell::get)
}

/// Reset the start callback count before a control.
pub(crate) fn clear_starts() {
    STARTS.with(|starts| starts.set(0));
}
