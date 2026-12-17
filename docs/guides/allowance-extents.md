# Cumulative allowance and backed extents · `guide:execution:allowance-extents`

## Interface contract · `sec:execution:allowance-guide-interface`

**Decision (Contract status)** · `dec:execution:allowance-guide-contract-status` This guide specifies the account and extent change in `pn-cbor-serde`; it does not report that its code exists. The Accounting design fixes the common declarations in (`sec:execution:account-concrete-interface`), (`sig:execution:account-error-interface`), (`listing:execution:account-carrier-types`) and (`sig:cbor:account-extent-interface`), and the listings below transcribe them. Guide-owned renderings of fixed or delegated design contracts are settled by guide acceptance, without a separate policy adoption; only an unresolved semantic choice returns to its owning design. The policy-maker's acceptance role concerns policy and basis text, not routine Rust renderings (`def:practice:acceptance-roles`), (`dec:transport:component-guide-boundary`). The logical site binding is stated in (`sig:execution:allowance-guide-external-allocation`), fork and join order in (`dec:execution:account-lane-sequences`), codec primitive sequences in (`sec:execution:allowance-guide-sequences`), and plain owned and proof-bearing routes in (`sig:execution:allowance-guide-retained-returns`); sendable, ended-action and lane-aware diagnostic interfaces, the depth operand of settlement calls and owned-provider qualification remain unresolved under (`open:execution:allowance-guide-api`).

**Signature (Design-fixed selection)** · `sig:execution:allowance-guide-selection` In `pn_cbor_serde::account`, the design fixes the following public declarations; `Count`, `Context` and `Usage` are specified in the following design-fixed listings. The account is gated on either existing `serde` or `value` feature under (`dec:execution:account-concrete-interface`), and the repository entry builds each feature alone. Module availability does not convert an old caller by implication; the `serde`-gated slice bridge retains its separate conversion boundary (`dec:execution:allowance-guide-legacy-routes`). `begin` creates one root account and performs no parser, adapter, resolver or allocator request. `None` selects the running revision's finite `defaults_v0()` once for the root; its ceiling magnitudes may change at any revision. `Some(Bounded(c))` uses the supplied ceilings exactly, including zero, and `Some(Unbounded)` retains counting and semantic checks without library ceilings (`sig:execution:account-selection-interface`), (`def:execution:account-selection-meaning`), (`dec:execution:account-default-selection`).

**Listing (Fixed selection declarations)** · `listing:execution:allowance-guide-fixed-selection`

```rust
// pn_cbor_serde::account
pub use crate::count::Count;
pub enum Allowance {
    Bounded(Ceilings),
    Unbounded,
}
pub struct Ceilings {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub depth: Count,
}
pub fn begin(allowance: Option<Allowance>) -> Context;
```

**Signature (Natural and snapshot shapes)** · `sig:execution:allowance-guide-count-proposal` The following frozen public surface transcribes (`listing:execution:account-count-types`). Exact Count values use a private representation; normalized logical octet length and cost helpers quote data operations without exposing physical storage. `try_add` and `try_mul` return only a request-determined `HostResourceFailure` with `HostResourceCause::RequestLayout` when their exact result cannot be expressed by the host interface. `sub_known` is crate-private and returns directly under its proved order precondition. `Usage` stores the five cumulative or peak dimensions, holds, current depth, schedule edition and selection, without request-count or resident live/peak telemetry. Every public type implements Debug; Count and the account value payloads have the equality traits fixed by (`dec:execution:account-public-traits`), while only the designated value enums have Copy. `defaults_v0()` returns 67,108,864 W, 256 calls, 33,554,432 allocation-request bytes, 268,435,456 storage-reservation bytes and depth 4,096; these magnitudes may change at any revision under (`dec:execution:account-default-selection`), (`sig:execution:account-count-interface`), (`dec:execution:account-natural-costs`), (`def:execution:account-observations`).

**Listing (Count and usage declarations)** · `listing:execution:allowance-guide-count-proposal`

```rust
// pn_cbor_serde::account re-exports Count from the private count implementation.
pub struct Count { /* private exact natural representation */ }
impl Count {
    pub const fn zero() -> Self;
    pub const fn from_u64(value: u64) -> Self;
    pub fn from_be_bytes(bytes: &[u8]) -> Result<Self, CountInputFailure>;
    pub fn cmp_exact(&self, other: &Self) -> std::cmp::Ordering;
    pub fn logical_octet_count(&self) -> Self;
    pub fn comparison_cost(&self, other: &Self) -> Self;
    pub fn addition_cost(&self, other: &Self) -> Self;
    pub fn subtraction_cost(&self, other: &Self) -> Self;
    pub fn multiplication_cost(&self, other: &Self) -> Self;
    pub fn try_add(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub fn try_mul(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub(crate) fn sub_known(&self, other: &Self) -> Self;
    pub fn write_minimal_be<'a>(&self, out: &mut Vec<u8>,
        permit: &mut ReportPermit<'_, 'a>) -> Result<(), Stop<'a>>;
}
impl Clone for Count { fn clone(&self) -> Self; }
pub enum CountInputFailure { Empty, Nonminimal }
pub struct Counters {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub depth: Count,
}
pub struct Usage {
    pub spent_or_peak: Counters,
    pub held: Counters,
    pub current_depth: Count,
    pub schedule_edition: u32,
    pub selection: Selection,
}
pub enum Selection { DefaultsV0, ExplicitBounded, ExplicitUnbounded }
pub fn defaults_v0() -> Ceilings;
```

**Argument (Count boundary)** · `arg:execution:allowance-guide-count-boundary` `from_u64`, `Clone`, logical octet length and the quote helpers return directly; physical counter representation is absent from charge operands. `from_be_bytes` rejects empty and nonminimal forms; `write_minimal_be` uses a prepaid reporting permit. Data comparison, addition and subtraction quote `20*B(max(a,b))` W for normalized octet spans `a,b`, and multiplication quotes `40*B(a)*B(b)` W; account counter arithmetic itself is included in its serving action (`sig:execution:account-count-interface`), (`dec:execution:account-natural-costs`), (`def:execution:account-primitive-blocks`).

**Signature (Account capabilities)** · `sig:execution:allowance-guide-capability-proposal` The frozen listing transcribes (`listing:execution:account-capability-types`). A successful `admit` commits the full work charge and holds only unstarted non-work deltas; `start` spends those deltas once. `Context` is the serial substrate and setup/observation surface, while productive ports use the selected `&Lane<'_>`. Plain heap disposal belongs to creation and carries no closing lease. A lease holds only an actual external or semantic obligation; a report reservation covers quoted encoding and, when explicitly requested, one reserved delivery. Both quote their future work as a `HeldQuote`, which has no depth, because depth is a peak checked at productive admission and not credit. Fork setup is roster-priced, owned promotion constructs its local owner directly without a logical request, and the five account observations omit request counts and resident live/peak fields (`dec:execution:account-admission-spend`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-lane-sequences`), (`dec:execution:account-owned-closing`), (`dec:execution:account-report-permit`), (`dec:execution:account-hold-input`), (`def:execution:account-observations`).

**Listing (Account capability declarations)** · `listing:execution:allowance-guide-capability-proposal`

```rust
// pn_cbor_serde::account
pub struct Context { state: std::cell::RefCell<AccountState> }
pub struct PrimitiveCost {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub proposed_depth: Count,
}
pub struct HeldQuote {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
}
pub struct Permit<'a> { /* private account loan, identity, committed work and unstarted non-work hold */ }
pub struct ClosingLease<'a> { /* private account loan, identity and remaining hold */ }
pub struct ReportReservation<'a> { /* private account loan, identity and report hold */ }
pub struct ReportPermit<'r, 'a> { reservation: &'r mut ReportReservation<'a> }
pub struct Stop<'a> { account: &'a Context, slot: FailureSlot }
pub enum ReservationKind { Resident, Nonresident }
pub struct ReservationPermit<'a> { /* admitted request, capacity and close lease */ }
pub struct PendingReservation<'a> { /* started request awaiting backing outcome */ }
pub struct CustodyPermit<'a> { /* admitted content extent and close lease, no request */ }
pub struct RetainedReservation<'a> { /* identity, capacity, kind, state and optional real close lease */ }
pub struct ReleasePermit<'r, 'a> { reservation: &'r mut RetainedReservation<'a> }
pub struct LaneAccount { /* private owned Context and root issuance state */ }
pub struct Lane<'a> { /* private account loan, lane identity and optional owned backing */ }
pub struct LaneIdentity<'a> { /* private account loan and logical lane coordinate */ }
pub struct LaneRole { pub role: &'static str, pub occurrence: Count }
pub struct ForkPlan { pub children: Vec<LaneRole> }
pub struct Fork<'a> { /* frozen parent, admitted child roster and join reservation */ }
pub struct CompletedLane<'a> { /* unique completed delta and retained obligations */ }
pub struct ForkFailure<'a> { pub lane: Lane<'a>, pub reason: ForkFailureKind<'a> }
pub enum ForkPlanFailure { Empty, EmptyRole, DuplicateCoordinate }
pub enum ForkFailureKind<'a> { Outstanding, InvalidPlan(ForkPlanFailure), Stopped(Stop<'a>) }
pub struct JoinFailure<'a> {
    pub group: Fork<'a>,
    pub children: Vec<CompletedLane<'a>>,
    pub reason: JoinFailureKind<'a>,
}
pub enum JoinFailureKind<'a> { InvalidChildren, Stopped(Stop<'a>) }
pub struct AtomicResource {
    pub kind: ReservationKind,
    pub capacity: Count,
    pub close: HeldQuote,
    pub retained_result: bool,
}
pub struct AtomicPermit<'a> { /* full call/workspace hold and prepared state */ }
pub struct AtomicWorkspace<'a> { /* started requests, backing states and close leases */ }
pub struct AtomicCall<'w, 'a> { workspace: &'w mut AtomicWorkspace<'a> }
pub enum AtomicSignalFailure { OutOfRoster, Duplicate, InvalidState }
pub struct OwnedAccount { /* private local Rc owner; no public clone */ }
pub struct OwnedClosingLease { /* same owned ledger, obligation and remaining hold */ }
pub enum OwnedCloseError<'a> { OwnerRequired, Stopped(Stop<'a>) }
pub struct AccountReport {
    pub usage: Usage,
    pub failure: Option<OperationFailure>,
    pub close_failure: Option<OperationFailure>,
    pub report_failure: Option<OperationFailure>,
}
pub enum FailureClass {
    Exhausted, Malformed, Nonconforming, Unsupported, EvidenceUnavailable,
    AdapterContractViolation, HostResourceFailure, Source, Storage, Cancelled, ActionEnded,
}
impl Stop<'_> {
    pub fn class(&self) -> FailureClass;
    pub fn snapshot(&self) -> OperationFailure;
}
impl Context {
    pub fn selection(&self) -> Selection;
    pub fn snapshot(&self) -> Usage;
    pub fn failure(&self) -> Option<OperationFailure>;
    pub fn fail(&self, cause: OperationFailure) -> Stop<'_>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'_>, Stop<'_>>;
    pub fn hold_close(&self, phase: &'static str, cost: HeldQuote) -> Result<ClosingLease<'_>, Stop<'_>>;
    pub fn hold_report(&self, phase: &'static str, cost: HeldQuote) -> Result<ReportReservation<'_>, Stop<'_>>;
    pub fn reserve_resource(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: HeldQuote) -> Result<ReservationPermit<'_>, Stop<'_>>;
    pub fn admit_custody(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: HeldQuote) -> Result<CustodyPermit<'_>, Stop<'_>>;
    pub fn admit_atomic(&self, phase: &'static str, call: PrimitiveCost, workspace: Vec<AtomicResource>) -> Result<AtomicPermit<'_>, Stop<'_>>;
    pub fn into_owned(self) -> OwnedAccount;
    pub fn finish(self) -> AccountReport;
}
impl<'a> Permit<'a> {
    pub fn start(self) -> Result<(), Stop<'a>>;
}
impl<'a> ClosingLease<'a> {
    pub fn enlarge(&mut self, cost: HeldQuote) -> Result<(), Stop<'a>>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'a>>;
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a>;
    // Only after physical release and the prescribed checkpoint; retained owners use try_close.
    pub fn close(self) -> Result<(), Stop<'a>>;
}
impl<'a> ReportReservation<'a> {
    pub fn enlarge(&mut self, cost: HeldQuote) -> Result<(), Stop<'a>>;
    pub fn permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReportPermit<'r, 'a>, Stop<'a>>;
    pub fn release(self);
}
impl<'a> ReportPermit<'_, 'a> {
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a>;
}
impl<'a> ReservationPermit<'a> {
    pub fn start(self) -> Result<PendingReservation<'a>, Stop<'a>>;
}
impl<'a> PendingReservation<'a> {
    pub fn acquired(self) -> RetainedReservation<'a>;
    pub fn failed(self, cause: OperationFailure) -> Stop<'a>;
}
impl<'a> CustodyPermit<'a> {
    pub fn accept(self) -> Result<RetainedReservation<'a>, Stop<'a>>;
}
impl<'a> RetainedReservation<'a> {
    pub fn capacity(&self) -> &Count;
    pub fn belongs_to(&self, lane: &Lane<'_>) -> bool;
    pub fn release_permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReleasePermit<'r, 'a>, ReleasePermitFailure<'a>>;
}
impl<'r, 'a> ReleasePermit<'r, 'a> {
    pub fn succeeded(&mut self) -> Result<(), ReleaseSignalFailure>;
    pub fn failed(&mut self, cause: OperationFailure) -> Result<Stop<'a>, ReleaseSignalFailure>;
    pub fn complete_recorded(&mut self) -> Result<Option<Stop<'a>>, ReleaseSignalFailure>;
}
impl LaneAccount {
    pub fn new(context: Context) -> Self;
    pub fn root(&mut self) -> Option<Lane<'_>>;
    pub fn finish(self) -> AccountReport;
}
impl<'a> Lane<'a> {
    pub fn identity(&self) -> LaneIdentity<'a>;
    pub fn selection(&self) -> Selection;
    pub fn snapshot(&self) -> Usage;
    pub fn failure(&self) -> Option<OperationFailure>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'a>, Stop<'a>>;
    pub fn hold_close(&self, phase: &'static str, cost: HeldQuote) -> Result<ClosingLease<'a>, Stop<'a>>;
    pub fn hold_report(&self, phase: &'static str, cost: HeldQuote) -> Result<ReportReservation<'a>, Stop<'a>>;
    pub fn reserve_resource(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: HeldQuote) -> Result<ReservationPermit<'a>, Stop<'a>>;
    pub fn admit_custody(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: HeldQuote) -> Result<CustodyPermit<'a>, Stop<'a>>;
    pub fn admit_atomic(&self, phase: &'static str, call: PrimitiveCost, workspace: Vec<AtomicResource>) -> Result<AtomicPermit<'a>, Stop<'a>>;
    pub fn hold_owned_close(&self, phase: &'static str, cost: HeldQuote) -> Result<OwnedClosingLease, OwnedCloseError<'a>>;
    pub fn fail(&self, cause: OperationFailure) -> Stop<'a>;
    pub fn fork(self, phase: &'static str, plan: ForkPlan) -> Result<Fork<'a>, ForkFailure<'a>>;
    pub fn complete(self) -> Result<CompletedLane<'a>, Lane<'a>>;
}
impl<'a> LaneIdentity<'a> {
    pub fn matches(&self, lane: &Lane<'_>) -> bool;
    pub fn matches_account(&self, lane: &Lane<'_>) -> bool;
    pub fn stopped(&self) -> Option<Stop<'a>>;
    pub fn closing_failure(&self) -> Option<Stop<'a>>;
    pub fn reporting_failure(&self) -> Option<Stop<'a>>;
}
impl<'a> Fork<'a> {
    pub fn take_child(&mut self, index: usize) -> Option<Lane<'a>>;
    pub fn join(self, children: Vec<CompletedLane<'a>>) -> Result<Lane<'a>, JoinFailure<'a>>;
}
impl<'a> AtomicPermit<'a> {
    pub fn prepare(self) -> Result<AtomicWorkspace<'a>, Stop<'a>>;
}
impl<'a> AtomicWorkspace<'a> {
    pub fn acquired(&mut self, index: usize) -> Result<(), AtomicSignalFailure>;
    pub fn failed(&mut self, cause: OperationFailure) -> Stop<'a>;
    pub fn enter(&mut self) -> Result<AtomicCall<'_, 'a>, Stop<'a>>;
    pub fn reservation(&mut self, index: usize) -> Option<&mut RetainedReservation<'a>>;
    pub fn take_retained(&mut self, index: usize) -> Option<RetainedReservation<'a>>;
    pub fn finish(self) -> Result<(), AtomicWorkspace<'a>>;
}
impl<'a> AtomicCall<'_, 'a> {
    pub fn returned(self, failure: Option<OperationFailure>) -> Result<(), Stop<'a>>;
}
impl OwnedAccount {
    pub fn account(&self) -> &Context;
    pub fn retain_close<'a>(&self, lease: ClosingLease<'a>) -> Result<OwnedClosingLease, ClosingLease<'a>>;
    pub fn root_lane(&mut self) -> Option<Lane<'_>>;
    pub fn hold_close(&self, phase: &'static str, cost: HeldQuote) -> Result<OwnedClosingLease, Stop<'_>>;
    pub fn finish(self) -> Result<AccountReport, OwnedAccount>;
}
impl OwnedClosingLease {
    pub fn failure(&self) -> Option<Stop<'_>>;
    pub fn enlarge(&mut self, cost: HeldQuote) -> Result<(), Stop<'_>>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'_>>;
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'_>;
    pub fn close(self) -> Result<(), OwnedClosingLease>;
}
pub fn admit_resolver_call<'a>(account: &Lane<'a>, phase: &'static str) -> Result<Permit<'a>, Stop<'a>>;
pub fn admit_allocation<'a>(account: &Lane<'a>, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>>;
pub fn admit_storage_reservation<'a>(account: &Lane<'a>, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>>;
```

**Signature (Retained capability binding)** · `sig:execution:allowance-guide-retained-interface` The frozen additions transcribe (`listing:execution:account-retained-types`) for actual external or semantic closing obligations. A failed release-permit request has its distinct `ReleasePermitFailure` bookkeeping carrier; release signals record an outcome once and `complete_recorded` settles from that record. `try_finish` returns the owner while a real obligation or shared closing owner remains. Plain heap-only results have no close capability solely for disposal (`dec:execution:account-retained-finish`), (`dec:execution:account-value-disposal`).

**Listing (Retained capability declarations)** · `listing:execution:allowance-guide-retained-interface`

```rust
pub enum ReleaseSignalFailure { Duplicate, InvalidState }
pub enum ReleasePermitFailure<'a> { AlreadyCompleted, InProgress, NoObligation, Stopped(Stop<'a>) }
impl Context {
    pub fn stopped(&self) -> Option<Stop<'_>>;
    pub fn closing_failure(&self) -> Option<Stop<'_>>;
    pub fn reporting_failure(&self) -> Option<Stop<'_>>;
    pub fn try_finish(self) -> Result<AccountReport, Context>;
}
impl LaneAccount {
    pub fn stopped(&self) -> Option<Stop<'_>>;
    pub fn closing_failure(&self) -> Option<Stop<'_>>;
    pub fn reporting_failure(&self) -> Option<Stop<'_>>;
    pub fn try_finish(self) -> Result<AccountReport, LaneAccount>;
}
impl<'a> RetainedReservation<'a> {
    pub fn into_close(self) -> ClosingLease<'a>;
    pub fn into_owned(self) -> Result<OwnedClosingLease, RetainedReservation<'a>>;
    pub fn record_release(&mut self, failure: Option<OperationFailure>)
        -> Result<(), ReleaseSignalFailure>;
}
impl<'a> ClosingLease<'a> {
    pub fn failure(&self) -> Option<Stop<'a>>;
    pub fn into_owned(self) -> Result<OwnedClosingLease, ClosingLease<'a>>;
    pub fn try_close(self) -> Result<(), ClosingLease<'a>>;
    pub fn record_release(&mut self, failure: Option<OperationFailure>)
        -> Result<(), ReleaseSignalFailure>;
}
impl OwnedClosingLease {
    pub fn record_release(&mut self, failure: Option<OperationFailure>)
        -> Result<(), ReleaseSignalFailure>;
}
```

**Argument (Capability transitions)** · `arg:execution:allowance-guide-capability-transitions` Compute the action's complete scheduled price and non-work deltas before admission; the first failed dimension refuses without debit, while success commits full work immediately. Start spends its held non-work delta once, and abandonment refunds no committed work. Real close and report holds reserve their declared future traces. Every `enlarge` takes the increase, not a new total, before the transition that needs it; a refusal leaves the earlier quote usable. `ClosingLease::enlarge` and `OwnedClosingLease::enlarge` admit and refuse under the phase `close.enlarge`, and `ReportReservation::enlarge` under the phase given to its `hold_report`. After an allowance refusal, only earlier admitted closing and reporting remain under that account; another account retains its own work. `LaneIdentity::matches` tests account and coordinate, `matches_account` tests only account membership, and `RetainedReservation::belongs_to` tests its current settlement lane. Bound stop precedes `account-owner`, `account-lane`, `reservation-lane`, then `OwnerRequired` when applicable. Identity checks are nonallocating included preflights and change no charge (`dec:execution:account-admission-spend`), (`dec:execution:account-report-permit`), (`dec:execution:account-hold-input`), (`dec:execution:account-capability-identity`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Signature (Design-fixed failure classes)** · `sig:execution:allowance-guide-failure-fixed` The frozen listing transcribes (`listing:execution:account-error-types`). Immediate account calls borrow their cause through `Stop`; owned snapshots return directly. `HostResourceFailure` is restricted to deterministic `RequestLayout` and `IncompatibleBacking` refusals decided before an allocation attempt. A failed request for memory has no library outcome. Source and Storage remain failures returned under an admitted adapter's own contract; cancellation is separate from the independent operational stops (`sig:execution:account-error-interface`), (`dec:execution:account-host-allocation`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Listing (Complete failure declarations)** · `listing:execution:allowance-guide-failure-proposal`

```rust
// pn_cbor_serde::account; owned observation and final-transfer payloads.
pub enum OperationFailure {
    Exhausted(Exhaustion),
    Malformed(Location),
    Nonconforming(ConstraintFailure),
    Unsupported(UnsupportedContract),
    EvidenceUnavailable(EvidenceNeed),
    AdapterContractViolation(AdapterFailure),
    HostResourceFailure(HostResourceFailure),
    Source(SourceFailure),
    Storage(StorageFailure),
    Cancelled(Cancellation),
    ActionEnded(ActionEnd),
}
pub struct Exhaustion {
    pub schedule_edition: u32,
    pub origin: BoundedOrigin,
    pub dimension: Dimension,
    pub limit: Count,
    pub at_refusal: Usage,
    pub held_in_dimension: Count,
    pub attempted: Count,
    pub phase: &'static str,
    pub location: Option<Location>,
}
pub enum BoundedOrigin { DefaultsV0, Explicit }
pub enum Dimension { Work, ResolverCalls, AllocationRequestBytes, StorageReservationBytes, Depth }
pub struct Location { pub offset: Option<Count> }
pub struct ConstraintFailure { pub location: Location, pub contract: &'static str }
pub struct UnsupportedContract { pub identifier: &'static str }
pub struct EvidenceNeed { pub identifier: &'static str }
pub struct AdapterFailure { pub adapter: &'static str, pub phase: &'static str }
pub enum HostResourceCause { RequestLayout, IncompatibleBacking }
pub struct HostResourceFailure { pub cause: HostResourceCause, pub phase: &'static str, pub requested: Option<Count> }
pub struct SourceFailure { pub phase: &'static str }
pub struct StorageFailure { pub phase: &'static str }
pub struct Cancellation { pub phase: &'static str }
pub struct ActionId { /* prepared operation-local logical occurrence */ }
pub struct ActionEnd { pub phase: &'static str, pub action: ActionId, pub bound: Count }
```

**Argument (Failure ownership and carrier)** · `arg:execution:allowance-guide-failure-ownership` A refused admission captures the first failed dimension, original limit, refusal-time spent/peak and held values, full attempted delta or absolute depth, prepared phase and an available location. It debits nothing and keeps the first account-wide cause. The four independent operational stops are a request-determined refusal before allocation, a returned admitted-adapter failure, a demonstrated supplier violation and a finite `ActionEnded`; their scope follows the required-result dependency. Speculative diagnostics retain their prescribed charge without necessarily becoming the operation outcome; explicit cancellation has its own cause. The distinct edition-0 exhaustion carrier is encoded from report credit held before the refusal, or on a lane whose own allowance is still usable; neither replenishes the refused allowance (`dec:execution:account-started-failure`), (`def:execution:account-exhaustion-form`), (`dec:execution:account-report-permit`), (`dec:execution:account-carrier-reservation`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Signature (Exhaustion carrier entries)** · `sig:execution:allowance-guide-carrier` The listing transcribes (`listing:execution:account-carrier-types`), in `pn_cbor_serde::account` under the account's own feature gate. `encode_exhaustion` spends productive admissions of its lane, and `ReportReservation::encode_exhaustion` spends credit held before the refusal; both follow the same trace and write the same bytes. `exhaustion_encoding_quote` returns the whole quote of that trace and admits nothing; a reservation with less credit returns `InsufficientCredit` without a charge. `decode_exhaustion` borrows one complete input and returns its wire fields, never a local `Stop` that stands for the received refusal. The failure classes, identifiers and offsets follow (`dec:execution:account-carrier-entries`), the order and phases of the admissions (`alg:execution:account-carrier-trace`), and the reserved form (`dec:execution:account-carrier-reservation`).

**Listing (Exhaustion carrier declarations)** · `listing:execution:allowance-guide-carrier`

```rust
// pn_cbor_serde::account
pub enum ExhaustionQuoteFailure { FormatExtent }
pub enum ReservedEncodingFailure<'account> { InsufficientCredit, Stopped(Stop<'account>) }
pub struct ExhaustionView<'input> { /* private input and validated field spans */ }
pub fn exhaustion_encoding_quote(value: &Exhaustion) -> Result<HeldQuote, ExhaustionQuoteFailure>;
pub fn encode_exhaustion<'account>(
    lane: &Lane<'account>, value: &Exhaustion,
) -> Result<Vec<u8>, Stop<'account>>;
pub fn decode_exhaustion<'input, 'account>(
    lane: &Lane<'account>, input: &'input [u8],
) -> Result<ExhaustionView<'input>, Stop<'account>>;
impl<'account> ReportReservation<'account> {
    pub fn encode_exhaustion(&mut self, value: &Exhaustion) -> Result<Vec<u8>, ReservedEncodingFailure<'account>>;
}
impl<'input> ExhaustionView<'input> {
    pub fn encoded(&self) -> &'input [u8];
    pub fn schedule_edition(&self) -> u32;
    pub fn origin(&self) -> BoundedOrigin;
    pub fn dimension(&self) -> Dimension;
    pub fn limit(&self) -> &'input [u8];
    pub fn spent_or_peak(&self) -> [&'input [u8]; 5];
    pub fn held_in_dimension(&self) -> &'input [u8];
    pub fn attempted(&self) -> &'input [u8];
    pub fn phase(&self) -> &'input str;
}
```

**Signature (Checked extents and account hooks)** · `sig:cbor:allowance-guide-extent-proposal` The frozen public seam transcribes (`listing:cbor:account-extent-types`), including `PrefixMagnitude` and the located `compare_prefix` result. `ExtentCursor` binds an immutable input and validated start; `check_resident` and `check_container` return slice-bound backed extents. `check_prefix` latches malformed on a greater declared magnitude; `compare_prefix` instead returns an ordering for a caller that can continue checking candidates. `check_stream` compares already received content only at End. Each productive check takes the selected lane (`sig:cbor:account-extent-interface`), (`dec:cbor:account-prefix-comparison`), (`dec:execution:account-shared-borrow`).

**Listing (Extent declarations)** · `listing:cbor:allowance-guide-extent-proposal`

```rust
// pn_cbor_serde::extents, using account::{Lane, Count, Location, Stop}
pub struct PrefixMagnitude<'input> { /* borrowed Count or minimal unsigned big-endian bytes */ }
pub enum PrefixMagnitudeFailure { Empty, Nonminimal }
impl<'input> PrefixMagnitude<'input> {
    pub fn from_count(value: &'input Count) -> Self;
    pub fn from_minimal_be(bytes: &'input [u8]) -> Result<Self, PrefixMagnitudeFailure>;
}
pub struct ExtentCursor<'input> { /* private immutable input and start */ }
pub struct CheckedExtent<'input> { /* private cursor, exact magnitude and validated end */ }
pub enum ContainerKind { Array, Map }
pub enum StreamExtent { Incomplete, Backed }
impl<'input> ExtentCursor<'input> {
    pub fn new(input: &'input [u8], start: usize) -> Result<Self, Location>;
}
impl<'input> CheckedExtent<'input> {
    pub fn input(&self) -> &'input [u8];
    pub fn start(&self) -> usize;
    pub fn end(&self) -> usize;
    pub fn magnitude(&self) -> &Count;
}
pub fn check_resident<'input, 'a>(cursor: ExtentCursor<'input>, declared: &Count,
    account: &Lane<'a>) -> Result<CheckedExtent<'input>, Stop<'a>>;
pub fn check_container<'input, 'a>(cursor: ExtentCursor<'input>, declared: &Count,
    kind: ContainerKind, account: &Lane<'a>) -> Result<CheckedExtent<'input>, Stop<'a>>;
pub fn check_stream<'a>(received: &Count, end_of_input: bool, declared: &Count,
    account: &Lane<'a>) -> Result<StreamExtent, Stop<'a>>;
pub fn check_prefix<'a>(declared: &Count, available: &Count,
    account: &Lane<'a>) -> Result<(), Stop<'a>>;
pub fn compare_prefix<'a>(declared: PrefixMagnitude<'_>, available: PrefixMagnitude<'_>,
    account: &Lane<'a>) -> Result<std::cmp::Ordering, Stop<'a>>;
```

**Argument (Extent refusal precedence)** · `arg:cbor:allowance-guide-extent-precedence` Compare a resident claim with the actual remaining slice using exact subtraction; walk encountered container children iteratively before any claimed-count allocation. The decoder uses its necessary one-byte-per-child lower bound and grows only after completed children, without a separate full token walk. A completed check finding missing backing is malformed; an earlier allowance refusal stays exhaustion. A request whose exact layout cannot be expressed returns `HostResourceCause::RequestLayout` after its admitted action and before allocation. A physical memory-supply failure has no library result (`def:cbor:extent-refusal-precedence`), (`dec:cbor:account-full-backing`), (`dec:execution:account-host-allocation`).

**Signature (Account recorder)** · `sig:execution:allowance-guide-recorder-proposal` The existing `pn_cbor_serde::test_support` feature owns `AccountProbe::attach(context: &mut Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>`, `snapshot(&self) -> Result<Snapshot, SetupFailure>` and `events(&self) -> Result<Vec<Event>, SetupFailure>`. The probe retains safe recording storage, not a productive account loan; its snapshots are complete or report setup failure. It records logical admissions and starts, including caller-owned logical sites, without an allocation-fault plan (`sig:testing:design-account`), (`dec:testing:design-recorder-storage`), (`sig:execution:account-recorder-interface`).

**Listing (Recorder declarations)** · `listing:execution:allowance-guide-recorder-proposal`

```rust
// pn_cbor_serde::test_support; available only with test-support.
pub struct Site { pub owner: &'static str, pub operation: &'static str, pub point: &'static str }
pub struct Event { pub site: Site, pub ordinal: u64, pub kind: EventKind }
pub enum EventKind { AdmissionRequested, Admitted, ActionStarted, ActionCompleted,
    ActionFailed, HoldCreated, HoldSettled, HoldReleased, RefusalLatched,
    Poll, Wake, Cancel, Close, Drop }
pub struct Trace { /* owned event snapshot */ }
pub struct AccountProbe { /* safe shared recording storage */ }
impl Trace { pub fn events(&self) -> Result<Vec<Event>, SetupFailure>; }
impl AccountProbe {
    pub fn attach(context: &mut crate::account::Context, event_capacity: usize) -> Result<Self, SetupFailure>;
    pub fn snapshot(&self) -> Result<Snapshot, SetupFailure>;
    pub fn events(&self) -> Result<Vec<Event>, SetupFailure>;
}
pub struct Snapshot {
    pub usage: crate::account::Usage,
    pub allowance: Option<crate::account::Allowance>,
    pub failure: Option<crate::account::OperationFailure>,
    pub close_failure: Option<crate::account::OperationFailure>,
    pub report_failure: Option<crate::account::OperationFailure>,
    pub closed: bool,
}
pub struct SetupFailure { pub kind: SetupFailureKind, pub site: Site, pub reason: &'static str }
pub enum SetupFailureKind {
    InvalidPlan, HookBusy, TraceUnavailable, HostResourceFailure, UnsupportedState,
}
```

**Argument (Recorder boundary)** · `arg:execution:allowance-guide-recorder-boundary` The recorder observes the actual account and returns owned snapshots between productive calls. A full trace or invalid plan is incomplete evidence, not zero usage; `SetupFailureKind::HostResourceFailure` means only a deterministic request-interface refusal before allocation. The seam has no injected memory-supply failure or prepared counter-storage observation. Logical sites `value-reserve`, `extent-stack` and `transfer-buffer` name prescribed requests, not host allocator callbacks (`sig:execution:account-recorder-interface`), (`def:testing:design-allocation-plan`).

**Signature (External logical site binding)** · `sig:execution:allowance-guide-external-allocation` An upper package records its owner, operation and logical site through the common account's test-support seam while the productive call uses its selected `&Lane<'_>`. `with_allocation_site` is a synchronous callback scope around one product call: it supplies the owner and operation, and each admission the upper package makes inside it supplies its own `phase` as the point. The scope belongs only to `pn_cbor_serde::test_support`, so product signatures name no support type. The common account declares no production `request_allocation` wrapper; its admission and reservation methods are the product boundary (`dec:execution:account-external-sites`), (`dec:execution:account-shared-borrow`).

**Listing (External logical site declarations)** · `listing:execution:allowance-guide-external-allocation` The public declaration for an upper package is the `Lane` admission and reservation surface in (`listing:execution:allowance-guide-capability-proposal`); the site vocabulary is the test-support `Site` above. The scope below is the one further declaration; no second callable allocation API is added (`dec:execution:account-external-sites`).

```rust
// pn_cbor_serde::test_support; available only with test-support.
pub fn with_allocation_site<'a, T>(
    probe: &AccountProbe,
    account: &crate::account::Lane<'a>,
    owner: &'static str,
    operation: &'static str,
    action: impl FnOnce(&crate::account::Lane<'a>) -> T,
) -> Result<T, SetupFailure>;
```

**Algorithm (One admitted logical request)** · `alg:execution:allowance-guide-external-allocation` Admit the schedule-fixed `20*B(capacity)` W and full logical capacity through the selected lane before a resident or nonresident request. Start the request once; a deterministic `RequestLayout` refusal is returned after admission and before an allocation attempt. A failed supply of memory has no library result, cleanup or recovery path. An admitted adapter's own returned failure retains its declared account and custody (`tab:execution:account-primitive-charges`), (`dec:execution:account-host-allocation`), (`dec:execution:account-adapter-admission`).

**Algorithm (Probe-local site annotation)** · `alg:execution:allowance-guide-allocation-site-scope` `with_allocation_site` first checks that the probe observes this live account and that its trace is complete. A foreign or closed account is `UnsupportedState`, a conflicting store borrow is `HookBusy` and an incomplete trace is `TraceUnavailable`; each returns before `action` runs. It then installs `(owner, operation)` in the probe, calls `action(account)` once and returns its result unchanged in `Ok`, so a productive `Result` stays apart from a setup failure. The prior annotation is restored on every exit, including unwinding; nested scopes restore the next outer one and restart no ordinal. The scope holds no recorder borrow while `action` runs, chooses no physical allocation fault and recalculates no charge (`dec:execution:account-external-sites`), (`def:testing:design-setup`), (`cav:testing:design-observation`).

**Definition (Allocation occurrence and reach)** · `def:execution:allowance-guide-allocation-occurrence` Inside a scope, an upper package's admission records `Site { owner, operation, point }` from the innermost scope's owner and operation and that admission's `phase`; its start and outcome share that site and ordinal. Each full site counts its own occurrences from one. The codec's own requests keep the owner `pn-cbor-serde` even when an upper package's scope surrounds the codec call. The ordinal identifies one logical scenario occurrence; it is not a host allocation count. Refusal before start records no started request. The complete logical capacity is charged once when the admitted reservation starts, even if physical backing is split or coalesced (`dec:execution:account-external-sites`), (`dec:execution:account-logical-quantities`), (`def:testing:design-events`).

**Argument (Product and support ownership)** · `arg:execution:allowance-guide-external-binding` The account owns admissions and the recorder owns evidence of those same transitions. An upper package supplies its own site names and admitted adapter response controls without importing test support into its production declarations or creating a second meter (`dec:execution:account-external-sites`), (`dec:execution:accounting-package-ownership`).

**Verification (External site binding controls)** · `verif:execution:allowance-guide-external-binding` Check exact and one-short work and capacity ceilings at two logical sites inside one scope; a refused admission records no started request at its site. Check that a foreign probe refuses setup without invoking the call, and that nested scopes and unwinding restore the outer annotation. Check a request-determined layout refusal before allocation, and an actual admitted adapter failure after its prescribed start, preserving prior real closing authority. Compare independent site ordinals and require an incomplete trace to fail evidence. No allocation-fault injection establishes a product outcome (`verif:execution:account-focused-controls`), (`dec:execution:account-host-allocation`).

## Identity and finished boundary · `sec:execution:allowance-guide-identity`

**Decision (Facility and input)** · `dec:execution:allowance-guide-identity` This guide specifies the common account and content-backed extent facility in `pn-cbor-serde`. Accounting (`spec:execution:allowance-accounting-design`) owns its units, schedule and refusal meanings; Foundation (`spec:transport:foundation-facility-design`) owns the production order and readiness boundary. Selection, widening counters, permits, latch, closing holds and the carrier precede content-backed extent conversion because its checks charge through that account. The declarations and traces here are build requirements, not evidence that the implementation or tests pass (`tab:transport:foundation-production-dependencies`), (`tab:execution:account-focused-controls`), (`dec:execution:accounting-design-contract`).

**Argument (Scope of one account)** · `arg:execution:allowance-guide-one-account` One root selects one allowance; codec preparation, parsing, allocation, checks, resolver dispatch and closing use that account. The same primitive sequence charges under bounded and unbounded selection. Bounded limits change whether admission refuses, not the grammar or the count formula. A nested call borrows the account instead of creating a fresh default. This is the lower accounting boundary that later syntax, document and execution facilities must compose with their own admitted adapters (`dec:execution:accounting-package-ownership`), (`def:execution:account-composition-schedule`).

**Definition (Accounted action boundary)** · `def:execution:allowance-guide-action-boundary` An action is a logical occurrence selected by the question and returned values, with a finite bound covering all library-controlled attempts and work within each attempt. A physical poll, wake, empty fragment, retry or host delivery partition creates no new charged occurrence. The family supplies checked finite operands or a positive finite attempt parameter fixed at admission as in (`tab:execution:account-finite-families`); invalid configuration is rejected before admission or ownership transfer. Reaching the bound ends the action as `ActionEnded` with retained partial ownership and no completion claim, under either allowance selection (`dec:execution:account-finite-actions`), (`def:execution:account-action-ending`).

**Table (Finite family bounds)** · `tab:execution:allowance-guide-action-families` These are owner-supplied finite bounds, not prices or physical-time promises. For a delivery of at most `n` logical units with positive finite non-progress parameter `q`, at most `n` attempts accept new content and at most `q` accept none; its covered library work is bounded by `(n+q)*h(n)+s(n)` for finite per-attempt handling `h` and reserved settlement `s` (`tab:execution:account-finite-families`), (`def:execution:account-delivery-attempts`).

|Family|Finite bound supplied by its owner|
|------|----------------------------------|
|Account admission, quotes and failure copying|Finite exact arithmetic on the admitted lane tree and logical operands, included in the served action.|
|Suspension, resumption and task scanning|Positive finite attempts per dependency and finite scan of the admitted task set.|
|Source receive and page delivery|Checked delivery extent `n` and positive finite non-progress `q`; content progress advances without resetting `q`.|
|Sink append, flush, finish and observation delivery|Checked output extent and positive finite non-progress `q`; an accepted prefix remains owned.|
|Hash, regex and predicate calls|Finite function of checked inputs and declared workspace, or finite incremental actions.|
|Real closing and report construction|Finite function of admitted obligations and checked report extents; future work is prepaid.|
|Source identity and model operations|Finite function of logical identities and model coordinates; contention has a finite setup parameter.|

**Definition (Logical delivery and suspension)** · `def:execution:allowance-guide-logical-delivery` A logical source page is up to 1,024 octets from the operation's origin, independent of host fragments. Each content page costs 120 W. A source extent declared as a logical input before receive admission has a separate 20-W End check; an unknown end uses a separate 120-W receive for End. Two pages therefore cost `2*120+20=260` W under a declared extent and `3*120=360` W under an unknown end; a short final page does not absorb End. Every prescribed asynchronous dependency site adds one 20-W suspension and, if its result becomes available, one 20-W resumption, regardless of immediate readiness. A synchronous codec call has no such pair merely because its implementation yields (`dec:execution:account-logical-delivery`), (`dec:execution:account-logical-suspension`), (`def:execution:account-delivery-attempts`).

**Definition (Serial and forked account order)** · `def:execution:allowance-guide-order` These codec traces are serial and preserve their first allowance-refusal boundary for equal logical inputs and initial state. A higher operation that prescribes parallel work names its fork site, child roles and membership, occurrence coordinates, dependencies and join boundary; the fork reserves its children's admitted envelopes and its join quote in the parent, each child extension admits only its increase through every ancestor, child counters start at zero locally, outstanding envelopes stay held until the group's join, and join merges their prescribed deltas once. The result and completed total do not depend on child arrival order, although a first refused parallel child is not fixed. A prescribed serial successor waits for the preceding step's account to be determined and settled, while content already fixed is handed over without a completion claim or final total. Speculative actions retain their prescribed charges whether an implementation carries them out, skips them or abandons them; the library keeps its own speculative work free of intended effects, which belong to a prescribed serial order (`dec:execution:account-parallel-envelopes`), (`alg:execution:account-parallel-holds`), (`dec:execution:account-independent-continuations`), (`dec:execution:account-speculative-accounting`), (`cav:execution:discardable-contract-scope`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Algorithm (Fork setup and join)** · `alg:execution:allowance-guide-fork-join` For a declared roster of `n` children, first apply the existing-stop and outstanding-capability preflights. Admit and start one setup action at `60*max(1,ceil(n/1024))` W; then validate nonempty roster, nonempty role and unique role/occurrence pairs in supplied order. Invalidity returns the original lane and the spent setup charge, with no stop or join hold. For a valid roster reserve `J=40*max(1,ceil(n/1024))` W before freezing the parent and issuing child lanes. Refused J issues no child and leaves the setup spent. Internal metadata and child records are included in setup with no logical allocation request or release hold. At join validate completed children without admission, form their cumulative aggregate in roster order with depth maximum, admit the single `J`-priced join against its credit and apply it once. Transfer retained real obligations to their prescribed receiving checkpoints and return other envelope remainders only at join. No per-child or metadata-release action is added (`dec:execution:account-lane-sequences`), (`dec:execution:account-fork-roster`), (`dec:execution:account-join-quote`).

**Table (Fork and join vectors)** · `tab:execution:allowance-guide-fork-vectors` These zero-state cases have sufficient non-work ceilings and no child productive action. The receiver changes only the lane coordinate, never the price (`dec:execution:account-lane-sequences`), (`verif:execution:account-join-quote`).

|Plan and boundary|Work calculation|Logical request bytes|
|-----------------|----------------|---------------------|
|Two empty children through fork|One roster block; setup `60` spent and `J=40` held; the work ceiling must fit 100 W.|0; internal metadata is included.|
|The same group after join|`60+40=100` W spent, no join hold.|0.|
|Work ceiling 99 W at valid fork|Setup `60` W spent; the `40` W J reservation refuses with no child issued.|0.|
|One child with invalid empty role|Setup `60` W spent; `InvalidPlan(EmptyRole)` returns the lane without J or stop.|0.|
|One child with a valid roster but J refusal|Setup `60` W spent, J would add 40 W; no child or metadata release action.|0.|
|1,025 empty children through join|Two roster blocks; setup `120` W, J and join `80` W, final `200` W.|0.|

**Algorithm (Owned promotion order)** · `alg:execution:allowance-guide-owned-promotion` `Context::into_owned` consumes its Context before any capability loan and constructs the local `OwnedAccount` directly. This internal setup has zero scheduled W, no logical owner-slot request, release hold or initialization-recovery protocol. The owned-backed root lane then provides real owned closing authority where an operation requires it. Plain heap-only results need no promotion for disposal. `OwnedAccount::finish` returns its owner while shared real closing owners or unsettled obligations remain and otherwise extracts the same Context and report; no owner-slot release action is priced. Provider qualification follows (`open:execution:account-owned-promotion`), while the direct sequence follows (`dec:execution:account-owned-closing`), (`dec:execution:account-owned-provider`).

**Table (Promotion vectors)** · `tab:execution:allowance-guide-promotion-vectors` Promotion is internal owner setup and has no account action or logical reservation (`dec:execution:account-owned-closing`), (`dec:execution:account-owned-provider`).

|Boundary|Scheduled W|Logical request bytes|
|--------|-----------|---------------------|
|Direct promotion before root issuance|0|0|
|Unique final extraction after real obligations settle|0 additional|0|
|An unsettled shared real closing owner at checked finish|0 additional; `finish` returns the owner.|0|

**Signature (Accounted codec returns)** · `sig:execution:allowance-guide-retained-returns` The distinctly named accounted owned-data readers return plain owned values and a borrowed account stop on refusal. Plain memory disposal is included in creation, so a decoded Value needs neither a retained accounting loan nor a fallible close solely to free it. The prefix owner retains its input loan. An explicitly reserved transfer keeps the original reservation proof and account lifetime with its result; its failure returns its unchanged input and cause. Real external or semantic obligations, if declared, use the separate retained binding of (`sig:execution:account-retained-return-interface`); these codec routes declare none (`dec:execution:account-value-disposal`), (`dec:execution:account-reserved-transfer`).

**Listing (Accounted value and reserved transfer owners)** · `listing:execution:allowance-guide-retained-returns`

```rust
// Public at pn_cbor_serde::value; readers in decode.rs, transfer owners in value::budget.
#[derive(Debug)]
pub struct ReadPrefix<'input> { value: Value, consumed: usize, remaining: &'input [u8] }
impl<'input> ReadPrefix<'input> {
    pub fn value(&self) -> &Value;
    pub fn consumed(&self) -> usize;
    pub fn remaining(&self) -> &[u8];
    pub fn into_value(self) -> Value;
}
#[derive(Debug)]
pub struct ReservedBuffer<'account, T> { value: T, reservation: RetainedReservation<'account> }
impl<'account, T> ReservedBuffer<'account, T> {
    pub fn from_admitted(value: T, reservation: RetainedReservation<'account>) -> Self;
    pub fn value(&self) -> &T;
    pub fn into_parts(self) -> (T, RetainedReservation<'account>);
}
#[derive(Debug)]
pub enum TransferFailure<'account> { Stopped(Stop<'account>), Unsupported(UnsupportedContract) }
#[derive(Debug)]
pub struct RetainedTransferError<'account, T> {
    input: ReservedBuffer<'account, T>, cause: TransferFailure<'account>,
}
impl<'account, T> RetainedTransferError<'account, T> {
    pub fn into_parts(self) -> (TransferFailure<'account>, ReservedBuffer<'account, T>);
}
#[derive(Debug)]
pub struct RetainedBytes<'account> { bytes: Bytes, reservation: RetainedReservation<'account> }
#[derive(Debug)]
pub struct RetainedText<'account> { text: Text, reservation: RetainedReservation<'account> }
#[derive(Debug)]
pub struct RetainedArray<'account> { array: Array, reservation: RetainedReservation<'account> }
#[derive(Debug)]
pub struct RetainedMap<'account> { map: Map, reservation: RetainedReservation<'account> }
impl<'account> RetainedBytes<'account> {
    pub fn bytes(&self) -> &Bytes;
    pub fn into_parts(self) -> (Bytes, RetainedReservation<'account>);
}
impl<'account> RetainedText<'account> {
    pub fn text(&self) -> &Text;
    pub fn into_parts(self) -> (Text, RetainedReservation<'account>);
}
impl<'account> RetainedArray<'account> {
    pub fn array(&self) -> &Array;
    pub fn into_parts(self) -> (Array, RetainedReservation<'account>);
}
impl<'account> RetainedMap<'account> {
    pub fn map(&self) -> &Map;
    pub fn into_parts(self) -> (Map, RetainedReservation<'account>);
}
impl Value {
    pub fn from_transport_bytes_accounted<'account>(bytes: &[u8], lane: &Lane<'account>)
        -> Result<Value, Stop<'account>>;
    pub fn from_canonical_bytes_accounted<'account>(bytes: &[u8], lane: &Lane<'account>)
        -> Result<Value, Stop<'account>>;
    pub fn from_canonical_prefix_accounted<'input, 'account>(bytes: &'input [u8], lane: &Lane<'account>)
        -> Result<ReadPrefix<'input>, Stop<'account>>;
    pub fn validate_canonical_bytes_accounted<'input, 'account>(bytes: &'input [u8],
        lane: &Lane<'account>,
        visitor: impl FnMut(CanonicalItem<'input>, &Lane<'account>) -> Result<(), Stop<'account>>)
        -> Result<(), Stop<'account>>;
}
pub fn take_reserved_bytes<'account>(input: ReservedBuffer<'account, Vec<u8>>,
    lane: &Lane<'account>) -> Result<RetainedBytes<'account>, RetainedTransferError<'account, Vec<u8>>>;
pub fn take_reserved_text<'account>(input: ReservedBuffer<'account, Vec<u8>>,
    lane: &Lane<'account>) -> Result<RetainedText<'account>, RetainedTransferError<'account, Vec<u8>>>;
pub fn take_reserved_array<'account>(input: ReservedBuffer<'account, Vec<Value>>,
    lane: &Lane<'account>) -> Result<RetainedArray<'account>, RetainedTransferError<'account, Vec<Value>>>;
pub fn take_empty_reserved_map<'account>(input: ReservedBuffer<'account, Vec<(Value, Value)>>,
    lane: &Lane<'account>) -> Result<RetainedMap<'account>, RetainedTransferError<'account, Vec<(Value, Value)>>>;
```

**Decision (Value access and reservation proof)** · `dec:execution:allowance-guide-retained-access` Each accessor returns a shared borrow tied to its owner; `ReadPrefix::consumed` copies the byte count and `remaining` borrows the original input. Reading changes no account state. `ReservedBuffer::from_admitted` consumes an actual reservation obtained from a started request or admitted custody and a value whose logical capacity that reservation proves; a raw vector supplies no proof. `into_parts` returns the unchanged value and original authority, so a refused transfer can retain both. Successful reserved transfer moves the original proof into its result without a new request or close quote. An owner that needs a real external or semantic release separately declares and prepays that obligation before acquisition (`dec:execution:account-reservation-custody`), (`dec:execution:account-retained-holder`), (`dec:execution:account-cleanup-reservation`).

**Algorithm (Ordinary value disposal)** · `alg:execution:allowance-guide-retained-close` Owned Value disposal is included in its creating node and capacity actions. It visits initialized values depth first: arrays in index order, maps key before value in pair order, tags before child. Detach children before destroying enclosing backing, skip uninitialized slots and visit each adopted child once; an incomplete forest uses completed unadopted roots in input occurrence order. The implementation uses finite explicit continuation storage included in creation and requires no later admission, retained lease, holder scan or fallible close for plain memory. A real external or semantic close instead follows its owner's prepaid trace and may return its owner on failed settlement; the generic holder is used only when such an owner actually retains several obligations (`dec:execution:account-value-disposal`), (`dec:execution:account-retained-holder`).

**Table (Codec route owners)** · `tab:execution:allowance-guide-retained-routes` The result and failure shapes follow the declared operations; the reserved transfer result retains the original proof (`sig:execution:account-retained-return-interface`), (`dec:execution:account-reserved-transfer`).

|Route|Success|Refusal and disposal|
|-----|-------|--------------------|
|`from_transport_bytes_accounted`, `from_canonical_bytes_accounted`|`Value`, without an account lifetime solely for plain memory.|`Stop<'account>`; initialized partial values receive ordinary included disposal.|
|`from_canonical_prefix_accounted`|`ReadPrefix<'input>` owns Value and borrows remaining input.|`Stop<'account>`; the input loan is independent of the account.|
|`validate_canonical_bytes_accounted`|`()` after the whole checked input and provisional visitor events.|`Stop<'account>`; each visitor call admits 20 W, and the visitor's own work is admitted separately through the selected lane.|
|Reserved bytes, text, array and empty-map transfer|`RetainedBytes`, `RetainedText`, `RetainedArray` or `RetainedMap` carries the original reservation proof.|`RetainedTransferError` returns unchanged `ReservedBuffer` and the stopped or unsupported cause; ordinary payload disposal remains included in creation.|

**Definition (Logical quantities and reuse)** · `def:execution:allowance-guide-logical-quantities` Started resident and nonresident reservations use declared logical capacities and full replacement sizes, never host allocator calls, native layout or physical pages. Usage omits request counts and resident live/peak observations. A repeated-use action needs its owner-declared equality key, logical occurrence relation, entry order, equality trace and scope; absent that declaration, each occurrence pays full preparation. Where no specialized lookup is published, test logical candidates in owner-defined order: one 20-W candidate action precedes each equality trace, and a miss adds one 20-W terminal candidate check. The codec's key-order and transport insertion traces below supply their own searches. Cache state changes no charge (`dec:execution:account-logical-quantities`), (`dec:execution:account-observation-quantities`), (`dec:execution:account-logical-reuse`), (`dec:execution:account-logical-lookup`).

## Implementation recipe · `sec:execution:allowance-guide-recipe`

**Implementation remark (Count and admission)** · `impl:execution:allowance-guide-count` `packages/cbor-serde/src/count.rs` owns exact normalized naturals and direct data-operation quote helpers beside the legacy `LengthPlan` route. `src/account.rs` owns the five spent/peak counters, held counters, current depth, separate productive/closing/reporting causes and lane envelopes. For each action calculate the complete published price and non-work deltas from logical operands; include finite counter arithmetic and any private backing in that action. Compare dimensions in work/calls/allocation/storage/depth order before mutation. A refused admission debits nothing; a successful one commits all work and holds non-work deltas until start. Physical representation changes create no logical request or growth charge (`sig:execution:account-count-interface`), (`alg:execution:account-administrative-charge`), (`alg:execution:account-growth-admission`), (`dec:execution:account-admission-spend`).

**Implementation remark (Primitive sequence)** · `impl:execution:allowance-guide-primitives` `account.rs` implements edition 0 of `io.github.siedelweber.pntransport.accounting`. The schedule's exact W is `10C+S+100T` for its rough processing, state and transport estimates. Node actions cost 20 W; a scan costs 10 W per 1,024-octet block; compare/copy costs 20 W per block; validation/encoding costs 40 W per block; a logical allocation request costs `20*B(capacity)` W plus its full capacity delta; resolver invocation costs 20 W plus one call; suspension and resumption each cost 20 W. Fork setup is 60 W per roster block of 1,024 entries, and join is 40 W per roster block, with one block minimum for either action. Internal counter arithmetic, admission, holds, identity and plain disposal are included in their serving or creating action. Published prices are exact account charges, not physical measurements (`tab:execution:account-primitive-charges`), (`def:execution:account-primitive-blocks`), (`dec:execution:account-algorithm-agreement`), (`def:execution:account-schedule-identity`).

**Implementation remark (Lease and report)** · `impl:execution:allowance-guide-leases` Quote and hold only actual external or semantic close, abort and report traces before their obligations become indispensable; ordinary heap disposal is included in creation. Enlarge a real closing hold before extending its resource and a report reservation before a wider encoding or reserved delivery transition. A refusal preserves prior authority and does not debit the refused admission. After an account refuses an admission, its earlier admitted closing actions and reserved exhaustion statement remain, while no new productive work starts under that account. The separate edition-0 carrier uses minimal unsigned big-endian counters, refusal-time usage and `false` completion; no automatic encoding or delivery is claimed without funded authority (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-report-permit`), (`def:execution:account-exhaustion-form`).

**Implementation remark (Backed extents)** · `impl:cbor:allowance-guide-extents` `src/extents.rs` checks resident strings, containers, stream counts and exact prefix magnitudes before any claimed-extent request. The decoder compares resident payload length with actual remaining bytes and, at every definite container head, checks the necessary one-byte-per-child lower bound before growing item storage from completed children or pairs. A public container token instead requires a full iterative backing walk. A completed missing-backing check is malformed; an earlier allowance refusal stays exhaustion. After a backed check, a request whose exact layout cannot be expressed returns `HostResourceCause::RequestLayout` before any allocation attempt. Supplying memory is outside the library's outcome contract (`dec:cbor:account-full-backing`), (`alg:cbor:extent-container-backing`), (`dec:execution:account-host-allocation`).

**Implementation remark (Existing owners)** · `impl:execution:allowance-guide-existing-owners` `src/decode.rs` supplies iterative reading, the distinctly named accounted owned-data entries and accounted borrowed validation; `src/value/budget.rs` supplies the four reserved transfers and proof-bearing inputs. Plain decoded values use included iterative disposal, while a reserved transfer preserves the original capacity evidence. The existing reader, validation and raw-vector transfer entries retain their current account and signatures under (`dec:execution:allowance-guide-legacy-routes`). Source, Serde bridge, encoding and higher grammar paths require their own owner-declared conversion and evidence (`tab:execution:account-conversion-inventory`), (`impl:cbor:extent-conversion-order`).

## Edition-0 operation traces · `sec:execution:allowance-guide-sequences`

**Decision (Sequence scope)** · `dec:execution:allowance-guide-sequence-scope` These codec traces render edition 0 of `io.github.siedelweber.pntransport.accounting` under the producing revision. They prescribe serial logical actions and block boundaries for reading, backing checks, value construction and reserved transfers. Each charged action is admitted before its bytes, state transition, request or call; composing an operation adds only separately prescribed actions, never a charge for a helper call. The exhaustion carrier follows (`alg:execution:account-carrier-trace`). Value encoding, Serde bridge, source adapters and higher grammars retain their own prescriptions (`dec:execution:account-operation-traces`), (`def:execution:account-schedule-identity`), (`tab:execution:account-primitive-charges`).

**Definition (Trace notation)** · `def:execution:allowance-guide-trace-notation` Juxtaposition is serial order; a refused admission ends that prefix. `N` is one 20-W node/check action including bounded control and exit. `S(n)`, `C(n)`, `V(n)` and `Q(n)` are respectively a 10-W scan, 20-W comparison/copy, 40-W validation/encoding and 20-W resident request per logical 1,024-octet block; `Q(n)` also starts a full `n`-byte logical capacity delta. A whole data-natural comparison/addition/subtraction costs `20*B(max(a,b))` W for normalized operand lengths `a,b`, and multiplication costs `40*B(a)*B(b)` W. `B(n)=max(1,ceil(n/1024))` for a prescribed run, including an explicit empty run; a nonexistent run creates no action. Octet runs split into individually admitted blocks anchored at their declared origin; whole natural operations and capacity requests admit their complete quote once. `NatC` names one such whole comparison. `H`, `R(n)`, `U(n)`, `SafeText(n)` and `FinishBytes(n)` abbreviate the ordered traces below, not new primitives (`def:execution:account-primitive-blocks`), (`tab:execution:account-primitive-charges`).

**Algorithm (Trace settlement)** · `alg:execution:allowance-guide-trace-settlement` For each prescribed action, calculate its whole row price and any non-work deltas from logical operands before admission. A successful admission commits its complete work charge immediately, reserves non-work deltas until start, and checks proposed depth; a refused admission debits nothing. Start spends each reserved non-work delta once. Abandoning an unstarted permit releases that non-work hold but not committed W. Counter arithmetic, identity checks and included ordinary disposal add no charge or request. Future real close, join and report credit is held separately and committed only when its admitted action settles against that credit (`dec:execution:account-admission-spend`), (`alg:execution:account-before-action`), (`dec:execution:account-cleanup-reservation`).

**Definition (Trace boundary state)** · `def:execution:allowance-guide-trace-state` Lengths, cursors and remaining counts are exact natural operands; cursor maintenance and finite internal bookkeeping belong to their serving node or data action. Root depth is one, child depth increases by one and the account retains the peak; ordinary disposal adds no depth or later work. A logical buffer records its declared capacity independently of physical backing, and replacement requests its full new capacity. Usage contains cumulative requests, not live or peak heap telemetry. The refusal of the next prescribed admission that cannot fit a bounded allowance is exhaustion; an exact ceiling is not (`dec:execution:account-logical-quantities`), (`def:execution:account-observations`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Decision (Deterministic traversal and growth choices)** · `dec:execution:allowance-guide-walk-shape` Keep the root continuation inline and grow separate semantic and public-backing continuation buffers only for encountered nested structure. Item vectors grow geometrically from completed children or pairs, never from a claimed count. Strict map reading compares adjacent encoded key ranges; the existing transport constructor searches and inserts into sorted completed pairs until the native-value conversion. No full public backing pass is called from decoding, and a prior public token supplies no charge credit. Each constructor's plain disposal is included in its creation actions (`dec:cbor:account-full-backing`), (`dec:cbor:account-transport-map-transition`), (`dec:execution:account-value-disposal`).

**Argument (Why the sequence choices matter)** · `arg:execution:allowance-guide-sequence-choices` A common price table does not select which logical children, key candidates, data passes or full-capacity replacements an operation prescribes. The following order makes those choices reproducible from the question and returned values: check actual backing before an extent-sized request, visit children in input order, use declared logical capacities, and admit each block before touching it. Physical search indexes, spare capacity, host fragmentation and cache state cannot change that order or its charges (`dec:execution:account-operation-traces`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Decision (Head boundary)** · `dec:execution:allowance-guide-head-lookahead` One 20-W node action admits a CBOR head before its first byte. Its bounded header inspection, argument folding, major dispatch, preferred-width check and control exit are included; there is no separately priced first-byte peek, per-argument arithmetic or frame exit. Missing head bytes produce malformed after that admitted node, not an unpaid preview or an allocation request (`tab:execution:account-composed-charges`), (`dec:execution:account-algorithm-agreement`).

**Algorithm (Head trace)** · `alg:execution:allowance-guide-head-trace` `H` admits and starts `N` at the current cursor, then inspects its one-, two-, three-, five- or nine-octet head within that action, checking the actual remaining slice before reading each required argument byte. Additional information 28–30 is malformed; 31 is admitted only at a permitted indefinite boundary or break. Strict reading checks preferred argument width within `H`; a malformed or nonconforming head ends after its 20-W admission and no payload action starts. Definite and indefinite chunk heads each have their own `H`. The complete head is not reread for another charged pass (`tab:execution:account-composed-charges`), (`dec:cbor:account-full-backing`).

**Decision (UTF-8 logical automaton)** · `dec:execution:allowance-guide-utf8-trace` `U(n)` validates each 1,024-octet logical block at 40 W before inspecting its bytes, with a bounded automaton that rejects overlong forms, surrogates, restricted continuations and values above U+10FFFF. Rejection within a block retains that full admitted block and skips later blocks. An empty explicitly prescribed validation has one block. The validator's final-state check is included in its last admitted block; it has no separate scalar charge (`tab:execution:account-primitive-charges`), (`rule:execution:bounded-logical-work-units`).

**Decision (Safe text construction boundary)** · `dec:execution:allowance-guide-safe-text` Borrowed text validation uses `U(n)` once. Owned text first validates the source and later admits a separate whole-pass `SafeText(n)` of `40*B(n)` W before a safe `str` or `String` constructor can inspect the bytes again. That atomic pass has the same logical block quote but one admission for its complete span; a rejected pass retains the full admitted quote. It adds no request or natural-quote arithmetic. The built-in constructor still needs finite-path qualification under (`open:execution:account-guide-evidence`) (`dec:execution:account-adapter-permits`), (`tab:execution:account-primitive-charges`).

**Algorithm (Resident payload extent)** · `alg:cbor:allowance-guide-resident-trace` After `H`, `R(n)` admits one whole data-natural comparison at `20*B(max(a,b))` W, where `a,b` are normalized octet lengths of declared `n` and actual remaining bytes. It compares without overflowing `start+n`; a greater declaration is malformed before payload request or inspection. A standalone `check_resident` adds its own 20-W check action before that comparison; the decoder's head already supplies its check action. Borrowing backed opaque bytes adds no payload scan (`alg:cbor:extent-resident-backing`), (`dec:execution:account-natural-costs`).

**Table (Payload traces)** · `tab:cbor:allowance-guide-payload-traces` Each suffix follows its single admitted `H=N`; a control operation included in that node is not admitted again. `Q(c)` starts the full logical capacity `c`, and an owned construction includes its eventual plain disposal without a close hold. An empty owned payload has no `Q` or `C` action, because zero capacity creates no request and only a nonempty payload is copied; its `R`, `U`, `SafeText` and `FinishBytes` each keep their one block (`tab:execution:account-composed-charges`), (`def:execution:account-logical-materialization`), (`alg:execution:allowance-guide-growth-trace`), (`dec:execution:account-value-disposal`).

|Major and route|Ordered suffix after H|Refusal boundary|
|---------------|----------------------|----------------|
|Unsigned/negative integer, bool, null, simple|No data action; bounded scalar and extended-simple checks belong to H.|Malformed extended simple ends after H.|
|Definite bytes, borrowed|`R(n)`; no opaque payload scan.|Missing backing ends at R.|
|Definite bytes, owned|`R(n) Q(n) C(n) FinishBytes(n)`; `FinishBytes` compares logical length and capacity and may take a separately admitted replacement path.|A refused request starts no copy; plain release adds no action.|
|Definite text, borrowed|`R(n) U(n)`.|Invalid UTF-8 retains the failing validation block.|
|Definite text, owned|`R(n) U(n) Q(n) C(n) SafeText(n)`.|Safe construction has a separate whole-span quote; its returned error retains the input.|
|Definite array|Necessary one-byte-per-child lower bound within H, then children in stored order; owned append grows a 32-byte value-slot vector from completed children.|An unbacked declaration is malformed before a claimed-count request; an exhausted child stops the serial suffix.|
|Definite map|Exact pair-obligation lower bound within H, then key and value in pair order. Strict reading checks adjacent encoded keys; transport searches sorted completed pairs before its value and inserts on completion.|Strict duplicate/descending and transport duplicate stop at their prescribed key check.|
|Tag|One child; owned box uses `Q(32) C(32)` after child completion.|Transport unsupported tags end at H.|
|Float|Finite/width/reduction operations use separately prescribed 20-W independent scalar actions below.|A nonconforming or nonfinite branch skips its later actions.|
|Indefinite transport string|Each chunk has H, R, optional U, then growth and one copy of its backed payload; a break has its own H. Final bytes use FinishBytes; final text uses SafeText.|Wrong chunk major or missing break ends after the head that detects it.|
|Indefinite transport container|Each actual child or pair has its head and owned growth; a break has H at a permitted boundary.|A break while a map value is due is malformed after H.|

**Algorithm (Root reading boundary)** · `alg:cbor:allowance-guide-root-trace` A prefix reader returns the cursor after its completed value. A whole-input reader then admits one 20-W data-natural comparison of cursor with input length and refuses trailing bytes on inequality; it does not scan those bytes or enter another root. It retains the full completed value trace and adds no disposal-only close charge. Accounted validation follows the borrowed strict trace and calls its visitor once for each completed item, children before their parent; each call is an uncontracted consumer invocation that admits its own 20-W action first, and work the visitor admits through the lane is added to it (`def:execution:account-supplied-action`), (`tab:execution:account-primitive-charges`). A bridge's root/open/valid completion remains a different operation whose owner must prescribe its trace (`dec:execution:account-operation-traces`), (`dec:execution:account-value-disposal`).

**Algorithm (Float scalar trace)** · `alg:cbor:allowance-guide-float-trace` After `H`, one independent 20-W scalar action widens the encoded half, single or double bits without changing NaN payload or zero sign. Transport then admits one 20-W finite predicate and, only if finite, one 20-W reduction action. Strict reading admits one 20-W reduction action, then a 20-W width comparison and, only if width matches, a 20-W bit comparison. A selected mismatch is nonconforming; noncanonical NaN reduction stops before strict comparisons. Each operation includes its bounded bit arithmetic and control, so native word count and branch count select no price. The result retains the original encoded width and bits when accepted (`tab:execution:account-primitive-charges`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`).

```text
widen_half(bits: u16):
    sign: u64 = (u64(bits) & 0x8000) << 48
    exponent: u64 = u64((bits >> 10) & 0x1f)
    mantissa: u64 = u64(bits & 0x03ff)
    if exponent == 0x1f:
        return bits_as_f64(sign | 0x7ff0000000000000 | (mantissa << 42))
    if exponent == 0:
        if mantissa == 0: return bits_as_f64(sign)
        unbiased: i64 = -14
        significand: u64 = mantissa
        while (significand & 0x0400) == 0:
            significand = significand << 1
            unbiased = unbiased - 1
        return bits_as_f64(sign | (u64(unbiased + 1023) << 52)
                          | ((significand & 0x03ff) << 42))
    return bits_as_f64(sign | ((exponent + 1023 - 15) << 52)
                      | (mantissa << 42))

widen_single(bits: u32):
    if (bits & 0x7f800000) == 0x7f800000 and (bits & 0x007fffff) != 0:
        sign: u64 = (u64(bits) & 0x80000000) << 32
        mantissa: u64 = u64(bits & 0x007fffff) << 29
        return bits_as_f64(sign | 0x7ff0000000000000 | mantissa)
    return convert_f32_to_f64(bits_as_f32(bits))

widen_double(bits: u64): return bits_as_f64(bits)

reduce(value: f64):
    bits: u64 = f64_as_bits(value)
    if is_nan(value):
        if bits == 0x7ff8000000000000: return Half(0x7e00)
        return nonconforming
    single: f32 = convert_f64_to_f32(value)
    if f64_as_bits(convert_f32_to_f64(single)) != bits: return Double(bits)
    return narrow_half_or_single(f32_as_bits(single))

narrow_half_or_single(bits: u32):
    sign: u16 = u16((bits >> 16) & 0x8000)
    exponent: i32 = i32((bits >> 23) & 0xff)
    mantissa: u32 = bits & 0x007fffff
    if exponent == 0xff: return Half(sign | 0x7c00)
    if exponent == 0:
        if mantissa == 0: return Half(sign)
        return Single(bits)
    unbiased: i32 = exponent - 127
    if unbiased > 15: return Single(bits)
    if unbiased >= -14:
        if (mantissa & 0x1fff) != 0: return Single(bits)
        biased: u16 = u16(unbiased + 15)
        return Half(sign | (biased << 10) | u16(mantissa >> 13))
    shift: u32 = u32((-unbiased) - 1)
    if shift >= 24: return Single(bits)
    significand: u32 = mantissa | 0x00800000
    if (significand & ((1 << shift) - 1)) != 0: return Single(bits)
    return Half(sign | u16(significand >> shift))
```

**Algorithm (Key-order trace)** · `alg:cbor:allowance-guide-key-trace` Strict reading compares adjacent encoded key ranges in their input order. For each adjacent pair admit one `C(max(a,b))=20*B(max(a,b))` W span-comparison action, where `a,b` are the encoded lengths; the action includes length selection and both byte reads. Equality rejects a duplicate, and descending order rejects nonconformance. An early unequal byte retains its whole admitted block and skips later blocks. Transport uses its separate sorted-construction search below, not this strict adjacent check (`tab:execution:account-primitive-charges`), (`dec:cbor:account-transport-map-transition`).

**Algorithm (Transport search and insertion)** · `alg:cbor:allowance-guide-transport-insertion` After decoding a text key and before its value, search completed sorted pairs in increasing index order. Admit one 20-W candidate action before each key equality, then a whole data-natural comparison of text lengths at `20*B(max(a,b))` W for their normalized octet spans. Equal nonempty lengths additionally compare key bytes at 20 W per prescribed 1,024-octet block through the first unequal block or equality; equal empty strings need no byte block. A match refuses `DuplicateMapKey`, a greater key selects the insertion position, and a miss at the end admits one 20-W terminal candidate check. This transport order is length-first text order; strict reading instead compares adjacent encoded key ranges. After the value, grow the 64-byte pair vector if required with `Q(new_capacity*64)` and one `C(occupied*64)` move run, then shift the suffix right with `C(suffix*64)` when nonempty. Store the new pair within its creating node action. Search and growth use actual completed pairs, never claimed capacity; a refused search starts no value, and a refused move leaves the existing vector owned (`dec:cbor:account-transport-map-transition`), (`alg:execution:allowance-guide-growth-trace`), (`dec:execution:account-logical-lookup`).

**Algorithm (Semantic container loop)** · `alg:cbor:allowance-guide-container-loop` The definite container's H includes its necessary exact child-count and remaining-byte lower-bound calculation. For each actual child, enter its H in input order and complete its suffix; an owned array then stores the child in its 32-byte slot, and an owned map stores a completed pair in its 64-byte slot. Growth admits a full replacement capacity and occupied-run move before moving ownership; a fitting append needs no separate priced slot action. A nested nonempty container or tag obtains one 128-byte continuation slot before descent, with the root inline. Indefinite containers visit each actual child and the final break head; no claimed-count preflight or per-poll work is added. No structural exit, indexed-access or cursor-arithmetic event is separately priced (`dec:cbor:account-full-backing`), (`dec:execution:account-logical-layout`), (`tab:execution:account-composed-charges`).

**Algorithm (Container backing trace)** · `alg:cbor:allowance-guide-container-trace` `check_container` is a fresh public structural walk after its caller has inspected the container head. Admit one 20-W check action for its root and one 20-W node action for each encountered child head, including a break head where the grammar permits one. The root continuation is inline; a nested nonempty continuation grows a separate 128-byte-slot buffer from encountered structure. Every definite head checks its necessary one-byte-per-child bound before any request from the declared count, then traverses children to a validated end. An early end is malformed at the node that establishes it; an earlier allowance refusal stays exhaustion. The token retains only the original slice and range, not this plain temporary buffer. This is a separate traversal from decoding (`dec:cbor:account-full-backing`), (`alg:cbor:extent-container-backing`), (`dec:execution:account-value-disposal`).

**Rule (No implicit backing preflight or credit)** · `rule:cbor:allowance-guide-backing-reuse` Every decoder definite-container head executes its necessary lower-bound trace, even if a caller already obtained a public token. Decoding performs no full backing pass and carries no inherited-witness state. Each public `check_container` starts fresh; within that invocation, nested structure continues the same iterative walk without another public check or an index. A prior check or leftover capacity cannot remove work from either trace. This fixes one sequence for each operation and prevents quadratic re-walking with nesting depth (`dec:cbor:account-full-backing`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Backing continuation buffer)** · `alg:cbor:allowance-guide-backing-buffer` A public `check_container` starts with an empty dropless 128-byte-slot continuation buffer and root inline. Each encountered nested continuation grows to `max(required,2*capacity)` slots; its whole new capacity costs `20*B(128*capacity)` W and requests that many logical bytes, with `20*B(128*occupied)` W to move occupied slots when nonempty. The decoder uses a separate semantic buffer under the same growth rule. Both buffers are plain memory: disposal, including after malformed or exhausted reading, is included in their creation and adds no release hold, lease or later W. No declared child count determines their capacity (`dec:execution:account-logical-layout`), (`dec:execution:account-value-disposal`), (`dec:cbor:account-full-backing`).

**Algorithm (Indefinite backing children)** · `alg:cbor:allowance-guide-indefinite-backing` An indefinite child inside a definite public check is walked to its actual break. Its head, each chunk or child head and the break head are separate 20-W nodes; no paid preview action or extra frame-exit action exists. A string chunk must be definite and of the same major, then pass the resident backing comparison; a map alternates key/value state and refuses a break while a value is due. Definite descendants use the same walk, without a nested public invocation. A nested indefinite continuation uses an encountered 128-byte slot, never a request from a declared count (`dec:cbor:account-full-backing`), (`tab:execution:account-composed-charges`).

**Algorithm (Stream and prefix traces)** · `alg:cbor:allowance-guide-external-traces` `check_stream(received,end,declared)` admits one 20-W check action: before End it returns Incomplete, and at End it admits a whole data-natural comparison of the actual received count with the declaration; a greater declaration is malformed. It performs no receive or storage request. `check_prefix` admits the same 20-W check action followed by a 20-W comparison block for the supplied normalized magnitudes, latching malformed when declared exceeds available. `compare_prefix` has that same 40-W one-block trace but returns the ordering as a located result without latching. Source delivery and prefix grammar decoding are separate owner-prescribed traces (`dec:cbor:account-prefix-comparison`), (`dec:cbor:account-extent-seam`), (`alg:cbor:extent-stream-backing`).

**Decision (Logical element operands)** · `dec:execution:allowance-guide-layout` Value slots cost 32 logical bytes, pair slots 64, continuation and real-authority-holder slots 128, and octet slots one. These operands select full logical capacity requests and occupied-run moves; native padding, allocator rounding and host spare capacity select no charge. Internal meter records and the plain disposal continuation have no additional logical request (`dec:execution:account-logical-layout`), (`dec:execution:account-value-disposal`).

**Table (Logical layout operands)** · `tab:execution:allowance-guide-layout-operands` These sizes price logical roles and are not `size_of` results or host capacity promises (`dec:execution:account-logical-layout`).

|Role|Logical slot size and lifetime|
|----|------------------------------|
|Owned Value in an array|32 bytes per completed element; ordinary disposal included in its creation.|
|Owned pair in a map|64 bytes per completed key/value pair.|
|Encountered semantic or public-backing continuation|128 bytes per slot; root inline, replacement requested in full, plain disposal included.|
|External or semantic closing-authority holder|128 bytes per record only when an owner actually declares several real obligations; no holder for codec plain memory.|
|Byte or text payload|One byte per octet of the admitted logical capacity; physical spare capacity is not charged.|

**Algorithm (Allocation and growth trace)** · `alg:execution:allowance-guide-growth-trace` A known exact capacity `c>0` admits `Q(c*S)=20*B(c*S)` W and starts `c*S` logical request bytes before acquisition; zero creates no request. A vector at length `l` and capacity `c` needing `a` more slots chooses `c'=max(l+a,2c)` when `l+a>c`. Admit `Q(c'*S)` for the full replacement, then admit `C(l*S)=20*B(l*S)` W for a nonempty occupied-run move before moving any owner; plain disposal of the old backing is included. When the append fits, it adds no request or move. For unit appends from zero, capacities are 1,2,4,8 and so on through the first capacity at least `n`; requests are each full capacity times `S`, and moves are the prior occupied spans. A source's exact known-length payload uses one request, not this geometric series. The holder for actual real obligations follows its separate 128-byte slot rule; plain codec payloads have no holder (`dec:execution:account-logical-quantities`), (`dec:execution:account-retained-holder`), (`tab:execution:account-primitive-charges`).

**Decision (No implicit capacity work)** · `dec:execution:allowance-guide-capacity-work` Maintain declared logical capacity separately from physical backing and issue prescribed full replacement requests even when excess host storage could satisfy the bytes. A reserved bytes or text transfer first compares its transferred length with that original logical reservation; inequality is AdapterContractViolation. After logical equality, incompatible supplied physical capacity is `HostResourceCause::IncompatibleBacking` and inconsistent physical length is AdapterContractViolation, both before any transfer allocation and without a new charge. A request whose exact layout cannot be expressed is `HostResourceCause::RequestLayout` after its admitted action and before allocation. Failure to supply memory has no library result, cleanup or recovery path. Typed moves preserve their prescribed block admissions before ownership changes; a physical `Vec::reserve` growth choice cannot supply a logical capacity (`dec:execution:account-reserved-transfer`), (`dec:execution:account-host-allocation`), (`dec:execution:account-algorithm-agreement`).

**Algorithm (Borrowed and reserved transfer traces)** · `alg:execution:allowance-guide-transfer-traces` Borrowing an already checked slice admits one 20-W checked-access action, with no payload scan or request. A reserved transfer checks the selected receiver's retained stop and `RetainedReservation::belongs_to` before admission; foreign proof returns unlatched Unsupported `reservation-lane` with unchanged input and no charge. Reserved bytes admit one 20-W transfer node then one 20-W data-natural comparison of transferred length with the original logical capacity; equal one-block operands total 40 W. Text adds one 40-W validation block and a separately admitted 40-W safe-constructor pass, totaling 120 W for a one-block valid input. Logical mismatch, inconsistent physical length and incompatible physical capacity end after the comparison at 40 W, preserving input and proof. Invalid text ends after its first validation block at 80 W. Array transfer admits only its 20-W node; empty-map transfer admits its node and a 20-W length-zero comparison, with a nonempty map refusing after 40 W. No transfer requests new backing, shrinks, copies a payload or charges plain disposal (`dec:execution:account-reserved-transfer`), (`dec:execution:account-capability-identity`), (`dec:execution:account-value-disposal`).

**Algorithm (Exact bytes finalization)** · `alg:execution:allowance-guide-bytes-finalization` Internal owned-byte finalization first admits a 20-W comparison of logical length `n` and capacity `c`. Equality permits a no-copy exact-capacity conversion after a physical compatibility check. When unequal, admit `Q(n)` for a new exact logical capacity, then a `20*B(n)`-W copy and a 20-W comparison of the new logical capacity; the old plain buffer is disposed as included work. The replacement branch for a three-byte payload is `20+20+20+20=80` W and three additional request bytes. A refusal at any admission preserves prior owner state; a deterministic physical incompatibility returns `IncompatibleBacking` without another charge or fallback (`dec:execution:account-reserved-transfer`), (`dec:execution:account-host-allocation`), (`tab:execution:account-primitive-charges`).

**Algorithm (Counter bookkeeping)** · `alg:execution:allowance-guide-counter-trace` Exact counter arithmetic, comparison, failure retention and private backing are finite included work of the served action. They add no W, no allocation-request bytes and no admission boundary based on normalized length, physical limbs or greatest width. A refused action debits nothing; a successful one commits the table's full price at admission. Count's public cost helpers price data-natural operations from logical octet spans, not these internal updates (`alg:execution:account-administrative-charge`), (`alg:execution:account-growth-admission`), (`dec:execution:account-natural-costs`).

**Decision (Included counter storage)** · `dec:execution:allowance-guide-growth-settlement` Private representation widening and narrowing do not create a separately settled logical request or a live/peak resident observation. Pending real reservations preserve their identity and cumulative capacity deltas; no physical counter layout changes a charged operand or refusal boundary (`alg:execution:account-growth-admission`), (`dec:execution:account-observation-quantities`), (`sig:execution:account-count-interface`).

**Caveat (Comparison with existing work)** · `cav:execution:allowance-guide-source-traces` The accounted entries in `decode.rs` apply the coarse node, block and capacity traces above. Their existing unaccounted readers, Serde bridge and raw-vector transfers keep their separate signatures and account under (`dec:execution:allowance-guide-legacy-routes`). A raw vector cannot obtain a reserved-transfer proof from its name or physical capacity. Transport's sorted insertion and duplicate refusal remain explicit until the native-value facility changes its representation; strict reading checks input order rather than repairing it. The public full backing walk is separate from semantic decoding, and validation has no owned payload request (`dec:cbor:account-transport-map-transition`), (`dec:cbor:account-full-backing`), (`dec:execution:account-reserved-transfer`).

**Definition (Literal vector conditions)** · `def:execution:allowance-guide-vector-conditions` Vectors below start at zero spent and held with sufficient bounded or unbounded allowance unless a row or this definition states otherwise; all data-natural operand magnitudes shown fit one 1,024-octet block. Each node is 20 W, each comparison/copy block 20 W, each validation block 40 W and each nonzero whole-capacity request 20 W for capacities at most 1,024 logical bytes. No administration, counter growth, plain release, holder or disposal quote is added. A started request contributes its full logical capacity; a refused request contributes none. Isolated suffix rows exclude their caller's head; complete rows state every included head. The scalar, array, map, tag and indefinite reading rows end at the completed value: a successful whole-input reading adds its 20-W comparison of cursor with input length and no request bytes (`alg:cbor:allowance-guide-root-trace`). The transport reader has only a whole-input entry, so through it `indefinite-bytes` totals 160 W, `indefinite-array` 100 W and each completed two-pair transport map 560 W, while a refused reading keeps the total shown. A transfer row, and a ceiling stated for it, counts from the state after its input's reservation was admitted and started. Exact ceiling equality is accepted, and only refusal of the next prescribed admission is exhaustion (`tab:execution:account-primitive-charges`), (`dec:execution:account-admission-spend`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Table (Charge-exact vectors)** · `tab:execution:allowance-guide-sequence-vectors` Each formula names admitted actions in the order fixed above; no counter maintenance or plain disposal price is added. A capacity request is shown separately from its W. A source vector states whether its End was declared before receive admission (`tab:execution:account-primitive-charges`), (`dec:execution:account-logical-delivery`).

|Name and input/operation|Hand calculation and expected W|Logical request bytes or boundary|
|------------------------|-------------------------------|---------------------------------|
|`head-zero`: strict `00`, head only|`N=20`|0; negative `20` has the same head charge.|
|`head-24`: strict `18 18`|`N=20`|0; preferred-width and argument control are included.|
|`head-short`: strict `19 00`|`N=20`|0; malformed within the admitted head.|
|`resident-three`: public cursor in three bytes, claim 3|`N+NatC=20+20=40`|0; opaque payload is borrowed.|
|`resident-short`: cursor in two bytes, claim 3|`20+20=40`|0; malformed before payload request.|
|`text-a`: borrowed text suffix `61`|`R+U=20+40=60`|0; caller's head is excluded.|
|`bytes-copy-three`: owned bytes suffix, capacity 3|`R+Q(3)+C(3)+FinishBytes=20+20+20+20=80`|3; ordinary disposal included.|
|`text-copy-a`: owned text suffix `61`|`R+U+Q(1)+C(1)+SafeText=20+40+20+20+40=140`|1.|
|`empty-array-backing`: public check|`N=20`|0; inline root.|
|`empty-map-backing`: public check|`N=20`|0; exact zero pair obligations included.|
|`array-one`: borrowed strict `81 00`|`2N=40`|0; owned adds `Q(32)=20`, reaching 60 W and 32 bytes.|
|`map-one`: borrowed strict `a1 00 01`|`3N=60`|0; owned adds `Q(64)=20`, reaching 80 W and 64 bytes.|
|`map-two`: borrowed strict `a2 00 00 01 00`|`5N+C(1)=100+20=120`; `C(1)` compares the adjacent encoded keys.|0; owned adds `Q(64)+Q(128)+C(64)=20+20+20=60`, reaching 180 W and 64+128=192 bytes.|
|`indefinite-bytes`: transport `5f 41 61 ff`|`3N+R+Q(1)+C(1)+FinishBytes=60+20+20+20+20=140`|1 byte.|
|`indefinite-bytes-replaced`: transport `5f 41 61 41 62 41 63 ff`|Heads `5N=100`, resident checks `3R=60`, growth requests `Q(1)+Q(2)+Q(4)=60`, growth moves `C(1)+C(2)=40`, chunk copies `3C(1)=60` and replacement `NatC+Q(3)+C(3)+NatC=80`: 400 W before the final comparison.|1+2+4+3=10 bytes; length 3 differs from grown capacity 4, so FinishBytes takes its replacement path.|
|`indefinite-array`: transport `9f 00 ff`|`3N+Q(32)=60+20=80`|32 bytes; empty indefinite map `bf ff` is `2N=40` W and 0 bytes.|
|`stack-first`: first encountered nested continuation|`Q(128)=20`|128 bytes; no release action.|
|`nested-backing`: public outer check of `81 81 00`|`3N+Q(128)=60+20=80`|128 temporary bytes, plain disposal included.|
|`decoder-count-check`: definite array or map head|Included in `H=N=20`; no separate comparison or map multiplication admission.|0; no full token walk.|
|`nested-reading`: borrowed prefix `81 81 00`|`3N+Q(128)=80`|128 semantic continuation bytes.|
|`owned-bytes-a`: accounted prefix `41 61`|`H+R+Q(1)+C(1)+FinishBytes=20+20+20+20+20=100`|1 byte; returned Value has no disposal-only loan or close W.|
|`owned-empty-payloads`: accounted prefixes `40` and `60`|Bytes `H+R+FinishBytes=3*20=60`; text `H+R+U(0)+SafeText(0)=20+20+40+40=120`|0; neither payload has a request or a copy.|
|`validate-array-one`: whole-input validation of `81 00`, visitor without work of its own|`2N+2*visitor+NatC=40+40+20=100`|0; the child's call precedes its parent's. Trailing input `00 00` refuses after `N+visitor+NatC=60` W.|
|`owned-payload-refusal`: same prefix, request refused|`H+R=20+20=40` spent; the next `Q(1)=20` does not fit and debits nothing.|0 request bytes; partial plain value storage is disposed under included work.|
|`owned-nested`: accounted prefix `81 81 00`|`3N+Q(128)+Q(32)+Q(32)=60+20+20+20=120`|192 bytes: semantic continuation and two one-slot arrays.|
|`owned-scalar`: accounted prefix `00`|`N=20`|0; no retained disposal quote.|
|`owned-empty-array`: accounted prefix `80`|`N=20`|0; no item request or close action.|
|`reserved-array-disposal`: prepared nested array transfer|`N=20` for transfer, then 0 additional W for ordinary disposal.|0 additional request bytes.|
|`indefinite-child-backing`: `81 9f 00 ff`|`4N+Q(128)=80+20=100`|128 bytes; empty-map child `81 bf ff` has `3N+Q(128)=80` W.|
|`indefinite-string-backing`: `81 5f 41 61 ff`|`4N+R+Q(128)=80+20+20=120`|128 bytes; opaque chunk payload is not copied.|
|`dangling-map-backing`: `81 bf 00 ff`|`4N+Q(128)=80+20=100`|128 bytes; malformed break after key.|
|`missing-break-backing`: `81 9f 00`|`4N+Q(128)=100`|128 bytes; missing next head is malformed.|
|`wrong-chunk-backing`: `81 5f 01 ff`|`3N+Q(128)=80`|128 bytes; wrong-major chunk ends before break.|
|`transport-map-descending`: `a2 61 62 00 61 61 01`|`5N+2*(R+U+Q(1)+C(1)+SafeText)+2Q(pair)+C(64)+C(64)+20+60=100+280+40+40+80=540`|194 bytes: keys 1+1, pair capacities 64+128; result sorted `a,b`.|
|`transport-map-ascending`: `a2 61 61 00 61 62 01`|`5N+280+2Q(pair)+C(64)+20+80=100+280+40+20+100=540`|194 bytes; terminal search replaces the descending suffix shift.|
|`transport-map-duplicate`: `a2 61 61 00 61 61 01`|`4N+2*(R+U+Q(1)+C(1)+SafeText)+Q(64)+20+60=80+280+20+80=460`|66 bytes; second value and pair request are skipped.|
|`transport-search-length`: one existing key|Unequal lengths: candidate plus natural comparison `20+20=40` on insertion-before, and a miss adds terminal 20 for 60 W. Equal one-byte lengths add byte comparison 20, yielding 60 W on hit or insertion-before and 80 W on a miss.|0.|
|`transport-insertion`: completed pair|First pair request `Q(64)=20`; before one pair with full growth and suffix shift: `Q(128)+C(64)+C(64)=60`; at end `Q(128)+C(64)=40`.|Respectively 64 or 128 new logical bytes.|
|`decoder-short-count`: `82 00`|`H=20`|0; malformed lower bound before child.|
|`decoder-truncated-child`: `82 00 18`|`3N=60`|0 borrowed; owned first append adds `Q(32)=20`, reaching 80 W and 32 bytes.|
|`tag-borrowed`: strict `c0 00`|`2N=40`|0; owned adds `Q(32)+C(32)=40`, reaching 80 W and 32 bytes.|
|`simple-extended`: major 7 argument 32|No suffix beyond its `H=20`.|0; illegal argument refused within H.|
|`float-half`: strict half 1.0|`H+widen+reduce+width+bits=5*20=100`|0; transport finite route uses `H+widen+finite+reduce=4*20=80` W.|
|`stream-open`: received 2, End false, claim 3|`N=20`|0; Incomplete.|
|`stream-short`: received 2, End true, claim 3|`N+NatC=20+20=40`|0; malformed; equal counts also cost 40 W.|
|`prefix-backed`: declared 2, available 3|`N+NatC=40`|0; reversing operands returns malformed after the same 40 W.|
|`borrow-transfer`: already checked slice|`N=20`|0; no payload scan.|
|`bytes-transfer`: length and admitted capacity 3|`N+NatC=20+20=40`|0 new bytes; logical capacity 4 or incompatible physical capacity refuses after the same 40 W.|
|`foreign-reservation-transfer`: foreign account or lane|0 W; identity preflight precedes N.|0; unchanged input and both accounts, Unsupported `reservation-lane`.|
|`text-transfer`: length/capacity 1, payload `61`|`N+NatC+U+SafeText=20+20+40+40=120`|0 new bytes; invalid `ff` ends after 80 W; capacity mismatch ends after 40 W.|
|`transfer-physical-capacity`: logical length/capacity 1, physical capacity 2 or wider|40 W through `N+NatC`, independent of physical width.|0; `IncompatibleBacking` keeps input and proof.|
|`transfer-logical-wide`: length 1, admitted capacity `2^32`|`N+NatC=40`; both normalized spans fit one block.|0; logical mismatch refuses before physical inspection.|
|`safe-text-a`: one-byte safe pass|`V(1)=40`|0; one whole-pass admission.|
|`array-transfer`: reserved array|`N=20`|0; no element traversal at transfer.|
|`empty-map-transfer`: reserved map length zero|`N+NatC=40`|0; nonempty map refuses after the same 40 W.|
|`key-equal`: adjacent one-byte encoded keys|`C(1)=20`|0; equality rejects duplicate.|
|`first-byte-growth`: empty byte buffer needs first slot|`Q(1)=20`|1 byte; plain disposal included.|
|`growth-series-five`: five unit appends to byte buffer|`4Q+3C=4*20+3*20=140`|Capacities 1,2,4,8 request 15 bytes; occupied moves are 1,2,4 bytes.|
|`bytes-refit-three`: length 3, logical capacity 4|`NatC+Q(3)+C(3)+NatC=4*20=80`|3 additional bytes; incompatible new backing refuses after the same logical prefix.|
|`counter-wide`: work spent `2^64-1`, next node|`N=20`|0 logical request bytes from private counter growth; the next node also costs 20 W.|
|`carrier-encode`: the 140-byte carrier of (`ex:execution:account-exhaustion-example`)|`30N+V(140)+Q(140)+V(140)=600+40+20+40=700`: 30 items, validation, output request and emission.|140 bytes; a report reservation spends the same.|
|`carrier-decode`: the same 140 octets|`30N+V(140)+N=600+40+20=660`; the last `N` is the end-of-input check.|0; counters and phase borrow the input.|
|`carrier-long-phase`: the same counters and a 1,025-octet phase|`111+22+3+1025=1161` octets, two blocks: encoding `600+80+40+80=800`, decoding `600+80+20=700`.|1,161 bytes for encoding, 0 for decoding.|
|`declared-two-pages`: 2,048 octets, declared end before admission|`120+120+20=260` W for source delivery and End.|Transfer buffer requests 1,024 logical bytes separately at 20 W; a separately prescribed full copy adds `20*B(2048)=40` W.|
|`unknown-two-pages`: same octets, no declared end|`120+120+120=360` W; the last 120-W action returns End.|The source question supplies no extent before receive admission; a short final page still has its separate End action.|

**Caveat (Unconverted completion boundary)** · `cav:execution:allowance-guide-bridge-finish` The Serde slice bridge is not a converted route in this guide. Its roots/open/valid completion logic has no price inferred from the codec value reader: its operation owner must prescribe the logical check actions and admission order before a common-account bridge vector is acceptance evidence (`dec:execution:account-operation-traces`), (`dec:execution:allowance-guide-legacy-routes`).

**Algorithm (Flat array capacity arithmetic)** · `alg:execution:allowance-guide-array-capacity` For whole-input reading of a flat definite array of `n` one-byte unsigned children, `256 <= n <= 65535`, the borrowed trace is its array and child nodes plus the final input comparison: `20*(n+1)+20=20n+40` W, with no request. On the owned route let `k=ceil(log2(n))`. Value-slot capacities `1,2,...,2^k` request `32*(2^(k+1)-1)` logical bytes; each of the `k+1` capacity requests costs `20*B(32*2^j)` W, and each occupied move at growth `j>=1` costs `20*B(32*2^(j-1))` W. The exact owned total is `20n+40 + 20*sum(j=0..k,B(32*2^j)) + 20*sum(j=0..k-1,B(32*2^j))`. At `n=9058`, `k=14`, requests total `32*32767=1,048,544` bytes, capacity W is `20*(6+2+4+8+16+32+64+128+256+512)=20*1028=20,560` and move W is `20*516=10,320`, so the total is `181,200+20,560+10,320=212,080` W. A public token walk adds its own trace; a default work ceiling does not refuse this isolated flat-array trace at either 9,058 or 65,535 children (`dec:cbor:account-full-backing`), (`alg:execution:allowance-guide-growth-trace`), (`dec:execution:account-value-disposal`).

**Table (Refusal vectors at admission)** · `tab:execution:allowance-guide-refusal-vectors` For any serial action `i` with preceding spent `P`, prior held work `K` and complete price `w_i`, a work ceiling `P+K+w_i-1` refuses that admission without debit; an exact `P+K+w_i` ceiling admits it. Apply this to each individually admitted octet block and each whole natural, request or node action (`dec:execution:account-admission-spend`), (`def:execution:account-primitive-blocks`).

|Named boundary|One-short ceiling and expected prefix|
|--------------|-------------------------------------|
|`head-cut`|19 W refuses the first 20-W H with spent 0; 20 W admits it and an unstarted permit still leaves 20 W spent.|
|`bytes-transfer-cut`|19 W refuses N with spent 0; 39 W admits N then refuses the 20-W logical comparison, retaining 20 W and the unchanged input.|
|`text-transfer-cut`|At ceilings 19, 39, 79 and 119 W, refuse respectively N, comparison, first validation block and safe pass, retaining 0, 20, 40 and 80 W.|
|`copy-block-cut`|For a 1,025-byte two-block copy, 39 W admits its first 20-W block then refuses the second; the typed move has not begun and no request is added by the copy.|
|`allocation-byte-cut`|With a 2-byte allocation ceiling, after an admitted H and R of 40 W the next Q(3) refuses with 40 W spent and zero request bytes.|
|`request-layout`|An admitted Q(c) whose exact request is unexpressible commits `20*B(c)` W, then returns RequestLayout before allocation; it has no acquired backing or physical-failure recovery.|
|`depth-cut`|At a child node proposed at depth `d`, a depth ceiling `d-1` refuses before its 20-W admission; prior nodes and requests remain spent.|
|`nested-depth-cut`|For public `81 81 00` with depth ceiling 2, the outer and inner nodes and the encountered 128-byte stack request spend `20+20+20=60` W and 128 request bytes; the grandchild node refuses without debit.|
|`typed-request-cut`|A first Q(32) with allocation ceiling 31 refuses without request delta or work debit; completed child heads remain spent.|
|`fork-join-cut`|Two-child setup spends 60 W; ceiling 99 refuses its 40-W J reservation with no child issued.|
|`carrier-cut`|For the 140-byte carrier, 699 W refuses the last item's node of encoding with 680 W spent, and 659 W refuses the end-of-input check of decoding with 640 W spent. An allocation ceiling of 139 bytes refuses the output request with 60 W spent and zero request bytes.|
|`declared-End-cut`|Two admitted content pages spend 240 W; ceiling 259 refuses the 20-W known End, while 260 admits it.|
|`unknown-End-cut`|Two admitted content pages spend 240 W; ceiling 359 refuses the 120-W unknown-End receive, while 360 admits it.|

**Verification (Trace evidence boundary)** · `verif:execution:allowance-guide-trace-evidence` The literals are hand-derived schedule expectations, not executed codec evidence. Check each node and octet-block admission with exact and one-short ceilings, including early invalid UTF-8, nested definite and indefinite structure, key search and sorted insertion, logical capacity mismatch, deterministic incompatible backing, RequestLayout before allocation and reserved-input custody. Compare declared and unknown End source questions at the separate 260-W and 360-W subtotals; host fragments and polls change neither. Check plain owned disposal in stored order with no later debit or accounting loan, and real closing only for declared obligations with prepaid checkpoint authority. Check the two-child 100-W fork and join, direct zero-W owner promotion, exact wide counts without private-growth debit, and report enlargement without productive restart. Actual package, adapter and lifetime evidence remains with its named owners (`verif:execution:account-concrete-controls`), (`verif:execution:account-retained-disposal`), (`verif:execution:account-parallel-delivery`), (`open:execution:account-guide-evidence`), (`open:execution:account-adapter-evidence`).

## Proof obligations and controls · `sec:execution:allowance-guide-proof`

**Argument (Ownership and failure precedence)** · `arg:execution:allowance-guide-proof` The admission linearization point precedes the action; the lease transfer point precedes taking responsibility for a real external or semantic obligation; the extent verdict follows its backed comparison. A refused admission debits nothing and preserves prior custody. A completed missing-backing finding cannot be replaced by a later request refusal. A started logical request or resolver call retains its charge and may return its own request-determined or adapter cause; failed memory supply has no library outcome. Cancellation or refusal of the next prescribed admission under the operation's bounded account reports incompletion and retains only completed findings under that account; it cannot publish a partially sealed subject (`dec:execution:account-admission-spend`), (`dec:execution:account-host-allocation`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`def:cbor:extent-refusal-precedence`).

**Argument (Assertions and controls)** · `arg:execution:allowance-guide-assertion-intro` Implementation assertions apply only to adopted invariant routes; each requires an adjacent valid case and a deliberately broken case that reaches that exact predicate. The following table assigns their intended code boundary and evidence (`rule:practice:assertion-labels`), (`rule:practice:invariant-adoption`).

**Table (Assertion routes)** · `tab:execution:allowance-guide-assertions`

|Region|Invariant and predicate|Valid neighbour|Broken control|
|------|-----------------------|---------------|--------------|
|`account.rs` admission|(`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`): admitted spent plus held plus next cost stays within each bounded ceiling|exact-ceiling primitive|inject one-short ceiling before action; assertion test reaches the checked sum|
|`account.rs` latch|(`inv:execution:exhaustion-cannot-masquerade-as-completion`): no productive permit under the latched account after its failure|prepaid close after refusal|attempt a zero-delta productive permit after latch|
|`extents.rs` result|(`inv:composition:availability-and-completeness-claims-remain-honest`): checked extent has completed backing proof|backed small string|truncate the payload after the head and attempt checked construction|

**Argument (Selected paths)** · `arg:execution:allowance-guide-case-intro` The cases below choose independent literal inputs and expected observations, not a recomputation of the implementation's own arithmetic. The codec test battery and package-local recorder own the codec and account cases. A case whose support names a source owner or a lane-aware provider instantiates the common account controls at that owner's actual account boundary, consuming this account, and records a missing binding as its prerequisite rather than a guessed expectation (`verif:execution:account-focused-controls`), (`verif:testing:design-account-controls`), (`prin:practice:review-confidence`).

**Table (Focused path to case)** · `tab:execution:allowance-guide-cases`

|Case and input|Path and expected observation|Support and limit|
|--------------|-----------------------------|-----------------|
|`selection-node`: zero state, one structural action|absent selects defaults; bounded 20 admits exactly and can complete, 19 refuses the next prescribed admission before action, zero refuses, unbounded and sufficient bounded produce 20 W|`AccountProbe` primitive trace; real account, no CPU-time claim|
|`wide-count`: exact counters above 64 bits and a one-block data-natural operation|the data operation quotes 20 W for comparison or addition and 40 W for multiplication; private counter representation contributes no separate work or request|real account and exact Count round trip|
|`one-latch`: two phases individually affordable but jointly one short|one cumulative refusal, zero-delta next admission refused, resolver recorder observes no new call|`AccountProbe` and resolver-call hook; excludes resolver-internal work|
|`close-after-stop`: resource acquired with quoted abort|the account refuses its next prescribed productive admission, then only its previously admitted close remains; spent and held differ in snapshot|account lease and package-local close event; no delivery guarantee|
|`close-checkpoint`: real retained obligation released before or after its declared checkpoint|identical spent and held at that checkpoint; a failed late release retains the actual obligation|account lease, receiving lane and predecessor/occurrence trace; no completion claim from physical drop|
|`release-recorded-contradiction`: a successful physical outcome recorded before its release permit completes|`failed(&mut self, cause)` returns `Err(InvalidState)` without charge, stop or replacement of the recorded success; a matching `succeeded` also returns `InvalidState`; `complete_recorded` returns `Ok(None)` and settles once; any later signal or completion returns `Duplicate`. With a recorded failure instead, both signals return `InvalidState` and `complete_recorded` returns `Ok(Some(stop))` selecting the retained closing cause, with capacity and the remaining obligation kept; without a recorded outcome `complete_recorded` returns `InvalidState`|the same retained reservation and mutable release permit, with unchanged capacity and cause after each refused signal (`dec:execution:account-release-signals`)|
|`carrier-wide`: the example carrier with explicit bounded origin, limit `2^72`, work spent `2^72-1` and attempted 20, under the producing revision|151 octets with minimal big-endian counters round trip for 700 W encoded and 660 W decoded; decoding refuses a leading zero or an inconsistent dimension as Malformed, and encoding refuses an unbounded selection as Nonconforming without a byte offset|fresh lane and report reservation, with expected fields derived from (`listing:execution:account-exhaustion-cddl`) and boundaries from (`verif:execution:account-carrier-entries`); encoding attempt may fail separately|
|`resident-truncation`: `5a ff ff ff ff`|enough work yields malformed before payload allocation; insufficient head work yields exhaustion|actual accounted reader and allocation recorder|
|`container-prefix-stream`: short nested container, truncated prefix, streamed short payload|completed missing backing is malformed; early exhaustion remains exhaustion; a short received count is malformed only at end of input|actual iterative walk and count-only stream check; source pulls and remote I/O time excluded|
|`request-layout`: backed input and a logical capacity unexpressible by the host interface|the admitted request keeps its full 20 W per logical block and returns RequestLayout before allocation, preserving input custody|actual account request and deterministic request-interface boundary|
|`finite-ending`: an admitted finite action reaches its configured non-progress attempt bound with partial content|ActionEnded retains the partial owner, starts no further action and claims no completed page or exhaustion|source owner, account recorder and the admitted-action binding awaited under (`open:execution:account-speculative-capability`); host attempts do not create charged occurrences|
|`speculative-diagnostic`: a prescribed speculative action returns an independent operational stop|prescribed charges and fixed content remain; a diagnostic occupies its prepared slot without an account-wide stop|Lane-aware provider under (`open:execution:account-speculative-capability`).|
|`serial-successor`: a required serial step follows a result with speculative descendants|successor admission waits for the preceding account to settle; a refused admission under that same account prevents it in every permitted arrival order|fork envelope and settled-account comparison; fixed content retains its earlier handoff|
|`logical-delivery`: one prescribed page fragmented or polled differently|one page charge and identical logical capacity and copy blocks; incomplete page remains incomplete|admitted source adapter; physical polls and fragments select no charge|
|`reuse-default`: the same decoding question repeated in one process after warm or cold allocator history and with or without spare buffers|the full trace and an identical account in every repetition, because the codec declares no repeated-use action|logical trace comparison, not allocator or cache telemetry|
|`fork-join`: two declared children with zero local deltas|fork spends 60 W with its roster and join spends its prepaid 40 W, ending at 100 W; neither creates a metadata request or release charge|real Lane and Fork capabilities with declared roster, account recorder and child completion|
|`owned-reader`: an accounted owned-data reader returns a plain Value from a selected Lane|the caller can use and dispose of the Value without an account loan or later work charge; a prefix result separately borrows its input and exposes consumed length and remaining input; a refusal retains the actual partial owner|compile and runtime evidence for the distinctly named accounted readers and their accessors|
|`borrowed-validation`: canonical input with a checked item and a trailing-byte refusal|`validate_canonical_bytes_accounted` supplies provisional `CanonicalItem` loans through the selected lane and returns success only after whole-input checking; each visitor call admits 20 W, the visitor's declared work is admitted separately and the old validation entry retains its former account|actual shared grammar path, item fields, head/text vector and refusal prefix|
|`reserved-transfer`: each reserved bytes, text, array and empty-map transfer|an acquired logical reservation and its original child authorities construct `ReservedBuffer`; the result exposes its converted payload and original proof; refusal returns the actual input owner and cause, while ordinary memory disposal adds no later charge|actual accounted transfer route and recorder, with logical and physical capacity controls; a raw `Vec` cannot claim the reserved trace|
|`retained-real-obligation`: a real external or semantic obligation crosses child completion and join|the original record survives to its receiving checkpoint without revising child deltas; pending or failed close returns the actual owner, and dropping authority does not certify checked finish|borrowed lease and stable reservation record; owned escape requires provider qualification|
|`deep-iterative`: fixture beyond prior 128 and 256 guards|sufficient bounded and unbounded paths complete on a small-stack thread; explicit smaller depth refuses|real traversal plus static path audit; does not prove all adapter paths|

**Verification (Selections)** · `verif:execution:allowance-guide-selections` The implementation change uses the `test-cbor-profiles`, `test-cbor-profiles-release` and `test-cbor-account` steps of `ci/check.sh` in their qualified environment. The `test-document-declarations` and `test-document-declarations-release` steps apply where the converted route reaches them. The package owner puts focused tests in its existing test modules, so no new test target is needed. No guide command here is an executed code result. The detached syntax-provider witness uses its selected manifest without a CBOR or execution edge and actually reads, writes, refuses and closes through its provider. Ordinary tests and mocks do not prove absence of all finite caps or independently bounded callback internals (`impl:execution:account-entry-batteries`), (`dec:testing:design-text-provider`), (`dec:transport:foundation-readiness-notices`).

**Decision (Separate conversion of shared legacy routes)** · `dec:execution:allowance-guide-legacy-routes` The existing `Value::from_transport_bytes`, `Value::from_canonical_bytes`, `Value::from_canonical_prefix` and `Value::validate_canonical_bytes` keep their present signatures and account. Their callers in the codec, `pn-envelope`, `pn-document` and `pn-interchange` stay on that route; none is silently charged through the new account. The selected-lane entries are `from_transport_bytes_accounted`, `from_canonical_bytes_accounted`, `from_canonical_prefix_accounted` and `validate_canonical_bytes_accounted` in (`listing:execution:allowance-guide-retained-returns`). The existing `Bytes::take_reserved`, `Text::take_reserved`, `Array::take_reserved` and `Map::take_empty_reserved` likewise keep their signatures as the caller-owned ownership moves of (`cav:execution:allowance-guide-source-traces`); the accounted transfers are `take_reserved_bytes`, `take_reserved_text`, `take_reserved_array` and `take_empty_reserved_map`. Where (`sig:execution:account-retained-return-interface`) and (`verif:execution:account-retained-binding`) name the converted owned-data reader and reserved-transfer routes, and where the `decode.rs` rows of (`tab:execution:account-conversion-inventory`) require replacement, this guide renders them by those accounted entries and the walk behind them; the existing entries are not converted routes and claim no common account. The Accounting design owner and `pn-cbor-serde` package owner own the separate common-account bridge/encoding conversion of the slice bridge (`de.rs`), Serde encoder (`ser.rs`), stream encoder (`stream.rs`), canonical key comparison (`key.rs`) and length plan (`count.rs` `LengthPlan`). Each retains its documented limits, work counts and `frame.rs::Account` until that conversion supplies its own operation traces. The bridge completion example is only a future trace illustration, not a converted route or readiness claim; arbitrary Serde callbacks and source/sink adapters need their own admissions. New `Count` functionality may coexist in `count.rs` without converting `LengthPlan`. Those routes remain outside the cap-free facility until their separate conversion (`impl:execution:account-conversion-order`), (`dec:transport:foundation-readiness-notices`), (`dec:transport:stable-identities`).

## Files and integration requests · `sec:execution:allowance-guide-integration`

**Decision (Source ownership)** · `dec:execution:allowance-guide-files` `pn-cbor-serde` owns implementation in `packages/cbor-serde/src/count.rs`, `src/account.rs` and `src/extents.rs`, the accounted entries in `src/decode.rs` and `src/value/budget.rs`; the shared `frame.rs` users retain their separate conversion boundary (`dec:execution:allowance-guide-legacy-routes`), and its package-local `src/test_support.rs` recorder and focused tests. This guide alone changes `docs/guides/allowance-extents.md`. Cross-package adapters, operation-context wiring and higher-package traversal conversions remain with their owning packages and require the account contract accepted here before they import it (`dec:execution:accounting-package-ownership`), (`impl:execution:account-conversion-order`).

**Decision (Package integration)** · `dec:execution:allowance-guide-package-integration` `packages/cbor-serde/src/lib.rs` exports `account` under `any(feature = "serde", feature = "value")` and public `extents` under `value`, as fixed by the concrete design. Its private `count` module has the same gate as `account`, which re-exports `Count`, while `LengthPlan` stays under `serde`. The Serde-only routes keep their gates until their separate conversion. The existing `test-support` feature and `src/test_support.rs` gate host the package-local recorder; no shared-support dependency or new feature is implied, and no `packages/cbor-serde/Cargo.toml` edit is requested (`dec:execution:account-concrete-interface`), (`dec:execution:allowance-guide-legacy-routes`), (`dec:testing:design-files`).

**Decision (Repository integration)** · `dec:execution:allowance-guide-repository-integration` Repository integration records the accepted guide revision by its commit id in `docs/design/transport-design-status.md` under (`rule:practice:completion-record`), appends (`guide:execution:allowance-extents`) to the design-material cell of (`tab:transport:implementation-gaps`) for (`rule:execution:caller-allowance-and-fallback`), (`rule:execution:counted-library-work`), (`rule:execution:no-calls-after-exhaustion`) and (`rule:execution:distinct-exhaustion-error`), and appends `docs/guides/allowance-extents.md` to the fixed roster of the `markdown` step in `ci/check.sh`. The `test-cbor-account` step of that script runs the package with `test-support` selected, and the `test-cbor-profiles` and `test-cbor-profiles-release` steps run it without. Implementation and readiness evidence is recorded by its actual commit id; the guide asserts neither passing code nor a root manifest or lock edit for this facility (`dec:testing:design-files`), (`rule:practice:completion-record`).

**Argument (Compatibility and joins)** · `arg:execution:allowance-guide-compatibility` The common account gives converted routes their own root selection, typed failure categories and edition-0 schedule. `TransportLimit` and overflow-as-limit behavior do not alias typed exhaustion, malformed or request-determined host-resource failures. The edition-0 schedule can change at any pre-stable revision without a new edition, and from stable a changed schedule takes a new edition (`def:execution:account-schedule-identity`), (`dec:transport:stable-identities`). The v0 default ceilings may change at any revision, before or after stable, without changing `defaults_v0`, `DefaultsV0` or any edition; a caller that needs fixed ceilings supplies them with `Some(Bounded(c))` (`dec:execution:account-default-selection`). Map acceptance and sorted transport construction follow (`dec:cbor:account-transport-map-transition`). CDDL, SDL, document and execution adapters consume the account contract with their own grammar and policy; the codec does not import their test support. The existing `test_support` functions `clear`, `fail_next`, `calls` and `accounted`, and the crate-private `requested` called from `src/encode.rs`, remain on the old route until their users move to the account recorder's logical sites, because `pn-document` tests and codec encoding budget tests call them; each user's package owner removes its use in its own change (`impl:execution:account-conversion-order`). Readiness evidence identifies supported routes and features (`dec:transport:foundation-readiness-notices`).

## Open conditions and evidence · `sec:execution:allowance-guide-open`

**Open Question (Remaining account guide bindings)** · `open:execution:allowance-guide-api` The common count, context, permit, closing lease, report, failure and recorder surface is frozen by (`sec:execution:account-concrete-interface`), (`sig:execution:account-error-interface`), (`sig:execution:account-recorder-interface`) and (`dec:testing:design-recorder-storage`), and the carrier entries by (`listing:execution:account-carrier-types`). The public extent seam and grammar ownership are frozen by (`sig:cbor:account-extent-interface`) and (`dec:cbor:account-extent-seam`). The listings transcribe those contracts; (`sig:execution:allowance-guide-external-allocation`) describes the logical admission and recorder site binding of (`dec:execution:account-external-sites`). Fork and join are fixed in (`dec:execution:account-lane-sequences`); direct owned promotion is fixed in (`dec:execution:account-owned-closing`). Plain codec results and proof-bearing reserved transfers are rendered here, while actual external or semantic obligations use (`dec:execution:account-retained-binding`). Unresolved: A sendable account owner and capabilities are specified and qualified. Settles with (`open:execution:account-sendable-capability`). No consumer constructs an action identity itself (`def:execution:account-action-ending`). Unresolved: The admitted-action binding that alone issues an `ActionId`, the handle of an ended action, lane-aware action-local diagnostics and account-only completion are declared. Settles with (`open:execution:account-speculative-capability`). Unresolved: `PrimitiveCost::proposed_depth` is excluded from closing and reporting settlement calls, or its values and effect there are stated; until then no caller infers a held depth from those signatures. Settles with (`open:execution:account-settlement-depth`). Unresolved: The direct local owned provider is qualified against the applicable toolchain and lifetime evidence. Settles with (`open:execution:account-owned-promotion`). Unresolved: Actual retained owners for real obligations have compile, runtime and applicable Miri evidence through their closing checkpoints. Settles with (`open:execution:account-retained-owner-lifetime`).

**Decision (Fixed codec sequences)** · `dec:execution:allowance-guide-fixed-sequences` The accounted value-reader, extent, transfer and counter operations have fixed traces and vectors. Public full backing, incremental decoder backing, separate temporary backing storage, indefinite children and sorted transport insertion are specified; existing reader, validation and transfer entries and shared `frame.rs` users retain their own account until their owning conversion. Plain owned-data readers need no accounting lifetime solely for disposal; reserved transfers preserve their original proof, and real external or semantic obligations use retained authority (`sig:execution:allowance-guide-retained-returns`). Holder records apply only to actual real obligations. Plain disposal is included in creation, while real closing work is prepaid; lane identity preflight preserves custody (`dec:execution:allowance-guide-retained-access`), (`alg:execution:allowance-guide-retained-close`), (`alg:execution:allowance-guide-transfer-traces`). Typed prices are portable logical constants, independent of compiler layout (`dec:cbor:account-full-backing`), (`dec:execution:account-logical-layout`), (`rule:cbor:allowance-guide-backing-reuse`), (`alg:cbor:allowance-guide-backing-buffer`), (`alg:cbor:allowance-guide-indefinite-backing`), (`dec:execution:allowance-guide-legacy-routes`), (`tab:execution:allowance-guide-sequence-vectors`). Actual implementation evidence remains separate under (`open:execution:account-guide-evidence`), and the owned provider has separate qualification under (`open:execution:account-owned-promotion`); other adapters retain their owners under (`open:execution:account-adapter-evidence`).

**Open Question (Readiness evidence)** · `open:execution:allowance-guide-readiness` Carriage of the distinct exhaustion carrier in a higher response follows (`dec:evidence:records-exhaustion-carrier`); the codec's standalone carrier and backed extents do not depend on combined-report encoding. Unresolved: Actual account implementation and focused results establish the 20-W node, 100-W fork and join, 260-W declared and 360-W unknown End traces, prepaid real closing, exact counters, iterative owned and borrowed paths, failure formatting, plain disposal and exact supported routes. Settles with (`open:execution:account-guide-evidence`). Unresolved: Source, observation and grammar adapters have qualified incremental or justified atomic costs. Settles with (`open:execution:account-adapter-evidence`). These evidence conditions prevent a code-readiness claim; the guide states its contract independently (`dec:transport:foundation-readiness-notices`).

**Caveat (Further tests)** · `cav:execution:allowance-guide-backlog` Extended random grammar combinations, sustained reservation churn and broad concurrent interleavings can be proposed in the existing testing backlog after the focused paths run: they could expose an unexamined traversal, retention or permit-order failure, while current selected vectors cover only named paths. Their trigger is a new affected route or a failure pattern in focused evidence, and their owner is the affected package owner. They cannot replace required exact vectors, returned adapter controls or the static cap audit (`def:testing:deferred-test`), (`verif:execution:account-focused-controls`).

**Verification (Separate evidence)** · `verif:execution:allowance-guide-record` This interface is compared with Accounting, Foundation and its immediate testing consumers, and the repository completion record identifies the accepted guide revision. Code inspection compares implemented declarations, charge paths, ownership and gates with that revision. A clean label check or an accepted guide does not establish passing code; the status entry records each result by its own commit id and label (`rule:practice:commit-writer`), (`gate:practice:commit-publication`), (`prin:practice:review-confidence`).
