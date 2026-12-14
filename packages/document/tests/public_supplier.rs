//! A separate consumer crate exercises the public supplied-hash boundary.

#![cfg(feature = "hash-protocol")]

use core::convert::Infallible;
use std::cell::Cell;

use pn_cbor_serde::account::{Allowance, Count, Counters, LaneAccount, OperationFailure, PrimitiveCost, ReservationKind, begin};
use pn_document::adapters::hashing::{
    HashAdmission, HashAdmissionFailure, HashCalls, HashCosts, HashEvidence, HashEvidenceClass, HashOperands, HashQuote,
    HashQuoteFailure, HashResourceRole, HashVector, SuppliedHashCosts, admit_supplied,
};
use pn_hash::{ByteAlgorithm, ByteHashState};
use pn_transport_test_fixtures::{Expected, names};

#[derive(Debug)]
struct ExternalFnv;

#[derive(Debug)]
struct ExternalState(u64);

impl ByteAlgorithm for ExternalFnv {
    type Digest = [u8; 8];
    type Error = Infallible;
    type State = ExternalState;
    const ID: &'static str = "org.example.test.fnv1a64";
    const OUTPUT_LEN: usize = 8;

    fn start() -> Result<Self::State, Self::Error> {
        Ok(ExternalState(0xcbf2_9ce4_8422_2325))
    }
}

impl ByteHashState for ExternalState {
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

fn start() -> Result<ExternalState, Infallible> {
    STARTS.with(|value| value.set(value.get().saturating_add(1)));
    ExternalFnv::start()
}

// Justified: The public close callback type requires a fallible signature for every algorithm.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible close callback signature"
)]
fn close(_: &mut ExternalState) -> Result<(), Infallible> {
    Ok(())
}

fn failure(never: Infallible) -> OperationFailure {
    match never {}
}

fn quote(operands: &HashOperands) -> Result<HashQuote, HashQuoteFailure> {
    let work = operands
        .block_len
        .try_mul(&Count::from_u64(8))
        .and_then(|value| value.try_add(&Count::from_u64(64)))
        .map_err(|_| HashQuoteFailure::HostResourceFailure)?;
    Ok(HashQuote {
        action: PrimitiveCost {
            work,
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
        workspace: Vec::new(),
        close: Counters::zero(),
    })
}

// Justified: The public finite bound callback type requires a fallible signature.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible finite-bound callback signature"
)]
fn finite_bound(_: &HashOperands) -> Result<Count, HashQuoteFailure> {
    Ok(Count::from_u64(8256))
}

// Justified: The public resource callback type requires a fallible signature for fixed capacity.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible resource callback signature"
)]
fn wrapper_capacity(_: &HashOperands) -> Result<Count, HashQuoteFailure> {
    Ok(Count::from_u64(128))
}

// Justified: The public resource callback type requires a fallible signature for fixed capacity.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible resource callback signature"
)]
fn digest_capacity(_: &HashOperands) -> Result<Count, HashQuoteFailure> {
    Ok(Count::from_u64(8))
}

// Justified: The public resource callback type requires a fallible signature for fixed close credit.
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

fn declaration() -> HashAdmission<ExternalState, [u8; 8], Infallible> {
    HashAdmission {
        algorithm_id: ExternalFnv::ID,
        cost_edition: 0,
        output_len: ExternalFnv::OUTPUT_LEN,
        vectors: &VECTORS,
        operations: &["hash/close", "hash/finish", "hash/quote", "hash/start", "hash/write"],
        evidence: HashEvidence {
            semantic_domain: Some(ExternalFnv::ID),
            selected_cost_identity: Some(0),
            quote_trace: Some(&[]),
            finite_bound: Some(finite_bound),
            resource_roster: Some(&ROSTER),
            close_contract: Some(resource_close),
            class: HashEvidenceClass::SupplierWarrant,
        },
        calls: HashCalls {
            start,
            write: ExternalState::write,
            finish: ExternalState::finish,
            close,
            failure,
        },
        costs: HashCosts::Supplied(SuppliedHashCosts {
            initialize: quote,
            write: quote,
            finish: quote,
            close: quote,
        }),
    }
}

/// Public supplier admission without the library BLAKE3 feature.
/// ´test:integration:external-supplier-admits-without-blake3´
#[test]
fn external_supplier_admits_without_blake3() -> Result<(), &'static str> {
    let fixtures = names::vectors();
    assert_eq!(fixtures.len(), VECTORS.len());
    for (record, fixture) in VECTORS.iter().zip(fixtures) {
        let Expected::Bytes(expected) = fixture.expected else {
            return Err("FNV fixture must contain bytes");
        };
        assert_eq!(record.input, fixture.input);
        assert_eq!(record.expected, expected);
    }
    let supplied_declaration = declaration();
    let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
    let lane = owner.root().ok_or("root lane missing")?;
    let handle = admit_supplied::<ExternalFnv>(&lane, &supplied_declaration).map_err(|_| "valid supplier refused")?;
    assert_eq!(handle.algorithm_id(), ExternalFnv::ID);
    assert_eq!(handle.output_len(), 8);
    assert_eq!(handle.cost_edition(), 0);
    assert_eq!(STARTS.with(Cell::get), 0);
    let mut missing = declaration();
    missing.evidence.class = HashEvidenceClass::Missing;
    assert!(matches!(
        admit_supplied::<ExternalFnv>(&lane, &missing),
        Err(HashAdmissionFailure::EvidenceUnavailable)
    ));
    Ok(())
}
