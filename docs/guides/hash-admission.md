# Admitted hash adapter · `guide:adapters:hash-admission`

**Abstract (Caller-owned hashing)** · `abst:adapters:hash-guide` This guide specifies the caller-side admitted hash session in `pn-document`, its BLAKE3 admission and the boundary for a supplied algorithm. Implementation status is recorded by commit id in (`tab:transport:implementation-gaps`). Byte hashing belongs to `pn-hash`; naming and publication own their byte readings and results (`dec:adapters:owners`), (`dec:adapters:hash-wrapper`), (`impl:adapters:production`).

## Interface contract · `sec:adapters:hash-guide-interface`

**Decision (Contract status)** · `dec:adapters:hash-guide-status` The declarations in this section render contracts their designs fix or delegate and are frozen by the guide. The wrapper, admitted handle, resolve/prepare/advance/close roles, admission record, edition domain and test algorithm follow (`dec:adapters:hash-wrapper`), (`dec:adapters:hash-entry`), (`sig:adapters:operation-state`), (`sig:adapters:custom-hash`), (`def:adapters:record`), (`dec:adapters:edition-domains`) and (`verif:composition:naming-algorithm-vectors`). Naming support owns lookup. Supplier and backend qualification remain evidence conditions; the public supplier boundary consumes the independent byte protocol (`dec:composition:naming-support`), (`dec:transport:component-guide-boundary`), (`dec:composition:naming-migration`).

**Signature (Account surface consumed)** · `sig:adapters:hash-guide-account-core` The account comes from `pn_cbor_serde::account` under `serde` or `value`. `Count` and its checked natural arithmetic, `Allowance`, `Ceilings`, `Counters`, `PrimitiveCost`, `OperationFailure`, borrowed `Stop` and `begin` have the spellings in (`sec:execution:account-concrete-interface`). Every productive hash port takes `&Lane<'_>`: a serial root selects `LaneAccount::root` or `OwnedAccount::root_lane`, and nested or forked work receives its selected lane. `Context` supplies setup, observation and the serial accounting substrate, not an alternative port receiver. `FailureClass` includes `ActionEnded` as well as `Exhausted`, `Malformed`, `Nonconforming`, `Unsupported`, `EvidenceUnavailable`, `AdapterContractViolation`, `HostResourceFailure`, `Source`, `Storage` and `Cancelled`. A required failure latches the account-wide cause; a physical failure in discardable work follows the action-local classification and promotion conditions of (`dec:execution:account-started-failure`). Unresolved: the lane-aware action-local stop and account-only settlement capability for discardable hash work. Settles with (`open:execution:account-speculative-capability`). `Ambiguous` is a document-selection refusal outside the account enum (`dec:execution:account-shared-borrow`), (`sig:execution:account-capability-interface`), (`sig:execution:account-error-interface`), (`dec:adapters:permit-ownership`), (`def:transport:foundation-checked-outcomes`).

**Signature (Existing algorithm consumed)** · `sig:adapters:hash-guide-existing` The legacy `pn_hash::Hasher` exposes `fn write(&mut self, bytes: &[u8])` and `fn finish(&self) -> [u8; 32]`; `pn_hash::Blake3Hasher::new() -> Self` is under `blake3`. The independent byte protocol below uses algorithm-declared width and consuming finish. `packages/hash/src/backend.rs` delegates to BLAKE3 1.8.8 with default features disabled and `std` enabled. The ordinary digest is the first 32 BLAKE3 output bytes under `io.github.siedelweber.pntransport.blake332` (`obs:adapters:hash-source`), (`def:composition:naming-algorithm`).

**Signature (Caller boundary)** · `sig:adapters:hash-guide-session` The crate-local `pn_document::adapters::hashing` boundary renders (`dec:adapters:hash-wrapper`) and (`sig:adapters:operation-state`). `HashSession` retains algorithm identity, declared output length, selected cost identity, exact aggregate input `Count`, backend state and closing authority. Its productive `start`, `write`, consuming `finish` and consuming `close` take the selected `&Lane<'_>`; a returned borrowed owner retains the account lifetime independently of the shorter lane loan. `HashCalls` and `SuppliedHashCosts` bind initialization, logical writes, finish, quote and close independently; `HashCosts::Unevidenced` retains recognized support without cost evidence. A failed write retains partial state and permits only reserved closing; an ended action retains its action identity and partial state, and later calls do not advance or repeat settlement. `cost_edition: u64` is distinct from the algorithm identifier; library-assigned admission editions are zero before stable (`dec:execution:account-shared-borrow`), (`dec:execution:account-retained-binding`), (`dec:adapters:edition-domains`), (`dec:transport:stable-identities`). Unresolved: the action-local stop and account-only settlement capability for a discardable hash session. Settles with (`open:execution:account-speculative-capability`).

**Listing (Caller contract)** · `listing:adapters:hash-guide-session`

```rust
// pn_document::adapters::hashing; selected-lane admitted session.
use pn_cbor_serde::account::{AtomicResource, ClosingLease, Count, Counters, Lane, OperationFailure, OwnedClosingLease, PrimitiveCost, RetainedReservation, Stop};
pub struct HashCalls<S, D, E> {
    pub start: fn() -> Result<S, E>,
    pub write: fn(&mut S, &[u8]) -> Result<(), E>,
    pub finish: fn(S) -> Result<D, E>,
    pub close: fn(&mut S) -> Result<(), E>,
    pub failure: fn(E) -> OperationFailure,
}
pub struct HashAdmission<S, D, E> {
    pub algorithm_id: &'static str,
    pub cost_edition: u64,
    pub output_len: usize,
    pub vectors: &'static [HashVector],
    pub operations: &'static [&'static str],
    pub evidence: HashEvidence,
    pub calls: HashCalls<S, D, E>,
    pub costs: HashCosts,
}
pub struct HashVector {
    pub input: &'static [u8],
    pub expected: &'static [u8],
}
pub enum HashCosts {
    Blake3EditionZero,
    Supplied(SuppliedHashCosts),
    Unevidenced,
}
pub struct HashOperands {
    pub block_len: Count,
    pub state_extent: Count,
    pub total: Count,
}
pub struct SuppliedHashCosts {
    pub initialize: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    pub write: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    pub finish: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    pub close: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
}
pub struct HashQuote {
    pub action: PrimitiveCost,
    pub workspace: Vec<AtomicResource>,
    pub close: Counters,
}
pub enum HashQuoteFailure { HostResourceFailure, AdapterContractViolation }
pub struct HashResourceRole {
    pub name: &'static str,
    pub kind: pn_cbor_serde::account::ReservationKind,
    pub capacity: fn(&HashOperands) -> Result<Count, HashQuoteFailure>,
    pub close: fn(&HashOperands) -> Result<Counters, HashQuoteFailure>,
}
pub struct HashEvidence {
    pub semantic_domain: Option<&'static str>,
    pub selected_cost_identity: Option<u64>,
    pub quote_trace: Option<&'static [PrimitiveCost]>,
    pub finite_bound: Option<fn(&HashOperands) -> Result<Count, HashQuoteFailure>>,
    pub resource_roster: Option<&'static [HashResourceRole]>,
    pub close_contract: Option<fn(&HashOperands) -> Result<Counters, HashQuoteFailure>>,
    pub class: HashEvidenceClass,
}
pub enum HashEvidenceClass { LibraryQualified, SupplierWarrant, Missing }
pub(crate) struct HashSession<'entry, 'account, S, D, E> {
    // Private fields; no external constructor.
    admission: &'entry HashAdmission<S, D, E>,
    state: Option<S>,
    total: Count,
    resources: Vec<RetainedReservation<'account>>,
    lease: Option<ClosingLease<'account>>,
    stop: Option<Stop<'account>>,
    close_failure: Option<Stop<'account>>,
}
impl<'entry, 'account, S, D: AsRef<[u8]>, E> HashSession<'entry, 'account, S, D, E> {
    pub(crate) fn start(lane: &Lane<'account>, admission: &'entry HashAdmission<S, D, E>) -> Result<Self, HashStartFailure<'entry, 'account, S, D, E>>;
    // The short lane loan does not become a reference stored in the result.
    pub(crate) fn write(
        &mut self, lane: &Lane<'account>, bytes: &[u8], cancellation: Option<&dyn crate::Cancellation>,
    ) -> Result<(), Stop<'account>>;
    pub(crate) fn finish(self, lane: &Lane<'account>) -> Result<OwnedDigest<'account>, HashFinishFailure<'entry, 'account, S, D, E>>;
    pub(crate) fn finish_owned(self, lane: &Lane<'account>) -> Result<OwnedHashDigest, HashFinishFailure<'entry, 'account, S, D, E>>;
    pub(crate) fn close(self, lane: &Lane<'account>) -> Result<(), Self>;
}
pub(crate) struct HashStartFailure<'entry, 'account, S, D, E> {
    session: HashSession<'entry, 'account, S, D, E>,
    stop: Option<Stop<'account>>,
}
impl<'entry, 'account, S, D, E> HashStartFailure<'entry, 'account, S, D, E> {
    pub(crate) fn failure(&self) -> Option<&Stop<'account>>;
    pub(crate) fn close(self, lane: &Lane<'account>) -> Result<(), Self>;
}
pub(crate) struct HashFinishFailure<'entry, 'account, S, D, E> {
    session: HashSession<'entry, 'account, S, D, E>,
    stop: Option<Stop<'account>>,
    owner_required: bool,
}
impl<'entry, 'account, S, D, E> HashFinishFailure<'entry, 'account, S, D, E> {
    pub(crate) fn failure(&self) -> Option<&Stop<'account>>;
    pub(crate) fn owner_required(&self) -> bool;
    pub(crate) fn close(self, lane: &Lane<'account>) -> Result<(), Self>;
}
```

**Definition (Logical hash roster)** · `def:adapters:hash-guide-roster` The session reserves a resident 128-logical-byte wrapper and the selected algorithm state at start. BLAKE3's state roster is a resident 512-logical-byte fixed state, a resident `32 * (h + 1)`-logical-byte chaining-value array and a resident `4 * w(n)`-logical-byte exact-total counter; `n` is admitted aggregate input, `h = ceil(log2(max(1, ceil(n / 1024))))`, and `w` is the common natural-number limb width. Starting at `n = 0`, a write reserves full replacement capacities before a block that increases `h` or `w`, copies the previous logical entries through the common copy trace and releases the old reservation at its prescribed checkpoint. Finish reserves a resident 128-logical-byte scratch record before reduction and exactly `d` resident digest octets, where `d` is the declared output length, before result construction. The box of an erased run is physical backing for the wrapper role, not another logical resource. These quantities apply when the backend stores the roles inline or in a physical allocation of another size. Closing visits the finite roster and chaining extent once (`dec:adapters:hash-resources`), (`dec:adapters:logical-workspace`), (`dec:execution:account-logical-layout`), (`dec:execution:account-closing-transitions`).

**Signature (Erased admitted algorithm)** · `sig:adapters:hash-guide-erased` `AdmittedHashAlgorithm<'entry>` is the public immutable handle held by naming support for algorithms with different state, error and digest types. It borrows a validated declaration and exposes its semantic identifier, declared output length and separate cost edition without starting work. Its productive `start` receives the selected `&Lane<'_>`; a returned run retains its typed session and closing authority without borrowing the lane handle. `write` retains a failed or ended session for settlement only; `finish` and `close` consume it. `OwnedDigest` transfers finished bytes and their original prepaid closing authority; its byte loan cannot outlive it. The run's box is physical backing for the session's 128-logical-byte wrapper role and adds no logical request, and digest storage is the roster's `d`-octet role, independent of physical allocation shape (`dec:adapters:hash-resources`), (`dec:adapters:logical-workspace`). An allocator's returned failure is `HostResourceFailure`; abort supplies no Rust result. A public borrowing constructor validates an outside supplier's typed declaration without a library-private trait implementation or a BLAKE3 feature; naming's public support constructor receives that handle in its algorithm sequence (`sig:adapters:custom-hash`), (`dec:composition:naming-support`), (`dec:adapters:hash-entry`), (`dec:execution:account-shared-borrow`).

**Listing (Erased handle and run)** · `listing:adapters:hash-guide-erased`

```rust
// pn_document::adapters::hashing; selected-lane form, with no Send or Sync bound.
pub struct AdmittedHashAlgorithm<'entry> {
    entry: &'entry dyn ErasedHashEntry,
}
pub(crate) struct OwnedDigest<'account> {
    bytes: Vec<u8>,
    resources: Vec<RetainedReservation<'account>>,
    lease: Option<ClosingLease<'account>>,
}
impl<'account> OwnedDigest<'account> {
    pub fn as_bytes(&self) -> &[u8];
    pub(crate) fn close(self, lane: &Lane<'account>) -> Result<(), Self>;
}
pub struct OwnedHashDigest {
    bytes: Vec<u8>,
    leases: Vec<OwnedClosingLease>,
}
impl OwnedHashDigest {
    pub fn as_bytes(&self) -> &[u8];
    pub fn close(self) -> Result<(), Self>;
}
pub(crate) struct TypedErasedRun<'entry, 'account, S, D, E> {
    // The box holding this run backs the session's wrapper reservation.
    session: Option<HashSession<'entry, 'account, S, D, E>>,
}
pub(crate) trait ErasedHashEntry {
    fn algorithm_id(&self) -> &'static str;
    fn output_len(&self) -> usize;
    fn cost_edition(&self) -> u64;
    fn start<'entry, 'account>(
        &'entry self, lane: &Lane<'account>,
    ) -> Result<Box<dyn ErasedHashRun<'entry, 'account> + 'entry>, ErasedHashFailure<'entry, 'account>>;
}
pub(crate) trait ErasedHashRun<'entry, 'account> {
    fn write(
        &mut self, lane: &Lane<'account>, bytes: &[u8], cancellation: Option<&dyn crate::Cancellation>,
    ) -> Result<(), Stop<'account>>;
    fn finish(
        self: Box<Self>, lane: &Lane<'account>,
    ) -> Result<OwnedDigest<'account>, ErasedHashFailure<'entry, 'account>>;
    fn close(
        self: Box<Self>, lane: &Lane<'account>,
    ) -> Result<(), ErasedHashFailure<'entry, 'account>>;
}
pub(crate) struct HashClosingOwner<'account> {
    resources: Vec<RetainedReservation<'account>>,
    lease: Option<ClosingLease<'account>>,
}
pub(crate) struct ErasedHashFailure<'entry, 'account> {
    run: Option<Box<dyn ErasedHashRun<'entry, 'account> + 'entry>>,
    closing: Option<HashClosingOwner<'account>>,
    stop: Option<Stop<'account>>,
}
impl<'entry, 'account> ErasedHashFailure<'entry, 'account> {
    pub(crate) fn failure(&self) -> Option<&Stop<'account>>;
    pub(crate) fn close(self, lane: &Lane<'account>) -> Result<(), Self>;
}
impl<'entry> AdmittedHashAlgorithm<'entry> {
    pub(crate) fn from_record<S, D, E>(record: &'entry HashAdmission<S, D, E>) -> Self
    where
        HashAdmission<S, D, E>: ErasedHashEntry;
    pub fn algorithm_id(&self) -> &'static str;
    pub fn output_len(&self) -> usize;
    pub fn cost_edition(&self) -> u64;
    pub(crate) fn start<'account>(
        &self, lane: &Lane<'account>,
    ) -> Result<Box<dyn ErasedHashRun<'entry, 'account> + 'entry>, ErasedHashFailure<'entry, 'account>>;
}
pub enum HashAdmissionFailure<'account> {
    Unsupported,
    EvidenceUnavailable,
    Stopped(Stop<'account>),
}
pub fn admit_supplied<'entry, 'account, A: pn_hash::ByteAlgorithm>(
    lane: &Lane<'account>,
    declaration: &'entry HashAdmission<A::State, A::Digest, A::Error>,
) -> Result<AdmittedHashAlgorithm<'entry>, HashAdmissionFailure<'account>>;
```

**Signature (Public supplier admission)** · `sig:adapters:hash-guide-supplier` `HashAdmission`, `HashCalls`, `HashCosts`, `SuppliedHashCosts`, `HashQuote`, `HashQuoteFailure`, `HashOperands`, `HashResourceRole`, `HashEvidence`, `HashEvidenceClass` and `HashVector` are public declaration carriers in `pn_document::adapters::hashing` under `hash-protocol`. `admit_supplied` borrows the caller's immutable typed declaration and selected lane, returning a borrowing `AdmittedHashAlgorithm` whose fields remain private. The caller names the algorithm type, as in `admit_supplied::<A>(lane, &declaration)`, because a record's state, digest and error types do not determine `A`. The vector, operation, quote-trace and roster sequences are `'static` slices, so a declaration, including the library's `const` BLAKE3 record, is written without allocation. The caller supplies `A::ID`, `A::OUTPUT_LEN`, independent vectors, calls, cost identity, operation keys and warrant; the constructor checks declaration consistency, not membership in a library algorithm list. The public constructor admits only `HashEvidenceClass::SupplierWarrant`; `LibraryQualified` is reserved for the library-owned record and cannot be asserted through this route. It inspects the eight presence/kind tags in the design's order, validates the operation list, checks required `hash/start`, `hash/write`, `hash/finish`, `hash/quote`, `hash/close` in that order, then inspects declared lengths including output width. The listed keys are exact ASCII local admission identifiers. Quote and resource formulas receive only checked `HashOperands`: logical block length, logical state extent and exact aggregate input `Count`; the supplier warrant excludes backend state, host width, allocation and cache history as price operands. It makes no declaration copy, registry entry or session resource request, and invokes no start, write, finish, quote or vector callback. Inconsistent or unsupported forms return `Unsupported`; missing evidence returns `EvidenceUnavailable`; accounting or operational refusal returns its original stop. Failure leaves the declaration with the caller. The admitted handle may be lent directly in the algorithm sequence of naming's public `Support::prepare` (`sig:composition:declared-names-declarations`); a raw `ByteAlgorithm` implementation cannot bypass admission (`sig:adapters:custom-hash`), (`dec:adapters:admission-check`), (`dec:composition:naming-support`), (`dec:execution:account-shared-borrow`).

**Caveat (Consuming result classes)** · `cav:adapters:hash-guide-consuming-results` `HashStartFailure` retains a partial session and its original reservations; `HashFinishFailure` retains the consumed session and its closing authority; `HashSession::close` returns `Self` on pending or failed settlement. `ErasedHashFailure` retains the boxed run when one exists or the unboxed `HashClosingOwner` after a pre-box start failure, so an allocation refusal does not require another allocation to preserve acquired reservations. A successful `OwnedDigest<'account>` retains the original borrowed reservation or closing lease independently of the shorter lane loan. An account-lifetime-free digest is available only from an owned-backed lane selected before acquisition and carries its original `OwnedClosingLease`. On a borrowed-only lane `finish_owned` makes the `OwnerRequired` preflight before digest admission and returns `HashFinishFailure` with its session unchanged, no stop and `owner_required()` true, which its caller reports as `Unsupported` (`dec:execution:account-owned-closing`). A failure accessor borrows the cause from the retained owner, so no error borrows a simultaneously moved owner. The owned form awaits implementation qualification, not a further choice of result meaning. Unresolved: compile, runtime and applicable Miri evidence for the retained hash owners and the owned promotion provider. Settles with (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`). (`sig:execution:account-retained-return-interface`), (`dec:execution:account-retained-binding`), (`dec:execution:account-retained-finish`), (`sig:adapters:operation-state`).

**Algorithm (Erasure dispatch)** · `alg:adapters:hash-guide-erasure` Implement `ErasedHashEntry` for a record only when initialization, logical write, consuming finish, close, error mapping and the complete logical roster are admitted. At serial start, inspect the selected admission, quote, reserve the wrapper and state roles with their closing holds, and only then construct typed state and its box; an unevidenced entry refuses before backend start. A selected atomic call supplies a work-only cost and its whole ordered resource roster, with request dimensions zero in the call cost. `admit_atomic` reserves the package, `prepare` commits all logical requests before physical backing, `enter` spends the call charge after required backing succeeds, and `returned` records the actual return; no allocator hook selects another charge. A returned backing failure preserves acquired entries and their closing authority. Before a successful finish constructs `OwnedDigest`, admit exactly the declared digest capacity and separate copy trace. A returned host failure or width mismatch publishes no digest; consuming finish cannot be repeated. `finish` and `close` take the typed state and hold once, while an ended action retains its state and permits only reserved settlement. Close follows the declared checkpoints; early physical release does not move them, and a pending release retains its owner. The erasure object chooses no document reading and performs no second support lookup (`dec:execution:account-atomic-workspace`), (`def:adapters:atomic-workspace`), (`alg:adapters:closing`), (`dec:adapters:hash-resources`).

**Caveat (Supplier quote evidence)** · `cav:adapters:hash-guide-quote` The quote callback shape alone admits no arbitrary function pointer. A supplier identifies its selected cost admission, checked logical operands, admitted quote trace, finite-work warrant, complete logical resource roster, failure mapping and closing authority. An atomic quote declares the whole roster before backing; an incremental quote uses its scoped permits. A source or sink supplier quote also pays its prescribed 32 W dispatch, while this hash quote uses its declared admission and the common primitive charges. Without supplier evidence the known entry is `HashCosts::Unevidenced` and refuses before backend start; an attempted overrun is `AdapterContractViolation`, not caller exhaustion (`alg:adapters:call`), (`def:adapters:record`), (`dec:execution:account-understated-costs`). Unresolved: each supplied implementation's quote, allocation and close evidence. Settles with (`open:adapters:supplier-evidence`).

**Decision (Identifier lookup)** · `dec:adapters:hash-guide-lookup` Naming support holds immutable `AdmittedHashAlgorithm` handles and resolves the requested algorithm identifier before starting a hash session. It charges lookup and returns `Unsupported` for an unknown identifier; the hash adapter holds no second identifier table. A selected handle retains its identifier, declared width and cost edition, and `start` checks its admitted record before backend construction. Hash algorithms do not enter the admitted registry, whose role-specific entries are predicates, prefix grammars, complete-slice memberships, host sources and observation sinks (`dec:composition:naming-support`), (`dec:adapters:hash-entry`), (`dec:adapters:registry-boundary`), (`dec:adapters:resolve`).

**Algorithm (Support and evidence trace)** · `alg:adapters:hash-guide-lookup-trace` Naming preparation validates procedure, algorithm and profile entries in explicit declaration order and searches preceding entries for duplicates. Resolution searches procedures, then the selected algorithm, then its required profile, using the default ordered linear lookup: for a hit at index `j`, `j + 1` natural length comparisons and indexed accesses, equality traces for entries zero through `j`, and `j` index additions; a miss over `n` entries uses `n + 1` length comparisons and `n` accesses, equality traces and additions. Identifier equality compares exact lengths first, then equal-length octets in fully admitted blocks of at most 1,024 positions, at two reads and one scalar comparison per position through the block of first inequality. After a hit, inspect semantic domain, selected cost identity, supported operation, quote, finite work, resource roster, close contract and evidence class in that order, stopping at the first missing or incompatible tag. Preparation visits supplied operation keys in list order: for each key, search the allowed role/action keys in unsigned-octet lexicographic order using default lookup and length-first exact-octet equality, then compare with its predecessor by the prescribed octet-order trace without an edition comparison. Duplicate, unknown or non-increasing keys fail at that key. Hash selection checks `hash/start`, `hash/write`, `hash/finish`, `hash/quote`, `hash/close` in that order, then declared lengths, including output width. Resource and operation declarations are visited in roster order with the design's structural visit and exact-natural comparison per declared length or bound. All steps are serial with admission before use; a physical index does not change this trace. The adapter does not repeat naming's identifier search (`dec:composition:naming-logical-lookups`), (`dec:composition:naming-key-equality`), (`dec:execution:account-logical-lookup`), (`dec:adapters:admission-check`).

**Argument (Known consumers)** · `arg:adapters:hash-guide-consumers` `AdmittedHashAlgorithm` is the algorithm entry retained by the naming support table; a resolved reading starts its own erased accounted session from that handle. The document emission/read-back and sealed-storage callers use the same handle for fresh passes, with their own byte readings and retained backing (`dec:adapters:hash-entry`), (`dec:composition:naming-support`), (`sig:composition:declared-names-reading`), (`dec:composition:foundation-fresh-hash-passes`). The independent `pn_hash::{ByteAlgorithm, ByteHashState}` traits supply associated start, write and consuming finish methods; this adapter's own records in `hashing.rs` and `test_support/hash_admission.rs` bind those associated functions to `HashCalls`, and each record keeps its own close and error mapping. No separate bridge module is added, so no second lookup, quote, block split, width check or close operation exists (`sig:composition:hash-guide-byte-algorithm`), (`alg:composition:hash-guide-bridge`), (`req:composition:hash-guide-document`). Concrete retention and transfer of whole subjects remain with naming integration (`open:composition:naming-integration`); they do not alter this hash handle.

**Definition (Supplied test algorithm)** · `def:adapters:hash-guide-test-algorithm` The admitted test hasher that the Names design assigns to this adapter (`verif:composition:naming-algorithm-vectors`) is 64-bit FNV-1a under identifier `org.example.test.fnv1a64` with declared output length 8. Its state starts at the offset basis `0xcbf29ce484222325`; each input byte is combined by exclusive or and the state is then multiplied by the prime `0x100000001b3` modulo 2^64; finish returns the state in big-endian byte order. The identifier lies in the reserved `example.org` domain, so it cannot collide with a supplied or consumer production algorithm and is visibly test-only (`inv:compatibility:each-library-identifier-keeps-one-meaning`). Its test-only vectors, each given as its eight digest bytes in hexadecimal, are: the empty input, `cbf29ce484222325`; the one-byte input `a`, `af63dc4c8601ec8c`; and the six-byte input `foobar`, `85944171f73967e8`. These values equal the FNV-1a 64-bit test vectors published with the FNV specification (IETF draft-eastlake-fnv-00, Appendix: Test Vectors), which is their independent source; the empty input's value is the offset basis itself. Its admission is `HashCosts::Supplied` with admitted fixed per-call quotes and no algorithm-owned allocation; the wrapper and digest roles still carry their logical requests, and its wrong-width neighbour is the same calls under a record declaring output length 9. It is crate-visible in `packages/document/src/test_support/hash_admission.rs`; the byte-protocol bridge of (`alg:composition:hash-guide-bridge`) adapts it to `ByteAlgorithm` instead of writing another, and its literal vector rows reside in the shared fixture crate, where (`req:composition:hash-guide-fixture`) places that record (`rule:composition:hash-test-vectors`), (`rule:testing:independent-expectations`).

## Identity and behavior · `sec:adapters:hash-guide-behavior`

**Argument (Input and output meaning)** · `arg:adapters:hash-guide-meaning` The adapter accepts the caller's prescribed logical byte writes in order and does not parse a document, choose a naming reading, project a value or encode a reference. Equal complete bytes give the same digest across requested write partitions, although distinct requested writes pay distinct dispatches; fragmenting one requested write at the host boundary changes neither its logical block trace nor its charge. The algorithm identifier selects the function and width, while its cost-admission edition selects only the account. A successful consuming finish checks `AsRef<[u8]>::len()` against the declared output length before releasing the digest (`rule:composition:minimal-hashing-contract`), (`dec:adapters:hash-wrapper`), (`alg:adapters:blake3-write`).

**Decision (Refusal classes)** · `dec:adapters:hash-guide-refusals` Unknown support returns `Unsupported` before backend start; a known entry with missing required admission returns `EvidenceUnavailable`. An unfundable valid quote is `Exhausted`; a detected supplier overrun is `AdapterContractViolation`; returned backing failure is `HostResourceFailure`. A reached finite action bound is `ActionEnded`, retaining partial state and closing authority, never a completed digest or exhaustion. Cancellation and a backend operational failure retain their distinct causes. A prescribed serial action uses the first account-wide cause and stops its successors. Exhaustion, including exhaustion while determining a discardable judgment's prescribed account, and explicit cancellation of the combined operation latch the account-wide stop. A finite-action ending, returned host failure or demonstrated supplier violation in discardable work is retained in its lane; once the judgment's result is discarded and its prescribed account can be determined and settled it is a diagnostic beside the result, and it becomes the account-wide stop only when a required answer value or required settlement cannot be obtained. Unresolved: the action-local stop binding and account-only settlement for discardable work. Settles with (`open:execution:account-speculative-capability`). (`dec:adapters:resolve`), (`dec:adapters:failure`), (`dec:execution:account-started-failure`).

## Implementation recipe · `sec:adapters:hash-guide-recipe`

**Implementation remark (Files and constructors)** · `impl:adapters:hash-guide-files` `packages/document/src/adapters/hashing.rs` owns the session, public declaration carriers and borrowing admission constructor, erased handle, BLAKE3 record and inline `#[cfg(test)]` controls (`tab:testing:reference-patterns`). Its BLAKE3 record is `pub(crate) const BLAKE3_EDITION_ZERO: HashAdmission<pn_hash::Blake3State, [u8; 32], core::convert::Infallible>` with identifier `io.github.siedelweber.pntransport.blake332`, `cost_edition` 0, `output_len` 32, `HashCosts::Blake3EditionZero` and `operations` `["hash/close", "hash/finish", "hash/quote", "hash/start", "hash/write"]`, the five required keys in unsigned-octet order. The non-capturing calls use `Blake3Algorithm::start`, `Blake3State::write` and consuming `Blake3State::finish`; `close` drops state within its admitted release and `failure` matches the uninhabited error. The record and controls select the non-default `pn-document` feature `blake3`, which selects `hash-protocol` and forwards `pn-hash/blake3`. The generic session, supplied route and test algorithm compile under `hash-protocol` alone. The code uses one bridge from `ByteAlgorithm` into the declared calls and adds no digest-width-derived cost admission (`alg:composition:hash-guide-bridge`), (`dec:composition:naming-blake3-feature`), (`sig:adapters:custom-hash`).

**Algorithm (Start)** · `alg:adapters:hash-guide-start` Naming resolves the algorithm by its prescribed support lookup before this call. Check the selected admission's eight tags, identities, supported operation and resource declarations through (`dec:adapters:admission-check`); a known incomplete entry returns `EvidenceUnavailable`. Quote from checked logical operands and admit its finite trace. Reserve the complete logical roster of (`def:adapters:hash-guide-roster`) and its closing holds before backing or backend construction; an atomic initialization uses the whole-roster `admit_atomic`, `prepare`, `enter` and `returned` sequence. Admit BLAKE3's 64 base W initialization and common administration before the backend call. A failed admission starts no backend. A returned host failure retains the started charge and acquired resources for prepaid settlement, classified by the calling serial account or child lane (`dec:execution:account-atomic-workspace`), (`dec:adapters:permit-ownership`), (`def:execution:account-blake3-formula`).

**Algorithm (Write)** · `alg:adapters:hash-guide-write` One requested logical write is admitted in blocks of at most 1,024 octets; host fragments do not create another write or block. Its first block includes 64 base W dispatch, every block includes 8 W per octet and its own common administration, and an explicit empty write admits dispatch once. Before each block, quote exact aggregate-total and tree growth, reserve full replacement capacities when `h` or `w(n)` increases, enlarge closing holds at the prescribed checkpoint, admit the block, then call the backend. On success advance the exact consumed total. A selected cancellation check occurs only at a logical block boundary, with one charged 4 W event; a true result records `Cancelled`, which latches the account-wide stop, and the session retains its paid prefix, exact total, partial state and roster for reserved settlement without a digest. A refusal or returned failure prevents later productive steps in this serial session. In an enclosing discardable judgment the prescribed charge is still owed; exhaustion there latches the account-wide stop, while a returned host failure or finite-action ending follows the action-local classification of (`dec:execution:account-started-failure`). The per-block library bound is at most 1,024 input octets, `h + 1` carries and finite exact-natural operands (`alg:adapters:blake3-write`), (`dec:adapters:hash-resources`), (`dec:adapters:operation-order`), (`dec:adapters:failure`).

**Algorithm (Finish)** · `alg:adapters:hash-guide-finish` For exact consumed total `n`, compute `h = ceil(log2(max(1, ceil(n / 1024))))` with widening naturals, reserve the 128-logical-byte scratch record and exactly `d` resident digest octets, then admit `512 + 64*h` base W and one common administration before finalization. Admit any separate transfer and copy trace; backend reads already covered by the formula are not charged twice. The final reduction visits at most `h + 1` chaining values. Move the state into consuming finish once; a returned width mismatch is `AdapterContractViolation` without a digest. A stopped or ended session performs no productive finish and retains its exact cause, partial state and settlement owner. Its closing checkpoints spend only reserved work, and a pending or failed release cannot be reported as a successful close. Once the prescribed result bytes are fixed, their owner hands them over without an enclosing completion or final total claim; the enclosing outcome and total wait for required settlement (`alg:adapters:blake3-finish`), (`dec:adapters:hash-resources`), (`alg:adapters:closing`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Algorithm (Supplied route)** · `alg:adapters:hash-guide-supplied` A supplied algorithm declares its own identifier, immutable width and independent vectors, plus a selected cost identity and finite initialization, logical-block write, exact-total/state-shape finish, quote and close contracts. `admit_supplied` uses the caller's selected lane and the admission-check trace of (`alg:adapters:hash-guide-lookup-trace`), without executing any callback. An atomic call declares its whole ordered resource roster and work-only cost before backing; an incremental call uses that selected lane's scoped permits. A supplier's declared finite-cost admission is its warrant for covered interior work, while the library separately qualifies wrapper work and result validation. A detected overrun is `AdapterContractViolation`; a synchronous call without a returned signal retains its charged invocation and workspace, without a fabricated result or proof of nontermination. No second production algorithm enters `pn-hash` for the test case (`sig:adapters:custom-hash`), (`def:execution:account-supplied-action`), (`def:adapters:atomic-workspace`), (`dec:execution:account-atomic-workspace`).

## Accounting and lifetime · `sec:adapters:hash-guide-accounting`

**Argument (One account and stop)** · `arg:adapters:hash-guide-accounting` A serial root selects its root lane and passes `&Lane<'_>` through the session; a declared fork passes its selected child or continuation lane from the same account, with no copied allowance. Quote arithmetic, counter backing, logical resource requests, work and close holds follow the selected admission and prescribed order. A serial refusal latches the first account-wide cause, and the driver checks it independently of callback success. In discardable work the prescribed actions are charged whether an implementation carries them out, skips them or abandons them; a finite-action ending, host failure or supplier violation there is retained in its lane and is a diagnostic beside the result unless it prevents a required answer value or the determination or settlement of the prescribed account, in which case it is promoted to the account-wide stop. Exhaustion, supplier violation, cancellation, host failure and `ActionEnded` remain distinct, with settlement failure separately retained (`dec:execution:account-shared-borrow`), (`dec:adapters:operation-order`), (`dec:adapters:permit-ownership`), (`dec:execution:account-speculative-accounting`), (`dec:execution:account-started-failure`).

**Argument (Close and drop)** · `arg:adapters:hash-guide-close` `close(self)` uses only reserved settlement and performs no write or finish. Transient reservations close once in reverse acquisition order after final productive use and before session completion; each checkpoint records actual release and then unused credit. A retained digest transfers its original obligation to the requesting owner's final close sequence after productive joins, ordered by reservation occurrence. A reservation crossing a fork transfers at join to the receiving continuation; neither physical drop nor early release advances a frozen parent or completed child. Late or failed release returns the same owner with its separate settlement cause; `ClosingLease::try_close` and `OwnedClosingLease::close` return their actual lease on a pending checkpoint or failed settlement. `Drop` may perform only the admitted local finite path and cannot forge a completed result. Unresolved: compile, runtime and applicable Miri evidence for the borrowed or owned retained digest and its closing driver. Settles with (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`). (`alg:adapters:closing`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-owned-closing`), (`dec:execution:account-retained-finish`).

**Caveat (No detached work)** · `cav:adapters:hash-guide-suspension` These synchronous hash callbacks finish before return, borrow no input afterward and have no poll or wake operation. A write's interruption point is between logical blocks, never within an opaque atomic backend call. A backend that starts detached work cannot serve this session: no detached productive work outlives the session owner, and a call that has not returned supplies no completion (`cav:adapters:suspension`), (`def:adapters:execution-forms`), (`def:execution:account-supplied-action`).

## Controls and verification · `sec:adapters:hash-guide-controls`

**Table (Trace and assertion sites)** · `tab:adapters:hash-guide-trace` The table identifies ordinary branch checks, not newly adopted invariants; no debug assertion is prescribed without an adopted `inv` label (`rule:practice:assertion-labels`).

|Region|Ground and code check|Valid neighbour and deliberate broken control|
|------|---------------------|---------------------------------------------|
|Admission resolution|(`dec:composition:naming-logical-lookups`), (`dec:adapters:admission-check`); charge the ordered support search, exact identifier equality, eight evidence tags and resource checks before backend construction.|Equal declarations under different physical table layouts have the same charge and refusal prefix; a known missing admission records zero backend starts and `EvidenceUnavailable`.|
|Block dispatch|(`alg:adapters:blake3-write`); in `HashSession::write`, inspect the account latch and completed admission before each callback.|Exact funded block calls once; one-short work or injected refusal calls no backend block at that ordinal.|
|Cancellation|(`dec:adapters:failure`); in `HashSession::write`, admit the scheduled event and call `is_cancelled` only between blocks.|A `Cancellation` reporting false completes every block; one reporting true after the first block calls no second block and returns no digest.|
|Width and finish|(`dec:adapters:hash-wrapper`); in `HashSession::finish`, check output length after the single consuming call.|Correct 32-byte result returns; a test backend returning a declared-length mismatch yields `AdapterContractViolation`.|
|Close ownership|(`alg:adapters:closing`); settle the finite transient roster in reverse acquisition checkpoint order, with retained obligations transferred to the receiving owner.|Explicit close and drop use the same prescribed checkpoints; failed release retains its owner, while neither path performs finish.|

**Table (Minimal path to case)** · `tab:adapters:hash-guide-cases` Expected digest bytes come from independently published BLAKE3 and supplied-algorithm vectors, never from a digest computed by the product under test (`rule:testing:independent-expectations`), (`verif:adapters:hash`).

|Case and changed path|Input and expected identity|Support and observed boundary|
|---------------------|---------------------------|-----------------------------|
|Ordinary vectors; `packages/hash/tests/ordinary_vectors.rs`|The present empty, 1-byte, 2,048-byte and 2,049-byte rows use input byte `i mod 251` and literal ordinary BLAKE3 output from upstream `test_vectors.json` at revision `282d06646f0f47d90091e3413d0be2ba5bee3b1e`. The required 1,024-byte and 1,025-byte rows from that same source have first-32-byte literals `42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7` and `d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444`, respectively, under `io.github.siedelweber.pntransport.blake332`.|The present assertions establish four digest rows only; the two boundary literals and admitted controls require code before they supply evidence of their cases.|
|Block refusal; inline tests in `packages/document/src/adapters/hashing.rs`|Two logical blocks with the second block's work one short; no digest.|Owner-local `Site`/`Event` and `AccountProbe` record the exact refused ordinal, no second backend call and one prepaid close.|
|Cancellation; inline tests in `packages/document/src/adapters/hashing.rs`|1,025 bytes with a `Cancellation` that reports true after the first block; no digest.|Recorder shows one paid prefix, one charged cancellation event, no finish and one close; no partial name is returned.|
|Distinct length; inline tests in `packages/document/src/adapters/hashing.rs`|The supplied test algorithm of (`def:adapters:hash-guide-test-algorithm`) with its 8-byte result and published vectors for the empty input, `a` and `foobar`; the neighbour record declaring length 9 over the same calls.|Callback recorder proves width checking and no production second algorithm.|
|Erased handle; inline tests in `packages/document/src/adapters/hashing.rs`|One table holds the BLAKE3 32-byte entry and the admitted 8-byte test entry; each handle starts a fresh session and returns its own literal vector.|Recorder distinguishes the two admission identities, charges the wrapper and digest roles and the output copy with no request for the box's physical backing, and proves no width or backend substitution.|
|Public supplier admission; a separate consumer crate|A consumer under `hash-protocol` supplies its typed declaration and finite warrant without `blake3`, obtains a validated borrowing handle and lends it to naming support.|The constructor records the eight tags, ordered operation-list checks, required hash keys and declared lengths without a hash callback or extra session request; a missing warrant returns `EvidenceUnavailable` before start.|
|Typed and erased parity; inline tests in `packages/document/src/adapters/hashing.rs`|The same selected declaration and logical write sequence use a typed session and an erased session.|Both traces reserve one 128-logical-byte wrapper role and the same remaining roster; erasure adds no logical request (`verif:adapters:hash`).|
|Missing or understated admission; inline tests in `packages/document/src/adapters/hashing.rs`|Recognized implementation with `HashCosts::Unevidenced`, then ample caller credit with an understated request.|Missing evidence refuses before start; understated cost becomes `AdapterContractViolation`, not `Exhausted`.|
|Host and limits; inline tests in `packages/document/src/adapters/hashing.rs`|Same finite trace at default, zero, exact, one-short and unbounded allowance; injected allocation failure.|`AllocationPlan` targets an actual admitted request; returned host failure remains distinct, and snapshots show spent, held and close state.|
|Equal question; inline tests in `packages/document/src/adapters/hashing.rs`|One requested logical write and selected admission, with varied host fragments, physical backing and table layout.|The account probe compares logical block and resource requests, complete charges and serial refusal prefix; a separate two-write input pays two dispatches (`verif:adapters:hash`).|
|Finite ending; inline tests in `packages/document/src/adapters/hashing.rs`|A controlled action reaches its finite bound with retained partial input and a pending owner.|`ActionEnded` is neither exhaustion nor completed digest; later calls do not advance or repeat settlement (`def:execution:account-action-ending`).|

**Requirement (Support contract)** · `req:adapters:hash-guide-support` The document package's `test-support` feature must expose owner-local `Site`, `Event`, `Trace`, `SetupFailure`, `Inspection` and an adapter-call recorder at owner `pn-document`, operation `hash` and points `start`, `write-block`, `finish` and `close`, following (`sec:testing:shared-interface`). The allocated leaf is `packages/document/src/test_support/hash_admission.rs`; the package integration writer alone declares it from shared `src/test_support/mod.rs`, under `hash-protocol`, and `src/lib.rs`. The leaf also holds the supplied test algorithm of (`def:adapters:hash-guide-test-algorithm`) and its admission record as crate-visible items. The codec `AccountProbe` and `AllocationPlan` inspect the real common account through the recorder interface the Accounting design fixes, and `AccountProbe::events` returns a fallibly copied event list, so a copy failure is a `SetupFailure` and never an empty trace (`sig:execution:account-recorder-interface`). The wrapper reservation, whose backing includes the erased run's box, and the owned digest storage are allocations owned by `pn-document`, so their admission and injected host faults use the caller-owned allocation sites of (`dec:execution:account-external-sites`) at points `start` and `finish`. The callable binding is (`sig:execution:allowance-guide-external-allocation`) under (`dec:execution:account-external-sites`). Preallocate trace storage before the measured call; overflow fails the evidence case rather than silently dropping events (`def:testing:shared-events`), (`sig:testing:shared-account`), (`cav:testing:shared-account-unresolved`).

**Verification (Commands and evidence)** · `verif:adapters:hash-guide-checks` After the accepted account and selected package features exist, run from the repository root `cargo +nightly test -p pn-hash --no-default-features --features blake3 --test ordinary_vectors --offline --locked --profile gate`; the target is compiled only under `blake3`, so a selection without it runs no row and proves nothing. Run the focused document controls with `cargo +nightly test -p pn-document --no-default-features --features hash-protocol,test-support --lib --offline --locked --profile gate` and the same argv with `--release` in place of `--profile gate`, then repeat with `blake3,test-support` to exercise the supplied BLAKE3 record and erased handle. The Document gate and release rows of (`tab:testing:shared-support-commands`) retain the independent `naming` selection. No command is reported as run by this guide. A separate source admission must inspect BLAKE3 initialization, enabled backend dispatch, compression, tree carries, final reduction, aggregate-length representation, allocation and last-owner disposal. Finite tests, a recording allocator and passing vectors do not establish that inspection (`crit:adapters:readiness`), (`dec:adapters:blake3-evidence`), (`cav:practice:mock-evidence`).

## Integration requests · `sec:adapters:hash-guide-integration`

**Caveat (Output dispatch join)** · `cav:adapters:hash-guide-output-dispatch` Publication and observation use an admitted output session in prescribed serial effect order. Each logical begin, append, explicit flush, finish and close pays the 32 W dispatch fixed by (`dec:adapters:output-session`), with flush only where its requesting operation prescribes it; a successful session finish does not state the enclosing account outcome or total. The source and observation adapter guide renders that session; the hash session consumes none of its operations and adds no output dispatch.

**Requirement (Document package owner)** · `req:adapters:hash-guide-document` `packages/document/src/adapters/hashing.rs` is declared as `#[cfg(feature = "hash-protocol")] pub mod hashing;` in the package's single public `adapters` parent, inline in `src/lib.rs` or as `src/adapters/mod.rs`, which is not itself gated on `hash-protocol` because other adapters share it. Until a production caller routes through the session, its crate-local items are used only by tests and the support leaf while the workspace denies unused code, so the `hashing` declaration carries `#[cfg_attr(not(test), allow(dead_code, reason = "admitted hash session awaiting its first production caller"))]`, removed together with that first caller. `packages/document/src/lib.rs` declares `#[cfg(feature = "test-support")] pub mod test_support;`. In `packages/document/Cargo.toml`, `hash-protocol = ["dep:pn-hash"]` and `naming = ["hash-protocol"]` retain the lists asserted by `packages/interchange/tests/public.rs`; non-default `blake3 = ["hash-protocol", "pn-hash/blake3"]` gates `BLAKE3_EDITION_ZERO` and its controls. The non-default `test-support` selection exposes the owner-local support root, and the `pn-cbor-serde` dependency selects `serde`, `value` and `alloc` for the common account. A separate consumer crate can select `hash-protocol`, construct a typed `HashAdmission`, call `admit_supplied` with its root lane and lend the resulting handle to naming support without selecting `blake3`. The publication paths, including `src/publication/storage/stream_seal.rs`, route start, logical writes, finish and close through the admitted handle and session once (`impl:composition:naming-procedure-change`) moves their call sites; their output sessions follow the serial effect order of (`cav:adapters:hash-guide-output-dispatch`). The shared support root, tests and README have one package owner; a README example uses compilable code (`sig:adapters:custom-hash`), (`dec:adapters:owners`), (`dec:composition:naming-blake3-feature`), (`rule:testing:shared-file-owner`).

**Requirement (Hash package owner)** · `req:adapters:hash-guide-hash` `packages/hash/tests/ordinary_vectors.rs` contains independently sourced empty, 1-byte, 1,024-byte, 1,025-byte, 2,048-byte and 2,049-byte ordinary BLAKE3 rows and checks whole versus 1,024-byte-partitioned agreement against each literal. `packages/hash/src/lib.rs`, `src/backend.rs`, `src/std_adapter.rs`, manifest exports and the public byte traits belong to the independent algorithm protocol, with no second production algorithm added for the generic-width test (`verif:adapters:hash`), (`impl:composition:naming-algorithm-change`), (`req:composition:hash-guide-package`).

**Requirement (Repository integration)** · `req:adapters:hash-guide-repository` The root manifest and lock carry only dependencies selected by package manifests. The testing index names the inline unit tests in `packages/document/src/adapters/hashing.rs` and the support leaf `packages/document/src/test_support/hash_admission.rs`, with their features and real support sites; the verification entry selects those tests only where the implementation exists. The repository status separates this guide's accepted label and commit from code and qualification evidence, and the completion record retains the deferred test of (`cav:adapters:hash-guide-backlog`). An index entry requires its real source and selection (`rule:testing:test-file-index`), (`rule:practice:development-order`).

## Compatibility and open conditions · `sec:adapters:hash-guide-open`

**Argument (Compatibility)** · `arg:adapters:hash-guide-compatibility` `pn-hash::Hasher` and the 32-byte reference route retain limited legacy semantics. The admitted caller route uses the same ordinary BLAKE3 bytes, with separate account and stop behavior; it assigns no name procedure, CBOR carrier or reference edition. Unknown name types remain unsupported. From the stable release a changed algorithm meaning requires a different identifier (`dec:composition:naming-migration`), (`rule:composition:unsupported-identifiers`), (`dec:adapters:hash-wrapper`), (`dec:transport:stable-identities`).

**Argument (Account join)** · `arg:adapters:hash-guide-account-join` Accounting fixes `Context`, `Lane`, exact `Count`, permits, logical reservations, atomic workspace, closing leases and failure payloads (`sec:execution:account-concrete-interface`). A serial root takes `&Lane<'_>` from `LaneAccount::root` or `OwnedAccount::root_lane`; nested and forked calls pass the selected lane within the same account. `Context` is the serial substrate and setup and observation surface. `Cancelled`, `Source`, `Storage` and `ActionEnded` retain distinct account causes; `Ambiguous` belongs to document selection. The adapter adds no second balance or substitute account (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`), (`dec:adapters:permit-ownership`), (`def:transport:foundation-checked-outcomes`).

**Argument (Algorithm join)** · `arg:adapters:hash-guide-algorithm-join` `pn_hash::{ByteAlgorithm, ByteHashState}` and `Blake3Algorithm` supply typed calls to `HashCalls` in `hashing.rs` and `test_support/hash_admission.rs`, with no second bridge module (`sig:composition:hash-guide-byte-algorithm`), (`sig:composition:hash-guide-blake3`), (`alg:composition:hash-guide-bridge`). The adapter owns admission, quotes, logical splits, width checks and close, while naming support retains erased handles and fresh reading passes. The non-default `blake3` feature selects the backend without making `hash-protocol` select it. The test algorithm implements the same byte traits in its owner-local support leaf. Unresolved: borrowed and owned whole-subject retention and transfer evidence for naming. Settles with (`open:composition:naming-integration`). (`dec:adapters:hash-entry`), (`dec:composition:naming-support`), (`dec:composition:naming-blake3-feature`).

**Open Question (Backend and supplier qualification)** · `open:adapters:hash-guide-evidence` Unresolved: qualification of the selected BLAKE3 backend and each supplied implementation from source/features, path inspection, justified costs, close and host-failure evidence, and independent vectors. Settles with (`open:adapters:backend-qualification`) and (`open:adapters:supplier-evidence`). An accepted design decision records qualification of the library-owned backend, while each supplier owns the warrant for its own admission. A fixed internal length domain or hidden variable allocation blocks readiness for that selected operation pending an accepted design decision; widening the wrapper count alone does not settle it (`crit:adapters:readiness`).

**Caveat (Further evidence)** · `cav:adapters:hash-guide-backlog` Randomized write partitions, including empty writes and splits one byte either side of each 1,024-byte boundary, are a deferred `pn-document` adapter test compared against literal digests and the block charge formula. It protects (`alg:adapters:blake3-write`) and partition independence under (`rule:composition:minimal-hashing-contract`) and can catch a duplicate dispatch, a lost remainder byte or a byte sequence different from the one charged. Four independent BLAKE3 rows and the direct byte-protocol controls are present; the admitted-session refusal, cancellation and two additional literal boundary rows remain requirements, so this deferred test does not stand in for them. The trigger is a splitter change, a newly enabled backend path or a failed focused control. The `pn-document` package owner owns the adapter property test with a recorded seed, and the `pn-hash` owner owns backend path evidence (`def:testing:deferred-test`), (`crit:adapters:readiness`).

**Verification (Examination boundary)** · `verif:adapters:hash-guide-examination` Examine this guide against the Adapters, Accounting and Names designs and accepted provider declarations. Record guide acceptance by label and commit id through repository publication roles; record implementation, backend qualification and selected test evidence separately. Guide acceptance establishes a build specification, not a passing backend (`rule:practice:commit-writer`), (`gate:practice:commit-publication`).
