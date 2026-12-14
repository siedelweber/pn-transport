//! Declaration and admission of independent byte hash algorithms.
//!
//! Productive sessions will consume these validated declarations when the common
//! account exposes retained lane identity.

use core::cmp::Ordering;

use pn_cbor_serde::account::{AtomicResource, Count, Counters, Lane, OperationFailure, PrimitiveCost, ReservationKind, Stop};
use pn_hash::ByteAlgorithm;
#[cfg(feature = "blake3")]
use pn_hash::{Blake3Algorithm, Blake3State, ByteHashState};

/// Implementation calls bound to one immutable admission.
#[derive(Debug)]
pub struct HashCalls<S, D, E> {
    /// Begin a fresh byte sequence.
    pub start: fn() -> Result<S, E>,
    /// Append exactly one supplied slice.
    pub write: fn(&mut S, &[u8]) -> Result<(), E>,
    /// Consume the state for its one digest.
    pub finish: fn(S) -> Result<D, E>,
    /// Dispose of a state under its admitted closing authority.
    pub close: fn(&mut S) -> Result<(), E>,
    /// Map an implementation failure into the common account vocabulary.
    pub failure: fn(E) -> OperationFailure,
}

/// One independent byte and expected digest pair.
#[derive(Debug)]
pub struct HashVector {
    /// Complete input bytes.
    pub input: &'static [u8],
    /// Complete expected digest bytes.
    pub expected: &'static [u8],
}

/// Checked logical operands available to a supplied cost formula.
#[derive(Debug)]
pub struct HashOperands {
    /// Length of this logical write block.
    pub block_len: Count,
    /// Declared logical state extent.
    pub state_extent: Count,
    /// Aggregate input length after this block.
    pub total: Count,
}

/// A formula's refusal before productive work starts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HashQuoteFailure {
    /// Backing of the quote or its exact arithmetic failed.
    HostResourceFailure,
    /// A declaration could not cover its promised operation.
    AdapterContractViolation,
}

/// Work, resources and close credit for one supplied call.
#[derive(Debug)]
pub struct HashQuote {
    /// Productive work, without workspace request dimensions.
    pub action: PrimitiveCost,
    /// Complete ordered atomic workspace.
    pub workspace: Vec<AtomicResource>,
    /// Closing credit for the call.
    pub close: Counters,
}

/// Selected per-operation cost formulas for a supplied algorithm.
#[derive(Debug)]
pub struct SuppliedHashCosts {
    /// Initialization quote.
    pub initialize: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    /// Logical write quote.
    pub write: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    /// Consuming finish quote.
    pub finish: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    /// Close quote.
    pub close: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
}

/// The selected cost admission.
#[derive(Debug)]
pub enum HashCosts {
    /// Library-owned BLAKE3 edition zero.
    Blake3EditionZero,
    /// Supplier-warranted cost formulas.
    Supplied(SuppliedHashCosts),
    /// Recognized semantics without a usable cost admission.
    Unevidenced,
}

/// A named logical resource in acquisition order.
#[derive(Debug)]
pub struct HashResourceRole {
    /// Static role name.
    pub name: &'static str,
    /// Resident allocation or nonresident reservation.
    pub kind: ReservationKind,
    /// Exact logical capacity formula.
    pub capacity: fn(&HashOperands) -> Result<Count, HashQuoteFailure>,
    /// Prepaid close quote.
    pub close: fn(&HashOperands) -> Result<Counters, HashQuoteFailure>,
}

/// A checked finite-work bound over logical hash operands.
pub type HashFiniteBound = fn(&HashOperands) -> Result<Count, HashQuoteFailure>;

/// A checked closing quote over logical hash operands.
pub type HashCloseQuote = fn(&HashOperands) -> Result<Counters, HashQuoteFailure>;

/// Origin of evidence for the selected admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HashEvidenceClass {
    /// Library-owned admission requiring separate qualification.
    LibraryQualified,
    /// Supplier's finite-cost and semantic warrant.
    SupplierWarrant,
    /// No usable warrant.
    Missing,
}

/// Presence and binding evidence inspected before a hash session starts.
#[derive(Debug)]
pub struct HashEvidence {
    /// Supplied semantic domain.
    pub semantic_domain: Option<&'static str>,
    /// Selected cost-admission identity.
    pub selected_cost_identity: Option<u64>,
    /// Previously admitted supplied-quote trace.
    pub quote_trace: Option<&'static [PrimitiveCost]>,
    /// Finite work bound for checked logical operands.
    pub finite_bound: Option<HashFiniteBound>,
    /// Complete logical resource roster.
    pub resource_roster: Option<&'static [HashResourceRole]>,
    /// Complete closing contract.
    pub close_contract: Option<HashCloseQuote>,
    /// Distinct library or supplier evidence class.
    pub class: HashEvidenceClass,
}

/// Immutable typed declaration borrowed by an admitted handle.
#[derive(Debug)]
pub struct HashAdmission<S, D, E> {
    /// Semantic algorithm identifier.
    pub algorithm_id: &'static str,
    /// Cost-admission edition, separate from semantic identity.
    pub cost_edition: u64,
    /// Exact digest width.
    pub output_len: usize,
    /// Independently sourced vectors.
    pub vectors: &'static [HashVector],
    /// Sorted supported operation keys.
    pub operations: &'static [&'static str],
    /// Presence and qualification claims.
    pub evidence: HashEvidence,
    /// Bound implementation functions.
    pub calls: HashCalls<S, D, E>,
    /// Selected cost form.
    pub costs: HashCosts,
}

/// A refused public supplier declaration.
#[derive(Debug)]
pub enum HashAdmissionFailure<'account> {
    /// A present declaration field is incompatible with the contract.
    Unsupported,
    /// Required admission evidence is absent.
    EvidenceUnavailable,
    /// The selected account stopped during admission.
    Stopped(Stop<'account>),
}

trait ErasedHashEntry {
    fn algorithm_id(&self) -> &'static str;
    fn output_len(&self) -> usize;
    fn cost_edition(&self) -> u64;
}

impl<S, D, E> ErasedHashEntry for HashAdmission<S, D, E> {
    fn algorithm_id(&self) -> &'static str {
        self.algorithm_id
    }

    fn output_len(&self) -> usize {
        self.output_len
    }

    fn cost_edition(&self) -> u64 {
        self.cost_edition
    }
}

/// A validated, borrowing algorithm entry for a later accounted session.
pub struct AdmittedHashAlgorithm<'entry> {
    entry: &'entry dyn ErasedHashEntry,
}

impl core::fmt::Debug for AdmittedHashAlgorithm<'_> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("AdmittedHashAlgorithm")
            .field("algorithm_id", &self.algorithm_id())
            .field("output_len", &self.output_len())
            .field("cost_edition", &self.cost_edition())
            .finish()
    }
}

impl AdmittedHashAlgorithm<'_> {
    /// Return the semantic identifier without starting a session.
    #[must_use]
    pub fn algorithm_id(&self) -> &'static str {
        self.entry.algorithm_id()
    }

    /// Return the declared digest width without starting a session.
    #[must_use]
    pub fn output_len(&self) -> usize {
        self.entry.output_len()
    }

    /// Return the selected cost edition without starting a session.
    #[must_use]
    pub fn cost_edition(&self) -> u64 {
        self.entry.cost_edition()
    }
}

fn admit_work<'account>(lane: &Lane<'account>, work: u64) -> Result<(), HashAdmissionFailure<'account>> {
    lane.admit(
        "hash/admission",
        PrimitiveCost {
            work: Count::from_u64(work),
            resolver_calls: Count::zero(),
            allocation_request_bytes: Count::zero(),
            storage_reservation_bytes: Count::zero(),
            proposed_depth: Count::zero(),
        },
    )
    .and_then(pn_cbor_serde::account::Permit::start)
    .map_err(HashAdmissionFailure::Stopped)
}

fn checked_tag<'account>(lane: &Lane<'account>, scalar_words: u64) -> Result<(), HashAdmissionFailure<'account>> {
    // Keep the slot access and scalar comparison as separate admitted steps.
    admit_work(lane, 1)?;
    admit_work(lane, scalar_words)
}

fn checked_length<'account>(lane: &Lane<'account>, left: usize, right: usize) -> Result<bool, HashAdmissionFailure<'account>> {
    let left = u64::try_from(left).map_err(|_| HashAdmissionFailure::Unsupported)?;
    let right = u64::try_from(right).map_err(|_| HashAdmissionFailure::Unsupported)?;
    let width = |value: u64| u64::from(value > u64::from(u32::MAX)) + 1;
    admit_work(lane, 1 + width(left).max(width(right)))?;
    Ok(Count::from_u64(left).cmp_exact(&Count::from_u64(right)) == Ordering::Equal)
}

fn checked_key_equal<'account>(lane: &Lane<'account>, left: &str, right: &str) -> Result<bool, HashAdmissionFailure<'account>> {
    if !checked_length(lane, left.len(), right.len())? {
        return Ok(false);
    }
    let mut equal = true;
    for (a, b) in left.as_bytes().chunks(1024).zip(right.as_bytes().chunks(1024)) {
        let count = u64::try_from(a.len()).map_err(|_| HashAdmissionFailure::Unsupported)?;
        admit_work(lane, count.saturating_mul(3))?;
        if a != b {
            equal = false;
            break;
        }
    }
    Ok(equal)
}

fn checked_key_order<'account>(lane: &Lane<'account>, left: &str, right: &str) -> Result<bool, HashAdmissionFailure<'account>> {
    let short = left.len().min(right.len());
    let mut ordering = Ordering::Equal;
    for (a, b) in left.as_bytes()[..short]
        .chunks(1024)
        .zip(right.as_bytes()[..short].chunks(1024))
    {
        let count = u64::try_from(a.len()).map_err(|_| HashAdmissionFailure::Unsupported)?;
        admit_work(lane, count.saturating_mul(3))?;
        if a != b {
            ordering = a.cmp(b);
            break;
        }
    }
    if ordering == Ordering::Equal {
        let _ = checked_length(lane, left.len(), right.len())?;
        ordering = left.len().cmp(&right.len());
    }
    Ok(ordering == Ordering::Less)
}

const ALLOWED_KEYS: &[&str] = &[
    "cancellation/check",
    "cancellation/close",
    "cancellation/quote",
    "hash/close",
    "hash/finish",
    "hash/quote",
    "hash/start",
    "hash/write",
    "membership/check",
    "membership/close",
    "membership/prepare",
    "membership/quote",
    "predicate/close",
    "predicate/evaluate",
    "predicate/prepare",
    "predicate/quote",
    "prefix/close",
    "prefix/decode",
    "prefix/prepare",
    "prefix/quote",
    "regex/close",
    "regex/compile",
    "regex/full-match",
    "regex/quote",
    "sink/append",
    "sink/begin",
    "sink/close",
    "sink/finish",
    "sink/flush",
    "sink/quote",
    "source/begin",
    "source/close",
    "source/quote",
    "source/receive",
];

fn contains_key<'account>(lane: &Lane<'account>, entries: &[&str], wanted: &str) -> Result<bool, HashAdmissionFailure<'account>> {
    for entry in entries {
        admit_work(lane, 2)?;
        admit_work(lane, 1)?;
        if checked_key_equal(lane, entry, wanted)? {
            return Ok(true);
        }
        admit_work(lane, 2)?;
    }
    admit_work(lane, 2)?;
    Ok(false)
}

/// Check a caller's immutable supplier warrant and retain its typed declaration.
///
/// The constructor executes no algorithm, quote or vector callback and retains no
/// session resource. The identifier's octets are supplier evidence, not an
/// additional comparison at this construction boundary.
///
/// # Errors
/// Returns missing evidence, incompatible declaration or the selected account's
/// original stop in the guide's serial inspection order.
pub fn admit_supplied<'entry, 'account, A: ByteAlgorithm>(
    lane: &Lane<'account>,
    declaration: &'entry HashAdmission<A::State, A::Digest, A::Error>,
) -> Result<AdmittedHashAlgorithm<'entry>, HashAdmissionFailure<'account>> {
    let evidence = &declaration.evidence;
    checked_tag(lane, 1)?;
    if evidence.semantic_domain.is_none() {
        return Err(HashAdmissionFailure::EvidenceUnavailable);
    }
    checked_tag(lane, 2)?;
    match evidence.selected_cost_identity {
        None => return Err(HashAdmissionFailure::EvidenceUnavailable),
        Some(identity) if identity != declaration.cost_edition => return Err(HashAdmissionFailure::Unsupported),
        Some(_) => {}
    }
    match declaration.costs {
        HashCosts::Unevidenced => return Err(HashAdmissionFailure::EvidenceUnavailable),
        HashCosts::Blake3EditionZero => return Err(HashAdmissionFailure::Unsupported),
        HashCosts::Supplied(_) => {}
    }
    checked_tag(lane, 1)?;
    if declaration.operations.is_empty() {
        return Err(HashAdmissionFailure::EvidenceUnavailable);
    }
    checked_tag(lane, 1)?;
    if evidence.quote_trace.is_none() {
        return Err(HashAdmissionFailure::EvidenceUnavailable);
    }
    checked_tag(lane, 1)?;
    if evidence.finite_bound.is_none() {
        return Err(HashAdmissionFailure::EvidenceUnavailable);
    }
    checked_tag(lane, 1)?;
    if evidence.resource_roster.is_none() {
        return Err(HashAdmissionFailure::EvidenceUnavailable);
    }
    checked_tag(lane, 1)?;
    if evidence.close_contract.is_none() {
        return Err(HashAdmissionFailure::EvidenceUnavailable);
    }
    checked_tag(lane, 1)?;
    match evidence.class {
        HashEvidenceClass::Missing => return Err(HashAdmissionFailure::EvidenceUnavailable),
        HashEvidenceClass::LibraryQualified => return Err(HashAdmissionFailure::Unsupported),
        HashEvidenceClass::SupplierWarrant => {}
    }
    let mut previous = None;
    for key in declaration.operations {
        if !contains_key(lane, ALLOWED_KEYS, key)? {
            return Err(HashAdmissionFailure::Unsupported);
        }
        if let Some(prior) = previous
            && !checked_key_order(lane, prior, key)?
        {
            return Err(HashAdmissionFailure::Unsupported);
        }
        previous = Some(*key);
    }
    for key in ["hash/start", "hash/write", "hash/finish", "hash/quote", "hash/close"] {
        if !contains_key(lane, declaration.operations, key)? {
            return Err(HashAdmissionFailure::EvidenceUnavailable);
        }
    }
    admit_work(lane, 4)?;
    if !checked_length(lane, declaration.output_len, A::OUTPUT_LEN)? {
        return Err(HashAdmissionFailure::Unsupported);
    }
    if let Some(roster) = evidence.resource_roster {
        // Each role is one structural visit (dec:adapters:admission-check): its capacity and
        // close are formulas over checked operands, so it declares no length to compare here.
        for _ in roster {
            admit_work(lane, 4)?;
        }
    }
    Ok(AdmittedHashAlgorithm { entry: declaration })
}

#[cfg(feature = "blake3")]
const fn ordinary_input<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let mut index = 0;
    let mut next = 0u8;
    while index < N {
        bytes[index] = next;
        index = index.saturating_add(1);
        next = if next == 250 { 0 } else { next.saturating_add(1) };
    }
    bytes
}

#[cfg(feature = "blake3")]
const BLAKE3_INPUT_0: [u8; 0] = ordinary_input();
#[cfg(feature = "blake3")]
const BLAKE3_INPUT_1: [u8; 1] = ordinary_input();
#[cfg(feature = "blake3")]
const BLAKE3_INPUT_1024: [u8; 1024] = ordinary_input();
#[cfg(feature = "blake3")]
const BLAKE3_INPUT_1025: [u8; 1025] = ordinary_input();
#[cfg(feature = "blake3")]
const BLAKE3_INPUT_2048: [u8; 2048] = ordinary_input();
#[cfg(feature = "blake3")]
const BLAKE3_INPUT_2049: [u8; 2049] = ordinary_input();

#[cfg(feature = "blake3")]
const BLAKE3_VECTORS: [HashVector; 6] = [
    HashVector {
        input: &BLAKE3_INPUT_0,
        expected: &[
            0xaf, 0x13, 0x49, 0xb9, 0xf5, 0xf9, 0xa1, 0xa6, 0xa0, 0x40, 0x4d, 0xea, 0x36, 0xdc, 0xc9, 0x49, 0x9b, 0xcb, 0x25,
            0xc9, 0xad, 0xc1, 0x12, 0xb7, 0xcc, 0x9a, 0x93, 0xca, 0xe4, 0x1f, 0x32, 0x62,
        ],
    },
    HashVector {
        input: &BLAKE3_INPUT_1,
        expected: &[
            0x2d, 0x3a, 0xde, 0xdf, 0xf1, 0x1b, 0x61, 0xf1, 0x4c, 0x88, 0x6e, 0x35, 0xaf, 0xa0, 0x36, 0x73, 0x6d, 0xcd, 0x87,
            0xa7, 0x4d, 0x27, 0xb5, 0xc1, 0x51, 0x02, 0x25, 0xd0, 0xf5, 0x92, 0xe2, 0x13,
        ],
    },
    HashVector {
        input: &BLAKE3_INPUT_1024,
        expected: &[
            0x42, 0x21, 0x47, 0x39, 0xf0, 0x95, 0xa4, 0x06, 0xf3, 0xfc, 0x83, 0xde, 0xb8, 0x89, 0x74, 0x4a, 0xc0, 0x0d, 0xf8,
            0x31, 0xc1, 0x0d, 0xaa, 0x55, 0x18, 0x9b, 0x5d, 0x12, 0x1c, 0x85, 0x5a, 0xf7,
        ],
    },
    HashVector {
        input: &BLAKE3_INPUT_1025,
        expected: &[
            0xd0, 0x02, 0x78, 0xae, 0x47, 0xeb, 0x27, 0xb3, 0x4f, 0xae, 0xcf, 0x67, 0xb4, 0xfe, 0x26, 0x3f, 0x82, 0xd5, 0x41,
            0x29, 0x16, 0xc1, 0xff, 0xd9, 0x7c, 0x8c, 0xb7, 0xfb, 0x81, 0x4b, 0x84, 0x44,
        ],
    },
    HashVector {
        input: &BLAKE3_INPUT_2048,
        expected: &[
            0xe7, 0x76, 0xb6, 0x02, 0x8c, 0x7c, 0xd2, 0x2a, 0x4d, 0x0b, 0xa1, 0x82, 0xa8, 0xbf, 0x62, 0x20, 0x5d, 0x2e, 0xf5,
            0x76, 0x46, 0x7e, 0x83, 0x8e, 0xd6, 0xf2, 0x52, 0x9b, 0x85, 0xfb, 0xa2, 0x4a,
        ],
    },
    HashVector {
        input: &BLAKE3_INPUT_2049,
        expected: &[
            0x5f, 0x4d, 0x72, 0xf4, 0x0d, 0x7a, 0x5f, 0x82, 0xb1, 0x5c, 0xa2, 0xb2, 0xe4, 0x4b, 0x1d, 0xe3, 0xc2, 0xef, 0x86,
            0xc4, 0x26, 0xc9, 0x5c, 0x1a, 0xf0, 0xb6, 0x87, 0x95, 0x22, 0x56, 0x30, 0x30,
        ],
    },
];

#[cfg(feature = "blake3")]
const BLAKE3_OPERATIONS: &[&str] = &["hash/close", "hash/finish", "hash/quote", "hash/start", "hash/write"];

#[cfg(feature = "blake3")]
// Justified: The guide's close callback type requires a fallible signature for every algorithm.
#[expect(
    clippy::unnecessary_wraps,
    reason = "listing:adapters:hash-guide-session fixes the fallible close callback signature"
)]
fn blake3_close(_: &mut Blake3State) -> Result<(), core::convert::Infallible> {
    Ok(())
}

#[cfg(feature = "blake3")]
fn blake3_failure(never: core::convert::Infallible) -> OperationFailure {
    match never {}
}

/// Library-owned BLAKE3 declaration awaiting its finite bound and close quotes.
///
/// Its absent fields deliberately make it unavailable for admission until the
/// evidence required by the BLAKE3 admission guide is settled.
#[cfg(feature = "blake3")]
// Justified: The record awaits the guide's finite bound and close evidence before a session can use it.
#[expect(
    dead_code,
    reason = "alg:adapters:hash-guide-start will consume this record when its finite and close evidence is settled"
)]
pub(crate) const BLAKE3_EDITION_ZERO: HashAdmission<Blake3State, [u8; 32], core::convert::Infallible> = HashAdmission {
    algorithm_id: "io.github.siedelweber.pntransport.blake332",
    cost_edition: 0,
    output_len: 32,
    vectors: &BLAKE3_VECTORS,
    operations: BLAKE3_OPERATIONS,
    evidence: HashEvidence {
        semantic_domain: Some("io.github.siedelweber.pntransport.blake332"),
        selected_cost_identity: Some(0),
        quote_trace: Some(&[]),
        finite_bound: None,
        resource_roster: None,
        close_contract: None,
        class: HashEvidenceClass::LibraryQualified,
    },
    calls: HashCalls {
        start: Blake3Algorithm::start,
        write: Blake3State::write,
        finish: Blake3State::finish,
        close: blake3_close,
        failure: blake3_failure,
    },
    costs: HashCosts::Blake3EditionZero,
};

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use pn_cbor_serde::account::{Allowance, FailureClass, LaneAccount, UnsupportedContract, begin};
    use pn_hash::{ByteAlgorithm, ByteHashState};
    use pn_transport_test_fixtures::{Expected, names};

    use super::{HashAdmissionFailure, HashEvidenceClass, admit_supplied};
    use crate::test_support::hash_admission::{FnvAlgorithm, clear_starts, declaration, starts, vectors};

    fn infallible<T>(result: Result<T, core::convert::Infallible>) -> T {
        match result {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    /// The supplier shares independent fixture bytes.
    /// ´test:unit:supplied-fnv-vectors´
    #[test]
    fn supplied_fnv_vectors() -> Result<(), &'static str> {
        let fixtures = names::vectors();
        assert_eq!(fixtures.len(), 3);
        assert_eq!(vectors().len(), fixtures.len());
        for (vector, fixture) in vectors().iter().zip(fixtures) {
            let Expected::Bytes(expected) = fixture.expected else {
                return Err("FNV fixture must contain bytes");
            };
            assert_eq!(vector.input, fixture.input);
            assert_eq!(vector.expected, expected);
            let mut state = infallible(FnvAlgorithm::start());
            infallible(state.write(vector.input));
            assert_eq!(infallible(state.finish()).as_slice(), expected);
        }
        Ok(())
    }

    /// Valid admission does not call the backend or compare identifier octets.
    /// ´test:unit:supplied-admission-and-identifier-trace´
    #[test]
    fn supplied_admission_and_identifier_trace() -> Result<(), &'static str> {
        clear_starts();
        let admitted_declaration = declaration();
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root lane missing")?;
        let admitted = admit_supplied::<FnvAlgorithm>(&lane, &admitted_declaration).map_err(|_| "valid supplier refused")?;
        assert_eq!(admitted.algorithm_id(), FnvAlgorithm::ID);
        assert_eq!(admitted.output_len(), 8);
        assert_eq!(admitted.cost_edition(), 0);
        assert_eq!(starts(), 0);
        let work = lane.snapshot().map_err(|_| "snapshot failed")?.spent_or_peak.work;

        let mut changed = declaration();
        changed.algorithm_id = "a-different-length-identifier-without-a-construction-lookup";
        let mut other_owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let other_lane = other_owner.root().ok_or("other root lane missing")?;
        let other = admit_supplied::<FnvAlgorithm>(&other_lane, &changed).map_err(|_| "changed identifier refused")?;
        assert_eq!(other.algorithm_id(), changed.algorithm_id);
        assert_eq!(
            other_lane.snapshot().map_err(|_| "other snapshot failed")?.spent_or_peak.work,
            work
        );
        assert_eq!(starts(), 0);
        Ok(())
    }

    /// Missing and incompatible fields keep their distinct classes.
    /// ´test:unit:supplied-admission-refusal-order´
    #[test]
    fn supplied_admission_refusal_order() -> Result<(), &'static str> {
        clear_starts();
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root lane missing")?;

        let mut missing = declaration();
        missing.evidence.semantic_domain = None;
        missing.evidence.selected_cost_identity = Some(7);
        assert!(matches!(
            admit_supplied::<FnvAlgorithm>(&lane, &missing),
            Err(HashAdmissionFailure::EvidenceUnavailable)
        ));

        let mut incompatible = declaration();
        incompatible.evidence.selected_cost_identity = Some(7);
        incompatible.evidence.quote_trace = None;
        assert!(matches!(
            admit_supplied::<FnvAlgorithm>(&lane, &incompatible),
            Err(HashAdmissionFailure::Unsupported)
        ));

        let mut wrong_class = declaration();
        wrong_class.evidence.class = HashEvidenceClass::LibraryQualified;
        assert!(matches!(
            admit_supplied::<FnvAlgorithm>(&lane, &wrong_class),
            Err(HashAdmissionFailure::Unsupported)
        ));

        let mut no_key = declaration();
        no_key.operations = &["hash/close", "hash/finish", "hash/quote", "hash/start"];
        assert!(matches!(
            admit_supplied::<FnvAlgorithm>(&lane, &no_key),
            Err(HashAdmissionFailure::EvidenceUnavailable)
        ));

        let mut bad_order = declaration();
        bad_order.operations = &["hash/start", "hash/close", "hash/finish", "hash/quote", "hash/write"];
        assert!(matches!(
            admit_supplied::<FnvAlgorithm>(&lane, &bad_order),
            Err(HashAdmissionFailure::Unsupported)
        ));

        let mut wrong_width = declaration();
        wrong_width.output_len = 9;
        assert!(matches!(
            admit_supplied::<FnvAlgorithm>(&lane, &wrong_width),
            Err(HashAdmissionFailure::Unsupported)
        ));
        assert_eq!(starts(), 0);
        Ok(())
    }

    /// A prior account cause wins.
    /// ´test:unit:supplied-admission-keeps-earlier-stop´
    #[test]
    fn supplied_admission_keeps_earlier_stop() -> Result<(), &'static str> {
        let mut owner = LaneAccount::new(begin(Some(Allowance::Unbounded)));
        let lane = owner.root().ok_or("root lane missing")?;
        let _ = lane.fail(pn_cbor_serde::account::OperationFailure::Unsupported(UnsupportedContract {
            identifier: "prior",
        }));
        let stopped_declaration = declaration();
        let result = admit_supplied::<FnvAlgorithm>(&lane, &stopped_declaration);
        let Err(HashAdmissionFailure::Stopped(stop)) = result else {
            return Err("prior stop was not preserved");
        };
        assert_eq!(stop.class(), FailureClass::Unsupported);
        let snapshot = stop.snapshot().map_err(|_| "stop snapshot failed")?;
        let pn_cbor_serde::account::OperationFailure::Unsupported(contract) = snapshot else {
            return Err("wrong prior cause");
        };
        assert_eq!(contract.identifier, "prior");
        Ok(())
    }
}
