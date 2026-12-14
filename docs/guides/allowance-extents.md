# Cumulative allowance and backed extents · `guide:execution:allowance-extents`

## Interface contract · `sec:execution:allowance-guide-interface`

**Decision (Contract status)** · `dec:execution:allowance-guide-contract-status` This guide specifies the account and extent change in `pn-cbor-serde`; it does not report that its code exists. The Accounting design fixes the common declarations in (`sec:execution:account-concrete-interface`), (`sig:execution:account-error-interface`) and (`sig:cbor:account-extent-interface`), and the listings below transcribe them. Guide-owned renderings of fixed or delegated design contracts are settled by guide acceptance, without a separate policy adoption; only an unresolved semantic choice returns to its owning design. The policy-maker's acceptance role concerns policy and basis text, not routine Rust renderings (`def:practice:acceptance-roles`), (`dec:transport:component-guide-boundary`). The site-hook rendering is fixed in (`sig:execution:allowance-guide-external-allocation`), fork and join order in (`dec:execution:account-lane-sequences`), codec primitive sequences in (`sec:execution:allowance-guide-sequences`), and borrowed retained routes in (`sig:execution:allowance-guide-retained-returns`); the sendable and lane-aware diagnostic interfaces and owned-promotion provider remain unresolved under (`open:execution:allowance-guide-api`).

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

**Signature (Natural and snapshot shapes)** · `sig:execution:allowance-guide-count-proposal` The following frozen public surface transcribes (`listing:execution:account-count-types`). The private representation uses four physical inline `u32` limbs followed by a fallibly grown little-endian `Vec<u32>` when needed; no public machine-sized maximum or sentinel represents infinity. `try_add`, `try_mul` and `try_sub_known` preserve exact arithmetic, with host backing failure distinct from allowance exhaustion. `try_sub_known` is private to known held-credit settlement. `Usage` stores admitted counters and observations, not a second balance. `defaults_v0()` returns the magnitudes of (`tab:execution:account-default-magnitudes`): 67,108,864 W, 256 calls, 33,554,432 allocation-request bytes, 268,435,456 storage-reservation bytes and depth 4,096; as v0 defaults they may change at any revision without changing `defaults_v0`, `DefaultsV0` or any edition (`dec:execution:account-widening-naturals`), (`def:execution:account-observations`), (`dec:execution:account-default-selection`).

**Listing (Count and usage declarations)** · `listing:execution:allowance-guide-count-proposal`

```rust
// pn_cbor_serde::account re-exports Count from the private count implementation.
pub struct Count { /* private normalized inline-or-limb representation */ }
impl Count {
    pub const fn zero() -> Self;
    pub const fn from_u64(value: u64) -> Self;
    pub fn from_be_bytes(bytes: &[u8]) -> Result<Self, CountInputFailure>;
    pub fn cmp_exact(&self, other: &Self) -> std::cmp::Ordering;
    pub fn try_clone(&self) -> Result<Self, HostResourceFailure>;
    pub fn try_add(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub fn try_mul(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub(crate) fn try_sub_known(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub fn write_minimal_be<'a>(&self, out: &mut Vec<u8>,
        permit: &mut ReportPermit<'_, 'a>) -> Result<(), Stop<'a>>;
}
pub enum CountInputFailure { Empty, Nonminimal, HostResourceFailure(HostResourceFailure) }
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
    pub allocation_requests: Count,
    pub storage_requests: Count,
    pub live_buffer_bytes: Count,
    pub peak_buffer_bytes: Count,
    pub schedule_edition: u32,
    pub selection: Selection,
}
pub enum Selection { DefaultsV0, ExplicitBounded, ExplicitUnbounded }
pub fn defaults_v0() -> Ceilings;
```

**Argument (Count boundary)** · `arg:execution:allowance-guide-count-boundary` The `from_u64` constructor supplies up to two logical limbs infallibly, with four physical inline limbs available for administrative carry. Larger operands use fallible arithmetic and prepared failure backing under (`sig:execution:account-count-interface`); physical inline space does not change the logical-width charging threshold. Minimal big-endian bytes are the exhaustion carrier's representation, so parsing rejects empty or leading-zero encodings instead of normalizing a malformed carrier. Reporting bytes require a prepaid reporting permit. Private normalization is essential because logical limb width determines administrative charge; a representation-dependent width would make identical mathematical states charge differently (`alg:execution:account-administrative-charge`), (`def:execution:account-exhaustion-consistency`).

**Signature (Account capabilities)** · `sig:execution:allowance-guide-capability-proposal` The following frozen declarations transcribe (`listing:execution:account-capability-types`), including the release-signal receivers and results of (`dec:execution:account-release-signals`). `Context` uses inline interior state with checked, non-reentrant access, allowing retained leases to borrow the account while later primitives use that same account. A permit is tied to one account and one declared phase; it is neither a copied allowance nor a reset. A closing lease owns only prepaid authority for its resource, and a report reservation owns only prepaid encoding authority. Dropping an unstarted permit releases only its unspent productive hold, while administration and meter-growth charges remain spent; dropping a resource's closing lease records an unsettled obligation. Ordinary resource drop uses the lease's prepaid release authority and retains its outcome until the prescribed accounting checkpoint. `Context::finish` moves final usage and causes after its borrowed capabilities end, and an unfinished obligation cannot certify success. `OwnedAccount::finish` returns its owner while owned closing authority remains. A productive port records a required cause through its selected lane's `fail`, and `Context::fail` is the serial substrate's account-wide binding; action-local speculative diagnostics need the separate binding named below. Reservation custody, lanes and forks, atomic workspaces and owned closing follow their own decisions, which also fix the 512-logical-byte fork group and child records and the 512-logical-byte owner reservation (`dec:execution:account-reservation-custody`), (`dec:execution:account-lane-capabilities`), (`arg:execution:account-lane-capabilities`), (`dec:execution:account-atomic-workspace`), (`def:execution:account-permit-state`), (`dec:execution:account-concurrent-permits`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-owned-closing`), (`dec:execution:account-started-failure`).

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
pub struct Permit<'a> { /* private account loan, identity and admitted hold */ }
pub struct ClosingLease<'a> { /* private account loan, identity and remaining hold */ }
pub struct ReportReservation<'a> { /* private account loan and report hold */ }
pub struct ReportPermit<'r, 'a> { reservation: &'r mut ReportReservation<'a> }
pub struct Stop<'a> { account: &'a Context, slot: FailureSlot }
pub enum ReservationKind { Resident, Nonresident }
pub struct ReservationPermit<'a> { /* admitted request, capacity and close lease */ }
pub struct PendingReservation<'a> { /* started request awaiting backing outcome */ }
pub struct CustodyPermit<'a> { /* admitted content extent and close lease, no request */ }
pub struct RetainedReservation<'a> { /* identity, capacity, kind, state and close lease */ }
pub struct ReleasePermit<'r, 'a> { reservation: &'r mut RetainedReservation<'a> }
pub struct LaneAccount { /* private owned Context and root issuance state */ }
pub struct Lane<'a> { /* private account loan, lane identity and optional owned backing */ }
pub struct LaneRole { pub role: &'static str, pub occurrence: Count }
pub struct ForkPlan { pub children: Vec<LaneRole> }
pub struct Fork<'a> { /* frozen parent, admitted child roster and join reservation */ }
pub struct CompletedLane<'a> { /* unique completed delta and retained obligations */ }
pub struct ForkFailure<'a> { pub lane: Lane<'a>, pub reason: ForkFailureKind<'a> }
pub enum ForkFailureKind<'a> { Outstanding, Stopped(Stop<'a>) }
pub struct JoinFailure<'a> {
    pub group: Fork<'a>,
    pub children: Vec<CompletedLane<'a>>,
    pub reason: JoinFailureKind<'a>,
}
pub enum JoinFailureKind<'a> { InvalidChildren, Stopped(Stop<'a>) }
pub struct AtomicResource {
    pub kind: ReservationKind,
    pub capacity: Count,
    pub close: Counters,
    pub retained_result: bool,
}
pub struct AtomicPermit<'a> { /* full call/workspace hold and prepared state */ }
pub struct AtomicWorkspace<'a> { /* started requests, backing states and close leases */ }
pub struct AtomicCall<'w, 'a> { workspace: &'w mut AtomicWorkspace<'a> }
pub enum AtomicSignalFailure { OutOfRoster, Duplicate, InvalidState }
pub struct OwnedAccount { /* private fallible local shared owner; no public clone */ }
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
    pub fn snapshot(&self) -> Result<OperationFailure, HostResourceFailure>;
}
impl Context {
    pub fn selection(&self) -> Selection;
    pub fn snapshot(&self) -> Result<Usage, HostResourceFailure>;
    pub fn failure(&self) -> Result<Option<OperationFailure>, HostResourceFailure>;
    pub fn fail(&self, cause: OperationFailure) -> Stop<'_>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'_>, Stop<'_>>;
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'_>, Stop<'_>>;
    pub fn hold_report(&self, phase: &'static str, cost: Counters) -> Result<ReportReservation<'_>, Stop<'_>>;
    pub fn reserve_resource(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: Counters) -> Result<ReservationPermit<'_>, Stop<'_>>;
    pub fn admit_custody(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: Counters) -> Result<CustodyPermit<'_>, Stop<'_>>;
    pub fn admit_atomic(&self, phase: &'static str, call: PrimitiveCost, workspace: Vec<AtomicResource>) -> Result<AtomicPermit<'_>, Stop<'_>>;
    pub fn into_owned(self) -> Result<OwnedAccount, Context>;
    pub fn finish(self) -> AccountReport;
}
impl<'a> Permit<'a> {
    pub fn start(self) -> Result<(), Stop<'a>>;
}
impl<'a> ClosingLease<'a> {
    pub fn enlarge(&mut self, cost: Counters) -> Result<(), Stop<'a>>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'a>>;
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a>;
    // Only after physical release and the prescribed checkpoint; retained owners use try_close.
    pub fn close(self) -> Result<(), Stop<'a>>;
}
impl<'a> ReportReservation<'a> {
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
    pub fn into_owned_close(self, owner: &OwnedAccount) -> Result<OwnedClosingLease, RetainedReservation<'a>>;
    pub fn release_permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReleasePermit<'r, 'a>, Stop<'a>>;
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
    pub fn selection(&self) -> Selection;
    pub fn snapshot(&self) -> Result<Usage, HostResourceFailure>;
    pub fn failure(&self) -> Result<Option<OperationFailure>, HostResourceFailure>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'a>, Stop<'a>>;
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'a>, Stop<'a>>;
    pub fn hold_report(&self, phase: &'static str, cost: Counters) -> Result<ReportReservation<'a>, Stop<'a>>;
    pub fn reserve_resource(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: Counters) -> Result<ReservationPermit<'a>, Stop<'a>>;
    pub fn admit_custody(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: Counters) -> Result<CustodyPermit<'a>, Stop<'a>>;
    pub fn admit_atomic(&self, phase: &'static str, call: PrimitiveCost, workspace: Vec<AtomicResource>) -> Result<AtomicPermit<'a>, Stop<'a>>;
    pub fn hold_owned_close(&self, phase: &'static str, cost: Counters) -> Result<OwnedClosingLease, OwnedCloseError<'a>>;
    pub fn fail(&self, cause: OperationFailure) -> Stop<'a>;
    pub fn fork(self, phase: &'static str, plan: ForkPlan) -> Result<Fork<'a>, ForkFailure<'a>>;
    pub fn complete(self) -> Result<CompletedLane<'a>, Lane<'a>>;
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
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<OwnedClosingLease, Stop<'_>>;
    pub fn finish(self) -> Result<AccountReport, OwnedAccount>;
}
impl OwnedClosingLease {
    pub fn failure(&self) -> Option<Stop<'_>>;
    pub fn enlarge(&mut self, cost: Counters) -> Result<(), Stop<'_>>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'_>>;
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'_>;
    pub fn close(self) -> Result<(), OwnedClosingLease>;
}
pub fn admit_resolver_call<'a>(account: &Lane<'a>, phase: &'static str) -> Result<Permit<'a>, Stop<'a>>;
pub fn admit_allocation<'a>(account: &Lane<'a>, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>>;
pub fn admit_storage_reservation<'a>(account: &Lane<'a>, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>>;
```

**Signature (Retained capability binding)** · `sig:execution:allowance-guide-retained-interface` The following frozen additions transcribe (`listing:execution:account-retained-types`). They expose checked final extraction and one physical release signal per retained reservation. A returned stop or close failure keeps the original owner and borrows its retained cause rather than copying it (`dec:execution:account-retained-finish`), (`sig:execution:account-retained-interface`).

**Listing (Retained capability declarations)** · `listing:execution:allowance-guide-retained-interface`

```rust
pub enum ReleaseSignalFailure { Duplicate, InvalidState }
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

**Argument (Capability transitions)** · `arg:execution:allowance-guide-capability-transitions` `admit` computes the primitive and meter growth before productive action, spending administration and performed meter growth at admission; `start` commits the held productive charge once (`dec:execution:account-admission-spend`). A failed admission latches its cause and starts nothing, including on a later zero-delta request. `hold_close` must precede resource acquisition, and `enlarge` must precede growth; a failed enlargement leaves the old resource and close hold intact. Each reservation owner declares its receiving lane, predecessor action or join, occurrence coordinate and ordered closing primitives; spent, held, live, peak and width state change at those checkpoints, regardless of physical release time. Closing after an account-wide stop can settle only existing close authority and cannot call a resolver, continue checking or publish. `hold_report` is optional and grows from checked counter and phase widths before productive widening. `ReportReservation::release` frees unused hold without clearing the latch. A retained value keeps its account and close authority through its declared lifetime; an unfinished release remains an obligation. Every productive port takes `&Lane<'_>`: a serial root consumes its Context into `LaneAccount` and takes `root`, or selects `OwnedAccount` before borrowing and takes `root_lane`; nested calls pass that lane, and a fork passes the selected child or continuation lane. `Context` remains the serial substrate and setup/observation surface; a function holding only `&Context` cannot obtain a productive receiver. The lane selects where a charge is recorded, never its amount or primitive sequence. Exclusive access belongs to a mutable cursor, sink or capability; setup such as probe attachment may borrow Context exclusively before capabilities exist. The checked `RefCell` access ends before host callbacks, and the local capabilities make no sendable promise (`dec:execution:account-shared-borrow`), (`alg:execution:account-before-action`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-capability-limits`).

**Signature (Design-fixed failure classes)** · `sig:execution:allowance-guide-failure-fixed` The Accounting design fixes the eleven failure classes and their payloads, including source, storage, cancellation and finite-action ending. The next frozen listing transcribes (`listing:execution:account-error-types`). Immediate account calls borrow their cause through `Stop`; owned snapshots are fallible copies under (`sig:execution:account-error-interface`). Selection ambiguity remains with the document evaluator under (`dec:cbor:foundation-outcome-carriers`); no domain failure, ActionEnded or completed reference outcome stands in for exhaustion (`rule:execution:distinct-exhaustion-error`), (`def:execution:account-action-ending`).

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
pub struct HostResourceFailure { pub phase: &'static str, pub requested: Option<Count> }
pub struct SourceFailure { pub phase: &'static str }
pub struct StorageFailure { pub phase: &'static str }
pub struct Cancellation { pub phase: &'static str }
pub struct ActionId { /* prepared operation-local logical occurrence */ }
pub struct ActionEnd { pub phase: &'static str, pub action: ActionId, pub bound: Count }
```

**Argument (Failure ownership and carrier)** · `arg:execution:allowance-guide-failure-ownership` A refusal captures the first failed dimension in the design's ID order, its original limit, spent or peak snapshot, held credit, full attempted delta or absolute depth, a prepared phase identifier and any already available location. It is fixed control state and allocates no diagnostic text; wide payload backing is prepared before refusal under (`dec:execution:account-wide-failure-storage`), not allocated by the stopped call. Returned source or storage ownership remains with the operation or its retained close lease until explicit settlement; an attempted reservation that fails leaves its input with the caller. A started resolver or atomic adapter retains its committed charge on failure. Required non-speculative operational failure, combined-operation cancellation and exhaustion latch account-wide; a speculative finite-action ending, host failure or demonstrated supplier violation is retained locally unless it prevents a required value or settlement, in which case it is promoted. A productive port records a required cause through its selected lane's `fail`, and `Context::fail` is the serial substrate's account-wide binding; lane-aware diagnostics and account-only completion remain unresolved below. Closing and reporting keep their separate failure slots (`dec:execution:account-started-failure`), (`open:execution:account-speculative-capability`). Encoding the distinct edition-0 exhaustion carrier is a separate admitted action and uses minimal unsigned big-endian counters under the producing revision's definitions; no report is automatically allocated after a latch (`def:execution:account-exhaustion-form`), (`def:execution:account-exhaustion-consistency`), (`dec:execution:account-partial-findings`).

**Signature (Checked extents and account hooks)** · `sig:cbor:allowance-guide-extent-proposal` The following frozen public seam transcribes (`listing:cbor:account-extent-types`); the account admission hooks are in (`listing:execution:allowance-guide-capability-proposal`). `ExtentCursor` carries a validated immutable position, not a reusable verdict after mutation. `check_resident` and `check_container` return slice-bound checked extents after backing checks. `check_prefix` compares exact magnitudes supplied by the grammar owner and returns no validated-cursor token. `check_stream` returns incomplete until end-of-input. The account hooks reside in `pn_cbor_serde`, with no dependency on shared test-support crates (`alg:cbor:extent-resident-backing`), (`alg:cbor:extent-container-backing`), (`alg:cbor:extent-stream-backing`), (`alg:cbor:extent-prefix-backing`).

**Listing (Extent declarations)** · `listing:cbor:allowance-guide-extent-proposal`

```rust
// pn_cbor_serde::extents, using account::{Lane, Count, Location, Stop}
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
```

**Argument (Extent refusal precedence)** · `arg:cbor:allowance-guide-extent-precedence` A completed resident comparison uses the actual remaining slice length, without `start + declared` overflow. A container walk uses an explicit stack and charges encountered children rather than allocating from the claimed count. A stream's receives and received storage are admitted by its source adapter, and the stream check compares the received count only at end-of-input. A prefix parser retains its original bytes, exact magnitude and consumed length; unsupported grammar and nonminimal spelling retain distinct refusals. Completed missing backing is malformed before an extent-sized allocation, even under unbounded allowance. If admission fails before the check completes, the result is exhaustion; a backed but host-unrepresentable single allocation is a host capacity failure. The checked extent does not itself reserve storage (`def:cbor:extent-refusal-precedence`), (`dec:execution:account-host-allocation`).

**Signature (Account recorder)** · `sig:execution:allowance-guide-recorder-proposal` The test seam extends the existing `pn_cbor_serde::test_support` hook under its existing support feature. The design for testing fixes `AccountProbe::attach(context: &mut Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>`, `snapshot(&self) -> Result<Snapshot, SetupFailure>` and `events(&self) -> Result<Vec<Event>, SetupFailure>`, the `AllocationPlan` methods including `install(&self, probe: &mut AccountProbe) -> Result<AllocationScope<'_>, SetupFailure>`, whose elided lifetime borrows the plan rather than the probe, the `Site`, `Event`, `EventKind` and `Trace::events` vocabulary, and the five `SetupFailure` cases; the next listing transcribes those spellings. The `Snapshot` fields and `SetupFailure` payload follow (`listing:execution:account-recorder-types`), and the storage behind `events` is the safe shared store of (`dec:testing:design-recorder-storage`). The probe retains storage rather than an exclusive borrow of `Context`, and a closed snapshot remains available. The design-fixed allocation sites of this package have owner `pn-cbor-serde` and points `counter-growth`, `value-reserve`, `extent-stack` and `transfer-buffer` (`sig:testing:design-account`), (`def:testing:design-allocation-plan`), (`def:testing:design-events`), (`def:testing:design-setup`).

**Listing (Recorder declarations)** · `listing:execution:allowance-guide-recorder-proposal`

```rust
// pn_cbor_serde::test_support; existing feature test-support
// Fixed by the design for testing; spellings transcribed.
pub struct Site { pub owner: &'static str, pub operation: &'static str, pub point: &'static str }
pub struct Event { pub site: Site, pub ordinal: u64, pub kind: EventKind }
pub enum EventKind { AdmissionRequested, Admitted, ActionStarted, ActionCompleted,
    ActionFailed, HoldCreated, HoldSettled, HoldReleased, RefusalLatched,
    Poll, Wake, Cancel, Close, Drop }
pub struct Trace { /* scenario events; owned snapshots from the probe's safe store */ }
pub struct AccountProbe { /* safe shared recording storage */ }
pub struct AllocationPlan { /* real admitted allocation until one refusal is selected */ }
pub struct AllocationScope<'a> { /* borrows the plan; restores the prior hook on drop */ }
impl Trace {
    pub fn events(&self) -> Result<Vec<Event>, SetupFailure>;
}
impl AccountProbe {
    pub fn attach(context: &mut crate::account::Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>;
    pub fn snapshot(&self) -> Result<Snapshot, SetupFailure>;
    pub fn events(&self) -> Result<Vec<Event>, SetupFailure>;
}
impl AllocationPlan {
    pub fn new() -> Self;
    pub fn fail_at(&mut self, site: Site, ordinal: u64) -> Result<(), SetupFailure>;
    pub fn install(&self, probe: &mut AccountProbe) -> Result<AllocationScope<'_>, SetupFailure>;
}

// Payloads fixed by the Accounting design.
pub struct Snapshot {
    pub usage: crate::account::Usage,
    pub allowance: Option<crate::account::Allowance>,
    pub failure: Option<crate::account::OperationFailure>,
    pub close_failure: Option<crate::account::OperationFailure>,
    pub report_failure: Option<crate::account::OperationFailure>,
    pub closed: bool,
}
pub struct SetupFailure {
    pub kind: SetupFailureKind,
    pub site: Site,
    pub reason: &'static str,
}
pub enum SetupFailureKind {
    InvalidPlan, HookBusy, TraceUnavailable, HostResourceFailure, UnsupportedState,
}
```

**Argument (Recorder boundary)** · `arg:execution:allowance-guide-recorder-boundary` The recorder observes real account state and host request sites; it does not compute a second schedule or acquire productive authority. Trace capacity and fault configuration are prepared before the measured call, and trace overflow fails evidence rather than becoming an empty successful trace. The allocation fault fires after actual account admission and preserves the request charge, input owner and prepaid close hold. The scope restores the prior hook on drop, including unwinding. A standalone syntax provider must be qualified independently; this local recorder cannot certify that provider (`verif:execution:account-focused-controls`), (`cav:testing:design-observation`), (`dec:testing:design-text-provider`).

**Signature (External allocation binding)** · `sig:execution:allowance-guide-external-allocation` The following frozen callable rendering binds (`dec:execution:account-external-sites`) to the account recorder through the selected lane. The production helper belongs to `pn_cbor_serde::account` under its existing account feature gate; the site annotation belongs only to `pn_cbor_serde::test_support` under `test-support`. Product signatures and callers name only production types. The annotation is a synchronous callback scope around a product call, supplying owner and operation; each actual caller-owned allocation boundary supplies its point as a production static string. It is neither another account nor an allocator replacement. A speculative failure requiring an action-local diagnostic still awaits its separate binding; `Lane::fail` supplies the account-wide path for required work. The helper introduces no schedule primitive (`sig:execution:account-recorder-interface`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-started-failure`), (`open:execution:account-speculative-capability`).

**Listing (External allocation call and site scope)** · `listing:execution:allowance-guide-external-allocation`

```rust
// pn_cbor_serde::account; available without test-support.
pub fn request_allocation<'a, T>(
    account: &Lane<'a>,
    phase: &'static str,
    point: &'static str,
    requested: Count,
    request: impl FnOnce() -> Result<T, HostResourceFailure>,
) -> Result<T, Stop<'a>>;

// pn_cbor_serde::test_support; existing feature test-support only.
pub fn with_allocation_site<'a, T>(
    probe: &AccountProbe,
    account: &crate::account::Lane<'a>,
    owner: &'static str,
    operation: &'static str,
    action: impl FnOnce(&crate::account::Lane<'a>) -> T,
) -> Result<T, SetupFailure>;
```

**Algorithm (One admitted host request)** · `alg:execution:allowance-guide-external-allocation` `request_allocation` calls `admit_allocation(account, phase, requested)` once, starts that permit once, then reaches the existing allocation hook immediately before invoking `request` once. It replaces that caller's separate `admit_allocation`/`start` pair; a caller must not perform both. The helper adds no wrapper entry, exit, quote arithmetic, request or adapter charge. The caller has already quoted the request and retained any needed closing authority; requested bytes are the logical amount required by its owning trace, not a second measurement of native capacity. Admission or start refusal skips both fault selection and `request`, records no started host request, and returns the account stop. Once start succeeds, record the started allocation occurrence before consulting the selected host-request fault. A selected fault skips `request`, records `ActionFailed`, and calls `account.fail(OperationFailure::HostResourceFailure(HostResourceFailure { phase, requested: None }))` before returning that stop. The optional magnitude is absent so fault delivery needs no fallible wide copy. A real `Err(cause)` from `request` follows the same failed-action path using that cause; the first latched cause wins. A real `Ok(value)` records `ActionCompleted` and returns it unchanged. The callback is the actual single host allocation request, not additional library traversal or requests hidden behind an allocation permit. Prior resources and their closing authority stay with the caller on refusal; this helper does not settle them or manufacture a new lease. Normal resource drop and later close follow their existing lease contracts (`dec:execution:account-admission-spend`), (`dec:execution:account-started-failure`), (`dec:execution:account-cleanup-reservation`), (`alg:execution:account-before-action`).

**Algorithm (Probe-local site annotation)** · `alg:execution:allowance-guide-allocation-site-scope` `with_allocation_site` first checks that the probe is attached to this live account and that recording/setup is usable, then installs `(owner, operation)` as the external allocation annotation in that probe's existing safe store. A different or closed account is `UnsupportedState`; a conflicting short store borrow is `HookBusy`; incomplete observation is `TraceUnavailable`; setup backing failure is `HostResourceFailure`. An entry refusal returns `Err(SetupFailure)` without invoking `action`. A private guard saves the preceding annotation, releases the store borrow, invokes `action(account)` once and restores the preceding annotation on every exit, including unwinding. Return `Ok(action_result)` unchanged: when the action returns `Result<T, Stop<'a>>`, the outer result distinguishes setup from that exact productive result. The guard owns only hook restoration, not any productive resource or account loan that excludes shared use. No `RefCell` guard crosses either callback. Nested site scopes restore the immediately preceding annotation; they do not reinstall an `AllocationPlan`, clear the account latch or reset occurrence counters. Concurrent or overlapping plan installation remains the setup refusal already specified by the plan contract (`def:testing:design-allocation-plan`), (`dec:testing:design-recorder-storage`), (`def:testing:design-setup`).

**Definition (Allocation occurrence and hook reach)** · `def:execution:allowance-guide-allocation-occurrence` The annotation applies only to `request_allocation`; other operations and retained-lease events keep their own owner identities. The existing admission/start/host hooks emit each transition once with the selected site and ordinal; the wrapper does not synthesize duplicate account events. Each call of `request_allocation` forms `Site { owner, operation, point }` from the innermost scope's owner and operation and the actual allocation boundary's `point` argument, then takes one occurrence of that full site in the attached probe's current scenario, starting at one independently for each point; `AdmissionRequested`, `Admitted`, `ActionStarted` and the completed/failed outcome for that attempt share its ordinal. The ordinal is selected at admission attempt, but a plan can refuse only at the host-request point after start. An exhausted admission can therefore record the attempt and latch without a started-request event or injected host failure. Reentering a site scope does not restart its ordinals. The installed `AllocationPlan` matches this site and ordinal through the same hook as codec allocations; the annotation alone selects no fault. Codec-owned private allocation boundaries retain their own sites rather than inheriting an upper package's owner. Suspend the external annotation while the host `request` callback runs and restore it afterwards, so it cannot silently relabel a nested boundary; an explicitly nested site scope can supply that boundary's identity. With no attached probe, the production helper simply performs real admission, start and host request. With a probe but no external site annotation, it still performs the productive operation, but marks observation `TraceUnavailable` rather than inventing the caller's owner. Event-capacity or ordinal overflow likewise makes evidence incomplete; later `events`/`snapshot` returns setup failure, without replacing an already obtained productive result. Such a case cannot pass. The request hook retains the composed site and ordinal until that request completes or fails, so a nested scope cannot change the outer completion identity. All hook state and occurrence counters belong to the attached probe/scenario, never a process-global fail-next (`def:testing:design-events`), (`def:testing:design-allocation-plan`), (`cav:testing:design-observation`).

**Argument (Product and support ownership)** · `arg:execution:allowance-guide-external-binding` Factoring the existing admission/start/request/failure-latch sequence into the production helper gives an upper package a real interception point without a product dependency on `Site`, `AccountProbe`, `AllocationPlan` or `SetupFailure`. Merely wrapping an arbitrary direct host call in a site scope would supply no point after permit start at which to inject the selected refusal. Returning a testing type from the production helper would reverse the ownership boundary. The support wrapper supplies owner and operation around the product call, while each real allocation boundary supplies its own `point` to `request_allocation`; one call can therefore allocate at several points without mislabelling later requests as occurrences of the first point. Package-local support converts its `Site { owner, operation, point }` field-for-field for the codec's allocation plan, and passes only owner and operation to the wrapper. The point strings passed by product boundaries match that owner-local vocabulary; the scope cannot override them. The product call remains available with support disabled, shares the selected `&Lane<'_>` and passes a plain `&'static str` at each allocation boundary, without naming a test-support type. Support overhead and observation copying remain outside logical product charges, and all productive work still uses the original account (`dec:execution:account-external-sites`), (`dec:execution:account-shared-borrow`), (`cav:testing:design-observation`), (`inv:architecture:dependencies-preserve-ownership-boundaries`).

**Verification (External site binding controls)** · `verif:execution:allowance-guide-external-binding` Compile a product caller using `request_allocation` with a boundary-local point and `test-support` disabled, and a package-local support caller converting its site fields for the plan and supplying owner and operation to `with_allocation_site`. In the codec's own focused tests, exercise one product call with two caller-owned allocation points under one test owner and operation. Each point starts at ordinal one, and a later request at the first point advances only that point's ordinal. A plan targeting either point must fail only that boundary after its real admission, without relabelling or faulting the other point (`def:testing:shared-events`). The claim-frame and finding-storage case under owner `pn-document`, operation `check-constraints`, is the same control for that package's own boundaries and belongs to its owner's tests (`tab:constraints:guide-cases`), (`sig:constraints:guide-prepared-interface`), (`dec:execution:accounting-package-ownership`). Under a plan selecting that site and ordinal, verify that real admission refusal invokes no host callback and records no started request; a selected host fault follows start, retains the allocation charge, latches host failure, invokes no callback and preserves the prior closing lease. A successful host callback runs once; a returned host failure runs once and is latched before return. Verify nested annotation restoration, restoration on unwinding, a foreign/closed probe's setup refusal, repeated-scope ordinals, independent probes, and incomplete-trace refusal without converting a productive result into setup failure. These are implementation evidence obligations, not executed results (`verif:execution:account-focused-controls`), (`open:execution:account-guide-evidence`).

## Identity and finished boundary · `sec:execution:allowance-guide-identity`

**Decision (Facility and input)** · `dec:execution:allowance-guide-identity` This guide specifies the common account and content-backed extent facility in `pn-cbor-serde`. Accounting (`spec:execution:allowance-accounting-design`) owns its units, schedule and refusal meanings; Foundation (`spec:transport:foundation-facility-design`) owns the production order and readiness boundary. Selection, widening counters, permits, latch, closing holds and the carrier precede content-backed extent conversion because its checks charge through that account. The declarations and traces here are build requirements, not evidence that the implementation or tests pass (`tab:transport:foundation-production-dependencies`), (`tab:execution:account-focused-controls`), (`dec:execution:accounting-design-contract`).

**Argument (Scope of one account)** · `arg:execution:allowance-guide-one-account` One root selects one allowance; codec preparation, parsing, allocation, checks, resolver dispatch and closing use that account. The same primitive sequence charges under bounded and unbounded selection. Bounded limits change whether admission refuses, not the grammar or the count formula. A nested call borrows the account instead of creating a fresh default. This is the lower accounting boundary that later syntax, document and execution facilities must compose with their own admitted adapters (`dec:execution:accounting-package-ownership`), (`def:execution:account-composition-schedule`).

**Definition (Accounted action boundary)** · `def:execution:allowance-guide-action-boundary` An action is a logical occurrence selected by the question and returned values, with a finite bound covering all library-controlled attempts and work within each attempt. A physical poll, wake, empty fragment, retry or host delivery partition creates no new charged occurrence. The family supplies checked finite operands or a positive finite attempt parameter fixed at admission as in (`tab:execution:account-finite-families`); invalid configuration is rejected before admission or ownership transfer. Reaching the bound ends the action as `ActionEnded` with retained partial ownership and no completion claim, under either allowance selection (`dec:execution:account-finite-actions`), (`def:execution:account-action-ending`).

**Table (Finite family bounds)** · `tab:execution:allowance-guide-action-families` These are the common bound forms, not additional codec prices. For delivery extent `n` and admitted positive non-progress parameter `q`, at most `n` attempts accept new units and at most `q` accept none; if `h(n)` bounds one attempt's library handling and `s(n)` its reserved settlement, the covered work is bounded by `(n+q)*h(n)+s(n)` (`tab:execution:account-finite-families`), (`def:execution:account-delivery-attempts`).

|Family|Finite bound supplied by its owner|
|------|----------------------------------|
|Meter admission, quotes, growth and failure copying|Function of participating operand limbs and retained account nodes; nonrecursive arithmetic and no library host retry loop.|
|Suspension, resumption and task scanning|Positive finite attempts per dependency and finite scan function of the admitted task set; self-wakes do not reset attempts.|
|Source receive and page delivery|Checked delivery extent `n` and positive finite non-progress `q`; content progress advances an offset without resetting `q`.|
|Sink append, flush, finish and observation delivery|Checked output extent and positive finite non-progress `q`; accepted prefix stays owned, and explicit flush is its own action.|
|Hash, regex and predicate calls|Finite function of checked inputs and declared workspace, or finite incremental actions; supplied finite-cost calls carry their supplier warrant.|
|Retained cleanup, eviction, release and report construction|Finite function of admitted retained extents and prepared report widths; any host-attempt parameter is fixed before resource admission.|
|Source identity and token/model operations|Finite function of question-local identity, token spans and model coordinates; contention retry uses a positive finite setup parameter.|

**Definition (Logical delivery and suspension)** · `def:execution:allowance-guide-logical-delivery` A logical write or page has the operation's declared content boundary, independent of host fragmentation, empty delivery and physical zero-copy. Its materialization, if prescribed, has its own logical copy and reservation trace. At a declared dependency site, charge one 4 W suspension and, if its result becomes available without an intervening operational stop, one 4 W resumption before consuming that result, each with ordinary administration; polls and wakes supply neither another transition nor another charge. A synchronous codec call has no suspension merely because its implementation yields (`dec:execution:account-logical-delivery`), (`def:execution:account-logical-materialization`), (`dec:execution:account-logical-suspension`).

**Definition (Serial and forked account order)** · `def:execution:allowance-guide-order` These codec traces are serial and preserve their first allowance-refusal boundary for equal logical inputs and initial state. A higher operation that prescribes parallel work names its fork site, child roles and membership, occurrence coordinates, dependencies and join boundary; the fork reserves its children's admitted envelopes and its join quote in the parent, each child extension admits only its increase through every ancestor, child counters start at zero locally, outstanding envelopes stay held until the group's join, and join merges their prescribed deltas once. The result and completed total do not depend on child arrival order, although a first refused parallel child is not fixed. A prescribed serial successor waits for the preceding step's account to be determined and settled, while content already fixed is handed over without a completion claim or final total. Speculative actions retain their prescribed charges whether an implementation carries them out, skips them or abandons them; the library keeps its own speculative work free of intended effects, which belong to a prescribed serial order (`dec:execution:account-parallel-envelopes`), (`alg:execution:account-parallel-holds`), (`dec:execution:account-independent-continuations`), (`dec:execution:account-speculative-accounting`), (`cav:execution:discardable-contract-scope`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Algorithm (Fork setup and join)** · `alg:execution:allowance-guide-fork-join` For a plan of `n` children, use its declared role and occurrence order. In the parent lane admit and start one 4-W setup event that validates the roster and computes metadata capacity `512*(1+n)` logical resident bytes. Admit the metadata's retained 32-W release hold before admitting and starting one 32-W allocation request for that capacity; acquire backing. Admit and start one 4-W child-record event per roster entry in order. Admit one zero-productive-delta join hold, paying its administration and growth, then freeze the parent and issue children. Each child has zero local deltas and its own ordered actions; extending its envelope admits the increase through every ancestor. A failed setup prefix issues no children and closes acquired metadata at the failed-setup boundary. At a valid join, fold completed children in roster order without changing their counters: cumulative dimensions sum, depth takes the maximum, and live and peak follow (`def:execution:account-parallel-counters`). Against the frozen parent and that aggregate, settle one composite 4-W join event with one administrative calculation and one greatest-width growth calculation. Transfer each child delta and retained obligation once, settle the metadata's prepaid release in the parent, then release unused join credit and envelope remainder. There is no per-child merge admission, frame exit or completion charge. Invalid child capabilities cause no admission; backing or settlement failure retains the actual group and children and yields no usable parent (`dec:execution:account-lane-sequences`), (`alg:execution:account-parallel-holds`), (`dec:execution:account-closing-transitions`).

**Table (Fork and join vectors)** · `tab:execution:allowance-guide-fork-vectors` These are zero-state, one-limb vectors with sufficient work and allocation ceilings, no child productive actions, and a sufficient prepaid join quote `J` whose held work remains one limb. The receiver changes only the lane coordinate. Each admission therefore pays 512 W administration, and the metadata release's 32-W base is held until join (`dec:execution:account-lane-sequences`), (`alg:execution:account-administrative-charge`).

|Plan and boundary|Work calculation|Logical allocation requests and ownership|
|-----------------|----------------|-----------------------------------------|
|Two children, through successful fork|Setup `516`, release-hold administration `512`, metadata request `544`, two child records `2*516`, join-hold administration `512`: spent `3116` W, with release base `32` and join quote `J` held.|One request of `512*(1+2)=1536` bytes; metadata stays live and parent is frozen.|
|The same group, both children complete with zero deltas, successful join|Composite join `4+512=516`, then prepaid metadata release `32`: final spent `3116+516+32=3664` W; no child or merge-entry surcharge.|Cumulative request remains 1536 bytes; metadata is released, join hold and envelope remainder are released, and the parent lane returns.|
|One child, allocation admission refuses after setup and release-hold admission|Spent prefix `516+512=1028` W; no child event or join hold occurs and the unused 32-W release hold is released.|Zero allocation-request bytes and no metadata backing; the original lane and stopped cause remain.|

**Algorithm (Owned promotion order)** · `alg:execution:allowance-guide-owned-promotion` `Context::into_owned` first admits the 32-W owner-release hold in the Context's serial state, then admits and starts one 32-W request for 512 logical resident bytes, obtains fallible backing and initializes the shared owner before moving Context into it. These are predecessor-state admissions; quote arithmetic and ownership bookkeeping add no structural primitive. Refused admission starts no later action; backing or initialization failure returns the original Context and actual cause, after settling any acquired backing under its retained release authority. Successful final extraction starts the prepaid 32-W owner release only after other obligations and shared owners end. The empty-slot `Rc::try_new(None)` provider is selected. Unresolved: Its needed toolchain feature is admitted and the provider is qualified on that compiler. Settles with (`open:execution:account-owned-promotion`). The order and provider choice follow (`dec:execution:account-owned-closing`), (`dec:execution:account-owned-provider`).

**Table (Promotion vectors)** · `tab:execution:allowance-guide-promotion-vectors` These zero-state, one-limb calculations specify the order; they do not qualify the selected provider. Each ordinary admission pays 512 W administration (`dec:execution:account-owned-closing`), (`alg:execution:account-administrative-charge`).

|Boundary|Work calculation|Logical request and retained state|
|--------|----------------|----------------------------------|
|Successful promotion before extraction|Release-hold administration `512`, then request `32+512=544`: spent `1056` W.|One 512-byte request; release base 32 W remains held.|
|Successful final extraction after all other obligations settle|Start prepaid owner release `32`: total `1088` W from the zero state.|The 512-byte owner reservation is no longer live; the request total remains 512 bytes.|
|Request admission refusal after the release hold|Spent prefix `512` W; the unused 32-W release hold is released and no backing starts.|Zero request bytes; original Context and its actual stop remain.|

**Signature (Borrowed retained codec returns)** · `sig:execution:allowance-guide-retained-returns` The following frozen rendering chooses the borrowed form of (`sig:execution:account-retained-return-interface`) for three distinctly named owned-data readers and four reserved transfers. The account lifetime belongs to the result owner, not to the short borrow of its Lane handle; a prefix result separately borrows its input. Each payload accessor borrows its retained owner and performs no close, release or account transition. `ReservedBuffer::from_admitted` consumes an actual `RetainedReservation` and the already acquired subtree authorities; it cannot turn a raw unadmitted buffer into a reserved transfer. A transfer failure returns its actual input owner and stop; a reader failure retains its partial owner and original stop. Every concrete public type in this listing implements `Debug`, and generic `ReservedBuffer` and `RetainedTransferError` implement it when their payload implements `Debug`; capabilities and result owners have no `Clone` or `Copy` contract. These names and result roles render (`dec:execution:account-retained-binding`), (`dec:execution:account-reserved-transfer`), (`dec:cbor:account-full-backing`), (`dec:execution:account-public-traits`).

**Listing (Borrowed retained result owners)** · `listing:execution:allowance-guide-retained-returns`

```rust
// Public at pn_cbor_serde::value; readers in src/decode.rs, owners and transfers in private value::budget.
#[derive(Debug)]
pub struct ValueClosing<'account> { /* original reservations and subtree close authority */ }
#[derive(Debug)]
pub struct RetainedValue<'account> { value: Value, closing: ValueClosing<'account> }
#[derive(Debug)]
pub struct RetainedPrefix<'input, 'account> {
    value: RetainedValue<'account>,
    consumed: usize,
    remaining: &'input [u8],
}
#[derive(Debug)]
pub struct RetainedReadError<'account> {
    cause: Stop<'account>,
    partial: Option<RetainedValue<'account>>,
}
#[derive(Debug)]
pub struct ReservedBuffer<'account, T> {
    value: T,
    reservation: RetainedReservation<'account>,
    closing: ValueClosing<'account>,
}
impl<'account> ValueClosing<'account> {
    pub fn from_admitted(reservations: Vec<RetainedReservation<'account>>) -> Self;
}
impl<'account, T> ReservedBuffer<'account, T> {
    pub fn from_admitted(value: T, reservation: RetainedReservation<'account>,
        closing: ValueClosing<'account>) -> Self;
}
#[derive(Debug)]
pub struct RetainedTransferError<'account, T> {
    input: ReservedBuffer<'account, T>,
    cause: Stop<'account>,
}
impl<'account> RetainedReadError<'account> {
    pub fn into_parts(self) -> (Stop<'account>, Option<RetainedValue<'account>>);
}
impl<'account, T> RetainedTransferError<'account, T> {
    pub fn into_parts(self) -> (Stop<'account>, ReservedBuffer<'account, T>);
}
#[derive(Debug)]
pub struct RetainedBytes<'account> { bytes: Bytes, closing: ValueClosing<'account> }
#[derive(Debug)]
pub struct RetainedText<'account> { text: Text, closing: ValueClosing<'account> }
#[derive(Debug)]
pub struct RetainedArray<'account> { array: Array, closing: ValueClosing<'account> }
#[derive(Debug)]
pub struct RetainedMap<'account> { map: Map, closing: ValueClosing<'account> }
impl<'account> RetainedValue<'account> {
    pub fn value(&self) -> &Value;
    pub fn try_close(self) -> Result<(), Self>;
    pub fn failure(&self) -> Option<Stop<'account>>;
}
impl<'input, 'account> RetainedPrefix<'input, 'account> {
    pub fn value(&self) -> &Value;
    pub fn consumed(&self) -> usize;
    pub fn remaining(&self) -> &[u8];
    pub fn try_close(self) -> Result<(), Self>;
    pub fn failure(&self) -> Option<Stop<'account>>;
}
impl<'account> RetainedBytes<'account> {
    pub fn bytes(&self) -> &Bytes;
    pub fn try_close(self) -> Result<(), Self>;
    pub fn failure(&self) -> Option<Stop<'account>>;
}
impl<'account> RetainedText<'account> {
    pub fn text(&self) -> &Text;
    pub fn try_close(self) -> Result<(), Self>;
    pub fn failure(&self) -> Option<Stop<'account>>;
}
impl<'account> RetainedArray<'account> {
    pub fn array(&self) -> &Array;
    pub fn try_close(self) -> Result<(), Self>;
    pub fn failure(&self) -> Option<Stop<'account>>;
}
impl<'account> RetainedMap<'account> {
    pub fn map(&self) -> &Map;
    pub fn try_close(self) -> Result<(), Self>;
    pub fn failure(&self) -> Option<Stop<'account>>;
}
impl Value {
    pub fn from_transport_bytes_accounted<'account>(bytes: &[u8], lane: &Lane<'account>)
        -> Result<RetainedValue<'account>, RetainedReadError<'account>>;
    pub fn from_canonical_bytes_accounted<'account>(bytes: &[u8], lane: &Lane<'account>)
        -> Result<RetainedValue<'account>, RetainedReadError<'account>>;
    pub fn from_canonical_prefix_accounted<'input, 'account>(bytes: &'input [u8], lane: &Lane<'account>)
        -> Result<RetainedPrefix<'input, 'account>, RetainedReadError<'account>>;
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

**Decision (Retained access and admitted transfer input)** · `dec:execution:allowance-guide-retained-access` The `value`, `bytes`, `text`, `array` and `map` methods return shared references tied to the borrow of their respective retained owners. `RetainedPrefix::consumed` copies only the byte count; `remaining` returns a slice borrowed through `&self` from the original `'input` loan. None of these methods consumes an owner, signals a physical release, settles a closing checkpoint or changes an account. `ValueClosing::from_admitted` moves the original child reservations in their occurrence order into already admitted holder storage; that holder is a separately admitted subtree-disposal obligation rather than an uncharged allocation inside the isolated reader vectors. An empty list is valid only when the acquired payload has no child obligation. `ReservedBuffer::from_admitted` moves the actual buffer, its original admitted reservation and its child authority into one input owner without a new request or admission. A caller obtains the reservation from `PendingReservation::acquired` after a started request and successful backing, or `CustodyPermit::accept` for already owned admitted content; a bare `Vec` supplies neither route. The transfer compares the retained logical capacity with the transferred length before checking physical length and capacity, and refusal returns this same input owner. The accounted validation entry takes `pn_cbor_serde::CanonicalItem<'input>` events from the same borrowed grammar walk; they remain provisional until the whole input succeeds. Its visitor receives the selected lane and admits its own declared work through that lane, while the validator's head, payload and text trace is charged once. These bindings follow (`dec:execution:account-reservation-custody`), (`dec:execution:account-retained-binding`), (`dec:execution:account-reserved-transfer`), (`dec:execution:account-adapter-permits`), (`dec:execution:account-shared-borrow`).

**Algorithm (Retained close and failure ownership)** · `alg:execution:allowance-guide-retained-close` `RetainedValue` owns the decoded Value and the exact reservation and subtree disposal authorities acquired by its trace. `RetainedPrefix` also owns the consumed coordinate and borrows the remaining input; neither result borrows the Lane handle. `RetainedBytes`, `RetainedText`, `RetainedArray` and `RetainedMap` own their converted payload and the transferred original reservation authority, including child authorities for arrays and maps. No transfer makes another request or infers logical capacity from physical capacity. On refusal, `RetainedTransferError` returns the input buffer with its reservation and close authority, while `RetainedReadError` keeps any completed partial resource and the original account cause. The owner performs finite actual disposal under prepaid authority, records its outcome once, and settles each closing primitive at its declared checkpoint in reservation-occurrence order; a pending or failed close retains the owner and its authority. `record_release` records physical outcome without changing counters; `try_close` consumes a borrowed lease only after physical release and logical settlement, returning the same lease while either is pending. `LaneAccount::try_finish` and `Context::try_finish` return their owner while any obligation remains; consuming `finish` is an observation, not a completion certificate. A child-origin authority follows its original record through completion and join to the receiving checkpoint without revising the child delta (`dec:execution:account-retained-binding`), (`dec:execution:account-retained-finish`), (`dec:execution:account-closing-transitions`), (`sig:execution:account-retained-interface`).

**Table (Retained codec route owners)** · `tab:execution:allowance-guide-retained-routes` Each successful route returns the borrowed owner shown below. The same Lane may be borrowed again while the result lives; the external account owner cannot be moved or finished until the result's close settles (`sig:execution:account-retained-return-interface`), (`verif:execution:account-retained-binding`).

|Route|Returned owner and input loan|Close boundary|
|-----|-----------------------------|--------------|
|`from_transport_bytes_accounted`|`RetainedValue<'account>` owns the Value and original reservation authorities; input bytes are read during the call.|Owner's declared final close after productive joins; dispose the Value iteratively and settle each retained reservation.|
|`from_canonical_bytes_accounted`|`RetainedValue<'account>`; the whole-input comparison precedes return and adds no owner.|Same retained close; a trailing-byte refusal retains any partial value and authority in `RetainedReadError`.|
|`from_canonical_prefix_accounted`|`RetainedPrefix<'input, 'account>` owns `RetainedValue`, consumed position and the remaining-input loan.|Close its value as above; the remaining input stays borrowed independently of the account lifetime.|
|Reserved bytes transfer|`RetainedBytes<'account>` takes the original byte reservation with the boxed bytes.|No-copy transfer retains capacity and lease; close releases that reservation at its prescribed checkpoint.|
|Reserved text transfer|`RetainedText<'account>` takes the original byte reservation and validated text.|Close releases the original reservation after its retained text disposal.|
|Reserved array transfer|`RetainedArray<'account>` takes the original array reservation and its element close authorities.|Iterative child disposal and the array release use their prepaid checkpoints.|
|Reserved empty-map transfer|`RetainedMap<'account>` takes the original empty-map reservation; a nonempty map returns its input owner with a contract failure.|Close releases the empty-map reservation at its prescribed checkpoint.|

**Definition (Logical quantities and reuse)** · `def:execution:allowance-guide-logical-quantities` Started resident and nonresident reservations use their declared logical capacities and full replacement sizes, never allocator calls, native layout, physical pages or a cache's presence. Live and peak resident-buffer observations follow prescribed logical acquisition, replacement, transfer and release checkpoints. A repeated-use action needs its declared equality key, logical occurrence relation, entry order, equality trace, scope and finite cold realization; absent that declaration, full preparation is the default on every path. Where an operation has no specialized search, the common helper scans logical entries in owner-defined order: compare `i` with `n`, charge one indexed access and the declared equality trace for entry `i`, return on equality, otherwise add one and repeat, including the final comparison on a miss. Without an owner-defined order and equality trace, no lookup is admitted. The codec's key-order and transport insertion traces below supply their own searches. Physical cache retention or eviction changes no charge, hold or refusal for the same question (`dec:execution:account-logical-quantities`), (`def:execution:account-observations`), (`dec:execution:account-logical-reuse`), (`dec:execution:account-logical-lookup`), (`def:execution:account-reuse-retention`).

## Implementation recipe · `sec:execution:allowance-guide-recipe`

**Implementation remark (Count and admission)** · `impl:execution:allowance-guide-count` In `packages/cbor-serde/src/count.rs`, add normalized base-2^32 naturals for the common account without changing `LengthPlan`'s legacy account; cache logical width and use fallible limb growth. `packages/cbor-serde/src/account.rs` must own one state with five spent/peak counters, held counters, current depth, observed capacities, the separate first-cause slots for productive, closing and reporting failures, and the lane tree of outstanding envelopes (`def:execution:account-parallel-counters`). For each primitive compute `L = 1 +` the logical widths of five spent/peak slots, five held slots and five proposed-delta slots before meter charge; zero occupies one limb and depth hold is zero. Add `32 * L` W, then the fixed growth charge of 32 W and `4 * w` allocation-request bytes per newly greatest width above two limbs. Compute all deltas once, compare dimensions in work/calls/allocation/storage/depth order, acquire meter backing, record the permit, then start the productive action. The no-cost failed gate only returns fixed refusal control state. Do not recursively meter meter arithmetic (`alg:execution:account-administrative-charge`), (`alg:execution:account-growth-admission`), (`alg:execution:account-before-action`).

**Implementation remark (Primitive sequence)** · `impl:execution:allowance-guide-primitives` `account.rs` implements the revision's edition-0 schedule under identity `io.github.siedelweber.pntransport.accounting`. Inspecting and writing octets costs 1 W each; a fixed scalar costs 1 W per logical 32-bit word; natural addition, subtraction and comparison cost `1 + max(a,b)` W; natural multiplication costs `1 + 2*a*b + a + b` W. A structural entry costs 4 W and exit 1 W; an indexed access 1 W; allocation or release and storage/source dispatch cost 32 W; resolver invocation costs 64 W plus one call; a logical suspension or resumption costs 4 W each; observation or cancellation costs 4 W. Each contiguous octet run has 1,024-octet blocks admitted in full before the first octet. The operation traces, layout operands and growth rules belong to that revision's schedule (`sec:execution:allowance-guide-sequences`). The state machine records started failed requests and never refunds cumulative spend. Edition 0 can change across pre-stable revisions; from stable a changed schedule takes a new edition (`tab:execution:account-primitive-charges`), (`def:execution:account-primitive-blocks`), (`def:execution:account-schedule-identity`), (`dec:transport:stable-identities`).

**Implementation remark (Lease and report)** · `impl:execution:allowance-guide-leases` Before creating a resource, quote its abort and close work, scratch and meter growth from its actual extent; admit and hold that credit. Enlarge the hold at its declared checkpoint before extending the resource, leaving the old resource closeable when enlargement fails. A close consumes only its existing lease after an account-wide latch; unused held credit releases but spent work does not. A requested guaranteed exhaustion carrier has a separate report hold sized from checked counter and phase widths and enlarged before productive widening. Encoding follows the edition-0 CDDL map under the producing revision, including selection origin, first failed dimension, refusal snapshot and `false` completion; without a reporting permit only the in-process failure remains. `packages/cbor-serde/src/value/budget.rs` carries the lease through transferred bytes, text, arrays and maps, and preserves the caller's buffer on failed transfer (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-report-permit`), (`def:execution:account-exhaustion-form`).

**Implementation remark (Backed extents)** · `impl:cbor:allowance-guide-extents` `packages/cbor-serde/src/extents.rs` must check resident strings, containers, streams and exact external prefixes before any extent-sized request. The accounted walk in `packages/cbor-serde/src/decode.rs` checks resident payload backing before payload allocation; at every definite container head it performs the necessary remaining-byte test and grows item vectors only from completed children or pairs, without calling the public full walk or inheriting a witness. Resident strings compare exact declared magnitude to `input.len() - start`; maps multiply child obligations exactly; containers walk iteratively with stack proportional to encountered structure; a stream check compares an already received count with the declared size only at end of input and requests no storage, while source pulls and received storage stay with the source adapter (`alg:cbor:allowance-guide-external-traces`). Prefix parsing preserves original bytes and consumed length and does not cast a wide claim into `usize` for its verdict. Allocation/layout failure after a backed check maps to host resource failure. Old `TransportLimit` and saturated early count refusals are not translated into malformed claims (`alg:cbor:extent-resident-backing`), (`alg:cbor:extent-container-backing`), (`alg:cbor:extent-stream-backing`), (`alg:cbor:extent-prefix-backing`).

**Implementation remark (Existing owners)** · `impl:execution:allowance-guide-existing-owners` `packages/cbor-serde/src/frame.rs` supplies the existing latch/admission boundary; `src/decode.rs` supplies an iterative stack, the three distinctly named borrowed retained owned-data readers and the accounted borrowed validation entry; `src/count.rs` retains counting and completion concepts; `src/value/budget.rs` supplies the four reserved transfers and explicit disposal. Those accounted entries use the common lane and return the borrowed owners of (`sig:execution:allowance-guide-retained-returns`), including their failure carriers; `value/budget.rs` transfers original reservations into its returned wrappers. The existing reader and validation entries retain their current account and signatures, and the other shared `frame.rs` callers keep their old account under (`dec:execution:allowance-guide-legacy-routes`), without a cap-free claim. Readiness requires audit of ordinary drop, owned and borrowed paths, diagnostics and feature selections; a remaining higher-package parser depth guard does not become a codec extent limit. The CBOR extent primitive precedes descriptor grammar use, which belongs to the later constraint facility (`tab:execution:account-conversion-inventory`), (`impl:cbor:extent-conversion-order`), (`tab:transport:foundation-production-dependencies`).

## Edition-0 operation traces · `sec:execution:allowance-guide-sequences`

**Decision (Sequence scope)** · `dec:execution:allowance-guide-sequence-scope` The traces below complete the codec operations of `io.github.siedelweber.pntransport.accounting`, edition 0 under the revision in use; they do not replace any primitive price. A trace describes the logical algorithm, including its admission boundaries, rather than the compiler's instruction selection. The supported operations are head reading, strict and transport payload reading, resident/container/stream/prefix backing checks, borrowed projection, the four reserved-value transfers, and account growth. Encoding, arbitrary Serde callbacks, source adapters, diagnostics, observation sinks and higher-package grammars retain their own admission obligations. A caller composing these operations concatenates their traces; it does not add another charge for a composed-schedule row or for a wrapper calling an already charged operation (`tab:execution:account-composed-charges`), (`cav:execution:account-algorithm-agreement`), (`def:execution:account-schedule-identity`), (`open:execution:account-adapter-evidence`), (`rule:execution:bounded-logical-work-units`), (`rule:execution:finite-repetition-per-action`).

**Definition (Trace notation)** · `def:execution:allowance-guide-trace-notation` Juxtaposition means ordered execution; a branch executes only its selected suffix. `E`, `X` and `I` mean structural entry (4 W), frame exit (1 W) and checked indexed access (1 W). `K(q)` is one fixed scalar operation on `q` logical 32-bit words. `A(x,y)`, `S(x,y)`, `C(x,y)` and `M(x,y)` are natural addition, subtraction, comparison and multiplication, with the exact operand-width prices of the primitive table. `B(n,r)` is the ordered sequence of blocks of a contiguous `n`-octet run with `r` base W per octet: `floor(n/1024)` blocks of `1024r` followed by one `r*(n mod 1024)` block if nonempty; an empty run has no block. `Q(b)` is an allocation request, base 32 W and allocation-request delta `b`; `D` is a release, base 32 W. `H`, `U`, `R`, `G` and `T` below abbreviate traces, not new primitives. Header construction, fixed enum dispatch, stack push/pop bookkeeping and ownership-handle moves are included in their structural event; traversing elements, copying their storage or making requests is additional (`tab:execution:account-primitive-charges`), (`def:execution:account-primitive-blocks`).

**Algorithm (Trace settlement)** · `alg:execution:allowance-guide-trace-settlement` For successive primitive base deltas `b_i`, evaluate `L_i` from the state immediately before admission, and the growth set `g_i` under the counter-growth algorithm. Admission spends `32L_i + 32*|g_i|` W and the growth bytes, and holds the productive deltas; start spends `b_i` and the request bytes exactly once. Thus a completed trace has `W = sum(b_i + 32L_i + 32*|g_i|)` and allocation-request total `sum(started Q bytes) + sum(4w for each growth event)`. This is a formula in the operation sizes and the incoming account state: sizes alone cannot determine administration at a widening boundary. A refused admission adds zero in every dimension and latches; an admitted but unstarted primitive retains administration and growth but releases its productive hold. A started primitive retains its whole block or request charge, even on an early syntax error or host failure. No failed branch executes its success suffix (`dec:execution:account-admission-spend`), (`alg:execution:account-administrative-charge`), (`alg:execution:account-growth-admission`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Definition (Trace boundary state)** · `def:execution:allowance-guide-trace-state` Lengths, cursors and remaining counts are exact natural operands, even when backed slice offsets are represented by `usize`. The bounded mechanics of dispatching a block and indexing its already admitted octets belong to that block; they do not recursively invoke natural primitives for each internal loop counter. Arithmetic explicitly publishing a new cursor, extent, capacity or child count is listed separately. Semantic depth is root one and child depth plus one, carried by value-entry admissions; entering a helper or revisiting the same root for backing does not create an extra semantic ancestor. Transferred values arrive with their existing subtree cleanup authority. Buffer `D` below covers releasing the buffer itself; it does not replace the retained authority for its contained resources or grant free disposal traversal. Transfer vectors measure transfer, not a later disposal; allocation vectors measure bare backing and the stated payload work. A caller that needs additional disposal traversal must reserve that separately before acquiring its obligation, under the cleanup contract (`def:execution:account-primitive-blocks`), (`dec:execution:account-cleanup-reservation`), (`def:execution:account-observations`).

**Decision (Deterministic traversal and growth choices)** · `dec:execution:allowance-guide-walk-shape` Use the inline root continuation, logically priced continuation slots for encountered descendants, adjacent key comparisons only for deterministic checking, and geometric logical capacity `max(required,2*old_capacity)` from zero. The first unit append therefore requests one element. Exact reservation on every append would repeatedly move an increasing prefix; retaining the existing initial capacity bound of four or following `Vec` growth would select different request totals. The chosen rule preserves geometric relocation without trusting a declaration before backing. The typed move has a reservation phase before mutating ownership, while byte inspection proceeds block by block; those are specified operation orders, not interchangeable batching optimizations. Extended simple-value range checking occurs once, replacing the duplicate guards in the source. Indefinite boundaries add the 1028 W paid preview per present candidate before `H`, so a break does not spuriously raise semantic depth and no unpaid peek chooses the admission. The public backing pass costs 5654 W per one-byte child and supplies the validated end that a remaining-byte test cannot prove. Decoding instead performs the necessary lower bound and one semantic visit per child, also 5654 W per one-byte child before owned appends; it returns no up-front extent token. Neither traversal nests fresh public checks. Disjoint public-check and semantic buffers fix request and release totals (`arg:cbor:account-full-backing`). These choices fix previously unspecified algorithms; their prices remain the existing primitive prices (`cav:execution:account-algorithm-agreement`), (`alg:execution:allowance-guide-growth-trace`), (`arg:execution:allowance-guide-sequence-choices`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Argument (Why the sequence choices matter)** · `arg:execution:allowance-guide-sequence-choices` A common unit vocabulary cannot determine whether a head is inspected twice, whether argument arithmetic has known operands before admission, whether a safe constructor scans again, or which capacities a collection requests. Those are charged algorithm choices. Paying for lookahead before discovering span, admitting arithmetic only with acquired operands, spelling out safe conversion's extra pass, and retaining explicit capacity state give each choice an ordered refusal prefix. Fixed logical sizes bound native representations without exposing compiler layout as a schedule operand. These statements fix specification inputs; source inspection and qualification still have to establish that a built route performs only the declared work (`dec:execution:allowance-guide-head-lookahead`), (`dec:execution:allowance-guide-safe-text`), (`dec:execution:allowance-guide-layout`), (`open:execution:account-guide-evidence`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Decision (Paid head lookahead)** · `dec:execution:allowance-guide-head-lookahead` Determine a head's span with a separate paid one-octet lookahead, then read the complete head as one admitted run. An unpaid peek would inspect input before admission; reserving nine octets for every head would change actual-head accounting; splitting a head at its first octet would change the defined run. The separate pass preserves both rules and makes the extra read explicit. Its block costs 3 W: one read, one shift to obtain the major type and one mask to obtain the additional information. The complete-head pass reads the initial octet again and uses the already computed dispatch. The lookahead is not a cache credit for the later pass (`def:execution:account-primitive-blocks`), (`tab:execution:account-composed-charges`).

**Algorithm (Head trace)** · `alg:execution:allowance-guide-head-trace` At input length `N` and cursor `p`, execute `E C(N,p)`; equality is truncated input and ends here. Execute the 3 W lookahead block. Additional information 28–30 ends as malformed; an inadmissible indefinite form ends here as well. Additional information 31 is admitted only for an allowed transport container/string start or for the break marker at an allowed indefinite boundary. Let `h` be 1, 2, 3, 5 or 9 according to additional information. Execute `S(N,p) C(h,N-p)`; if the head is not backed, end as malformed before its full read. Admit and start one full-head octet block of base `h`, then read its initial octet again. For each of its `h-1` argument octets in network order, read that octet under the same prepaid read block, then separately admit/start `M(a_j,256)` and `A(256*a_j,octet_j)`, with `a_0=0`. Each natural operation is a whole arithmetic primitive with its own administration. A refusal during arithmetic retains the entire started head-read block, including any unread suffix, but performs no further read or arithmetic. This separation is necessary: the normalized argument widths cannot be quoted before reading their operands. These are natural-number primitives after acquisition, not per-octet fixed scalar operations hidden in the octet block. A one-octet head has no fold; its argument is the already decoded additional information and its full-read block base is 1. Execute `A(p,h)` to advance. In strict mode, for majors 0–6 and `h>1`, execute `C(argument,t_h)`, with thresholds `t_2=24`, `t_3=256`, `t_5=65536`, `t_9=4294967296`; below threshold is nonconforming. Scalar range dispatch is part of `E`. A transport break has `h=1`, follows this same head trace, and closes its container instead of creating a child. Definite and indefinite chunk heads also follow this trace. The lookahead and complete-head reads are distinct passes; the old `read_head_with` whole-span work callback does not run in addition (`impl:execution:allowance-guide-existing-owners`).

**Decision (UTF-8 logical automaton)** · `dec:execution:allowance-guide-utf8-trace` Use a bounded-state UTF-8 validator whose logical octet transition is a byte read, an indexed byte-class lookup, an indexed state/class transition lookup and a reject-state predicate: 4 W per octet. Its classes distinguish the restricted first continuations after E0, ED, F0 and F4, overlong forms, surrogates and values above U+10FFFF. `U(n)` is `B(n,4) K(1)`, with the last predicate requiring an accepting state. Rejection inside a block keeps that entire block and skips later blocks and the final predicate. This specifies a logical automaton rather than charging the platform-dependent branches of `str::from_utf8`; the accounted validation-only route implements the stated incremental automaton rather than calling that dependency on an arbitrarily large run. A second incremental validation pass costs a second `U(n)`; a whole-pass safe constructor instead uses `SafeText(n)` below. Treating the second pass as free would hide an input-sized loop (`rule:execution:counted-library-work`), (`cav:execution:account-algorithm-agreement`), (`rule:execution:bounded-logical-work-units`).

**Decision (Safe text construction boundary)** · `dec:execution:allowance-guide-safe-text` Use incremental `U` for validation-only borrowed bytes and for the source precheck, but an explicitly admitted atomic pass for safe conversion to `&str` or `String`. Returning a byte view needs no `&str`; producing one through `str::from_utf8`, or owning one through `String::from_utf8`, can scan the whole input without exposing block callbacks. The alternatives are an uncharged second scan or a new unsafe conversion boundary; neither is selected. Owned strict text shares the byte-buffer construction route with transport text rather than using `str::to_owned`, so its additional scan is deliberate and has its own charge. The atomic pass's declared base is `4n+1`, the full logical UTF-8 automaton span and final-state check, including on early rejection. This is a contractual cost, not a measurement of standard-library instructions. `SafeText(n)` executes `M(n,4) A(4n,1)` to quote it, then admits/starts that one atomic primitive. It has no source/storage dispatch or request delta. Qualification must establish the standard-library revisions of the supported toolchains, because consumers compile this conversion with their own toolchain, together with finite supported paths and absence of hidden allocation, before this route is production-ready; the declared sequence does not itself admit that dependency. The Accounting/Foundation owners supply this built-in conversion's evidence, separately from other adapters' evidence (`def:execution:account-primitive-blocks`), (`dec:execution:account-adapter-permits`), (`dec:execution:account-adapter-admission`), (`open:execution:account-guide-evidence`), (`open:execution:account-adapter-evidence`), (`rule:execution:bounded-logical-work-units`).

**Algorithm (Resident payload extent)** · `alg:cbor:allowance-guide-resident-trace` Given an already read head and valid cursor `p`, `R(n) = S(N,p) C(n,N-p) A(p,n)`. The comparison refuses missing backing before the addition or any allocation; only after success may `n` be represented as a slice offset. This operation inspects no payload octets. Its base formula is the sum of those three natural-operation costs; for one-limb operands it is 6 W and three admissions. It implements the extent row without rereading the head. Public standalone `check_resident` has `E R(n) X`; a decoder already inside the value's structural event uses just `R(n)` (`sig:cbor:account-extent-interface`), (`alg:cbor:extent-resident-backing`).

**Table (Payload traces)** · `tab:cbor:allowance-guide-payload-traces` These suffixes follow `H`, the head trace, and precede the value's single `X`. The enclosing `E` is the one in `H`; do not enter the same value again. An error skips `X` for an uncompleted value; prepaid cleanup is separate.

|Major type and path|Ordered suffix and size formula before administration|Admission and failure boundary|
|-------------------|-----------------------------------------------------|------------------------------|
|0 unsigned; 1 negative|Empty suffix: retain the decoded argument; base 0|There is no payload read, negation, `argument+1` or allocation. The negative representation stores the argument, as the existing value does.|
|2 definite bytes, borrowed|`R(n)`; base as above|Opaque resident bytes need no scan. Missing backing ends after the comparison.|
|2 definite bytes, owned|`R(n) Allocate(n,1) B(n,2) FinishBytes(n)`|Backing precedes allocation; each copy block reads and writes its bytes. No implicit boxing/shrink request is permitted.|
|3 definite text, borrowed|`R(n) U(n)`; base `R + 4n + 1` for valid text|No allocation. Invalid UTF-8 retains the started validation block, and does not become an extent error.|
|3 definite text, owned|`R(n) U(n) Allocate(n,1) B(n,2) SafeText(n)`|Validate source, allocate/copy, then use the separately quoted safe string-construction pass. The base formula is `R + Allocate + 6n + 1 + SafeText`; its quote arithmetic and admission are explicit below.|
|4 definite array|`S(N,p) C(n,N-p)`, then the semantic child loop below; after each completed child use `Append(32)` on the owned path. Borrowed paths omit item append. An empty array has no children or item allocation.|The necessary lower bound is not a full backing token. Grow only after an actual child is available; retain completed children on later refusal. No separate backing pass or witness credit applies.|
|5 definite map|`M(n,2) S(N,p) C(2n,N-p)`, then the semantic pair loop below. Strict reading compares consecutive encoded keys and appends each completed owned pair with `Append(64)`; transport searches the sorted entries after each key and inserts the completed pair by the trace below.|Strict reading refuses duplicate or descending keys; transport preserves its existing sorting and duplicate refusal. Refusal after a key starts no value or insertion. A non-text transport key refuses at its type dispatch, inside its `E`.|
|6 tag|One child trace; owned construction additionally `Allocate(1,32) B(32,2)` to allocate the box and move the child into it; borrowed construction has no request.|Transport's unsupported tag ends at dispatch after the head. Strict reading preserves the tag number; it does not apply the tag's external semantics.|
|7 bool, null, simple|For additional information 24, `C(argument,32)`; otherwise empty suffix.|The comparison rejects an illegal extended simple value; transport's unsupported simple values end at dispatch.|
|7 floating point|The scalar trace below: widen bits; transport then tests finite; reduce; strict then compares width and, only if equal, bits.|Each arithmetic, bit operation, numeric conversion and predicate is separately admitted. Strict mismatch is nonconforming; transport nonfinite refusal ends before reduction.|
|2 or 3 indefinite transport string|For each chunk, `PeekBreak` and its own `H`, same-major/definite dispatch, then the definite borrowed suffix, `G(n,1)` and `B(n,2)` to append its payload, then `X`; finish with `PeekBreak` and the break head. Bytes then execute `FinishBytes(total)`; text runs `SafeText(total)` at safe owned-string construction.|Empty chunks still have heads and structural exits. Each chunk's bounds and UTF-8 verdict precede its growth. Strict mode refuses the indefinite outer head; nested indefinite chunks are malformed.|
|4 or 5 indefinite transport container|Child/pair traces as above until the break head; no declared-count multiplication or preflight claiming a final size.|Break is allowed only at an array boundary or between map pairs. A break while a map value is due is malformed after its head; no fictitious value event follows.|

**Algorithm (Root reading boundary)** · `alg:cbor:allowance-guide-root-trace` A value trace ends at its own `X` and returns the advanced cursor, as a prefix decoder does. A whole-input reading then executes `C(cursor,input_length)` and refuses trailing bytes on inequality; it does not scan those bytes or enter another root. The scalar, array, map and tag reading vectors below are prefix boundaries; a successful whole-input one-limb comparison adds 514 W and no request bytes. A bridge's root/open/valid completion check is a different caller boundary, not another charge automatically added to decoding (`tab:execution:account-composed-charges`), (`impl:execution:allowance-guide-existing-owners`).

**Algorithm (Float scalar trace)** · `alg:cbor:allowance-guide-float-trace` The following scalar program fixes the branches behind the floating-point row. Each executed arithmetic, bit operation, comparison or floating predicate is a separate `K` admission, with width from its typed operands; shifts use the left operand's width. Numeric float conversions cost `K(2)`; reinterpreting bits, extracting an already bounded field by an integer cast, assignment, variant dispatch and returning are representation bookkeeping, not additional arithmetic. Expressions execute their operands left to right and then their operator; boolean conjunction short-circuits and has no separate operation beyond its predicates. This is the bit-preserving algorithm in `scalar.rs`, made explicit so that normalization cannot hide behind one fixed event. Its base formula is the sum of the executed `K` widths; its work formula adds the administration for each such operation. Half subnormal normalization has at most ten shifts, but each executed iteration and final loop predicate is charged. After widening, transport executes the 64-bit finite predicate and refuses before reduction if false. After reduction, strict reading compares width with `K(1)` and, only when equal, bits with `K(2)`; a mismatch is nonconforming. Noncanonical NaN reduction refuses after its equality comparison (`tab:execution:account-primitive-charges`), (`cav:execution:account-algorithm-agreement`).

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

**Algorithm (Key-order trace)** · `alg:cbor:allowance-guide-key-trace` Comparing adjacent encoded key ranges executes `I S(end_a,start_a) S(end_b,start_b) C(a,b)`, where the two subtractions produce lengths `a,b` and the comparison obtains the common prefix bound, then `B(min(a,b),3)` up to and including the block containing the first unequal byte: two reads and one scalar comparison per compared position. If the compared prefixes are equal, use the saved length comparison. Charge the whole admitted block on early inequality. Equality rejects a duplicate; descending order rejects nonconformance. Strict reading performs this deterministic check on every map when a previous key exists; text keys use the same encoded-range comparison (`alg:cbor:native-values-map-reader`). Transport instead uses the existing sorted-construction trace in (`alg:cbor:allowance-guide-transport-insertion`); its known departure from faithful reading and the later representation change are recorded in (`dec:cbor:account-transport-map-transition`). These are distinct operations, not optional ways to price one check (`tab:execution:account-composed-charges`).

**Algorithm (Transport search and insertion)** · `alg:cbor:allowance-guide-transport-insertion` After decoding a text key and its `X`, before entering its value, search the existing sorted completed pairs in increasing index order. With logical pair length `l` and `i=0`, execute `C(i,l)`; equality returns the end position. Otherwise execute `I C(existing_key_length,new_key_length)`. Unequal lengths determine order without reading key bytes; equal lengths execute `B(length,3)` through the block of first unequal byte, or all blocks on equality, using two reads and one comparison per position. Empty equal strings have no byte block and compare equal. Equality refuses `DuplicateMapKey` immediately, before the value. Greater returns position `i`; less executes `A(i,1)` and repeats, including the final `C(i,l)` when the search reaches the end. This is length-first text order, not the strict encoded-range comparison. After completing the value, insert the pair with `G(1,64) S(l,i) M(l-i,64) B(64*(l-i),2) B(64,2)`, in that order; both natural operations occur even for an empty suffix. Growth relocates the old vector as specified independently of the insertion shift. The shift and new-pair move obtain all their block permits before either mutates the vector; admission refusal releases unstarted bases but retains their administration, any completed growth and its requests. Move the admitted suffix right from the end, then fill the hole; block prices are for logical spans, not native padding. A failed search retains key-reading and search work, starts no value and makes no pair request. A later refusal retains completed child work and started requests, with owned resources settled through their retained leases. Thus search and insertion use only actual completed pairs, never claimed capacity (`dec:cbor:account-transport-map-transition`), (`alg:execution:allowance-guide-growth-trace`), (`alg:execution:allowance-guide-trace-settlement`).

**Algorithm (Semantic container loop)** · `alg:cbor:allowance-guide-container-loop` The root continuation is inline. Immediately after every definite container's head, execute `S(N,p) C(n,N-p)` for an array or `M(n,2) S(N,p) C(2n,N-p)` for a map. Failure of this necessary lower bound is malformed; success permits semantic traversal, not allocation from `n`. Only then store the semantic continuation and enter the child loop. A nested nonempty definite array/map, any indefinite array/map, or tag stores its continuation with `Append(128)` before descending; the iterative decoder accesses that slot in place rather than repeatedly popping and copying a full frame. An array with `r` remaining children executes `C(r,0)`; zero completes the suffix, otherwise execute `S(r,1) I H child-suffix X`, append the completed value if owned, and repeat with the decremented count. A map counts pairs: `C(r,0)`, then, if nonzero, `S(r,1) I H key-suffix X`, the key-order trace in strict reading when a previous key exists or the transport insertion search after every key, `I H value-suffix X`, then the strict owned pair append or transport insertion, and repeat. A non-text transport key refuses at its decoded type dispatch. The outer caller supplies the container's final `X`; the root reading releases its separately allocated semantic buffer before return under (`alg:cbor:allowance-guide-backing-buffer`). Indefinite loops omit the remaining-count operations; `I PeekBreak H` discovers each next child or break, with map state requiring the second child before allowing break. Tags have one statically known child, no count loop. The formula is the sum of these ordered primitives over the actual children, plus the necessary lower-bound and growth traces; the one-limb array-loop control costs `2(n+1)+2n+n=5n+2` base W and `3n+1` admissions, excluding children and appends. A one-limb map loop costs `6n+2` base W and `4n+1` admissions, excluding children, key comparisons and appends (`dec:execution:iterative-accounted-walks`), (`tab:execution:account-composed-charges`).

**Algorithm (Container backing trace)** · `alg:cbor:allowance-guide-container-trace` `check_container` uses structural `H`: no preferred-width comparison or semantic-profile refusal, and well-formed indefinite children are permitted because the public seam has no reading-mode argument. It starts `E` for the backing check, after the caller has already inspected the container head: it is a separate public traversal, not part of decoding. For a map execute `M(n,2)`; for an array use `n` unchanged. Execute `S(N,p) C(obligations,N-p)` as the one-byte-per-child necessary test; failure is malformed without item allocation. Keep the root continuation inline, with no request. At each iteration execute `C(remaining,0)`; zero closes that frame with `X`. Otherwise execute `S(remaining,1) I`, then the next child's `H`. Definite string children execute `R(n) X`; scalar children execute `X`; tags establish one child obligation; indefinite children follow (`alg:cbor:allowance-guide-indefinite-backing`); arrays and maps establish their obligations with the same map multiplication and necessary test. A nonempty nested continuation uses `Append(128)` before descent; an empty nested container closes without a stack slot. The nested head's `E` is its entry, so do not add another. The backing walk is a traversal: its starting `E` proposes the checked container's own depth, and each child head's `E` proposes one more than its parent, so a depth ceiling can refuse inside the backing walk before semantic reading reaches that child (`def:execution:account-dimensions`). A continuation pop is structural exit bookkeeping; no recursion or extent-sized item vector is used. Nested containers continue this same structural walk; there are no recursive public checks or later decoder credits (`rule:cbor:allowance-guide-backing-reuse`). Its temporary buffer is governed by (`alg:cbor:allowance-guide-backing-buffer`); release is included before the check returns. This proves backing, not UTF-8, key order, preferred float representation or tag semantics; those semantic checks belong to subsequent reading. The root frame's final `X` is the check's exit, distinct from the decoder's later value exit. The formula is the ordered sum over encountered frames and children, including `G` requests at encountered stack high-water marks; a declared count with no children cannot cause work proportional to that count (`alg:cbor:extent-container-backing`), (`dec:cbor:account-extent-seam`).

**Rule (No implicit backing preflight or credit)** · `rule:cbor:allowance-guide-backing-reuse` Every decoder definite-container head executes its necessary lower-bound trace, even if a caller already obtained a public token. Decoding performs no full backing pass and carries no inherited-witness state. Each public `check_container` starts fresh; within that invocation, nested structure continues the same iterative walk without another public check or an index. A prior check or leftover capacity cannot remove work from either trace. This fixes one sequence for each operation and prevents quadratic re-walking with nesting depth (`dec:cbor:account-full-backing`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Backing continuation buffer)** · `alg:cbor:allowance-guide-backing-buffer` Each full `check_container` invocation owns a fresh empty vector of dropless `[usize;16]` slots, charged at 128 logical bytes per slot. The root continuation is inline. Slot fields record kind, remaining obligations, start/cursor, string major and map key/value phase; unused words are zero. Counts are stored only after the remaining-slice lower bound makes them representable; indefinite modes use a flag instead of a sentinel count. Each encountered nested continuation uses `Append(128)` and geometric growth. The buffer holds no values or witness index. On every return, including malformed, exhaustion and host failure, release its current allocation using the retained `D`; a nonempty allocated buffer therefore adds 32 W at exit, with no fresh admission after a latch. Old replacements already pay their releases in `G`. Dropless slots need no input-sized destructor walk when abandoned. The checked result retains only the input loan and range, never this buffer. The decoder does not reuse this capacity: its semantic continuation vector is a separate fresh vector per root reading, with its own `Append(128)` requests and prepaid release before every return, including malformed, exhaustion and host failure. Successful no-allocation walks pay no release. The public walk and the decoder each settle only their own buffer; decoding does not invoke the public walk (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-logical-layout`).

**Algorithm (Indefinite backing children)** · `alg:cbor:allowance-guide-indefinite-backing` An indefinite child inside a definite transport container is walked to its actual break, not treated as an empty definite value. Store one `Append(128)` continuation, even if the first candidate is a break; no declared-count multiplication or necessary-size test applies to that child. At each candidate execute `I` and `PeekBreak`, then `H`. `PeekBreak` is `C(input_length,cursor)` followed, only when a byte exists, by a one-byte block containing a read and equality comparison with `0xff` (base 2); missing input is malformed after the comparison. It costs `514+514=1028` W for one-limb state. This paid preview determines whether `H` proposes the container's own depth for a break or child depth for a real child; `H` keeps its own paid lookahead and read. An array walks each non-break child by the normal backing dispatch. A map alternates key/value phase, walking both; a break in value phase is malformed after its `H`. A string requires each non-break head to be definite and of the same major, then executes `R(n) X`, without UTF-8 checking or payload copying. A mismatched or indefinite chunk is malformed after its head. A valid break closes the indefinite frame with one `X`; it is not an extra value exit. Definite descendants inside this walk use the normal backing loop, without a separate preflight. The enclosing definite loop consumes one obligation for the entire indefinite child (`alg:cbor:allowance-guide-container-trace`), (`def:execution:account-dimensions`).

**Algorithm (Stream and prefix traces)** · `alg:cbor:allowance-guide-external-traces` `check_stream(received,end,declared)` executes `E K(1)` to test `end`; if false it returns incomplete with `X`, without comparing an advertised final size or requesting storage. If true it executes `C(received,declared)` and then `X` when `received >= declared`, otherwise returns malformed after the comparison. It consumes no source octets and performs no source dispatch. Pulls from the source, including a final empty pull, and the growth of received storage are charged by the source owner's admitted adapter, not by this seam; this guide fixes no source trace (`dec:execution:allowance-guide-sequence-scope`), (`open:execution:account-adapter-evidence`). `check_prefix(declared,available)` executes `E C(declared,available)` then `X` on sufficient backing, otherwise ends after the comparison. Prefix grammar decoding, original-byte retention and consumed-length calculation are the caller's prior trace; this seam does not interpret grammar. These formulas are respectively `4+1+[comparison]+1` and `4+comparison+1` on success (`sig:cbor:account-extent-interface`), (`alg:cbor:extent-stream-backing`), (`alg:cbor:extent-prefix-backing`).

**Decision (Logical element operands)** · `dec:execution:allowance-guide-layout` Apply the Accounting design's fixed 32-byte value, 64-byte pair and 128-byte continuation prices to every typed request and move. Native representations satisfy the design's compile-time upper bounds; allocator rounding and compiler layout do not choose a price. The continuation's logical-capacity word remains part of its slot. Backing uses the dropless slot described below, while semantic traversal uses the native frame plus its capacity word. Caller-provided bridge scratch is outside this conversion (`dec:execution:account-logical-layout`), (`alg:cbor:allowance-guide-backing-buffer`).

**Table (Logical layout operands)** · `tab:execution:allowance-guide-layout-operands` The charged sizes are fixed numbers, not `size_of` results. The native shapes below identify the representations whose upper-bound assertions the implementation must carry; no stable Rust ABI is asserted (`dec:execution:account-logical-layout`).

|Operand|Exact element and retained field shapes|
|-------|---------------------------------------|
|32 logical bytes|The `Value` enum variants in order: `Unsigned(u64)`, `Negative(Negative)`, `Bytes(Bytes)`, `Text(Text)`, `Array(Array)`, `Map(Map)`, `Tag(Tag)`, `Bool(bool)`, `Null`, `Simple(Simple)`, `Float(Float)`. Wrapper payloads are respectively `u64`, `Box<[u8]>`, `String`, `Vec<Value>`, `Vec<(Value,Value)>`, `{number:u64,item:Box<Value>}`, `u8`, and `{width:FloatWidth,bits:u64}`. `FloatWidth` has the unit variants `Half,Single,Double`.|
|64 logical bytes|One native `(Value,Value)` tuple, not two pointers or an estimated pair width.|
|128 logical bytes|One native `(decode::Frame,usize)` tuple. `Frame::Array` has `items:Vec<Value>,remaining:usize,indefinite:bool,start:usize`; `Frame::Map` has `entries:Vec<(Value,Value)>,remaining:usize,indefinite:bool,pending_key:Option<Value>,previous_key:Option<(usize,usize)>,start:usize`; `Frame::Tag` has `number:u64,start:usize`. The tuple's second field is logical item/pair capacity.|
|Backing slot: 128 logical bytes|One dropless `[usize;16]`; native size must be no greater than 128. No owned child or per-item witness index is stored.|
|Bridge slot (legacy)|Native `frame::Frame` with `expected:Option<usize>,seen:usize,direct:usize,pending:bool,prior:Option<(usize,usize)>,key:Option<(usize,usize)>`; caller supplies its storage.|

**Algorithm (Allocation and growth trace)** · `alg:execution:allowance-guide-growth-trace` `Allocate(n,S)` executes `C(n,0)`; zero returns without a request. Otherwise execute `M(n,S)`, admit and retain one `D` close permit, then admit and start `Q(n*S)` before the host request. The retained `D` spends administration now and base 32 W only when release starts; a failed request releases that unused base hold. `G(a,S)` for a buffer of logical length `l` and capacity `c` executes `A(l,a) C(l+a,c)`; if it fits, return. Otherwise execute `M(c,2) C(l+a,2c)` to choose `c'=max(l+a,2c)`, then `M(c',S)`, retain a new `D`, and start `Q(c'*S)`. With a successful new allocation, move the `l*S` existing octets with `B(l*S,2)`, then spend the old buffer's already retained release. Append itself is `G(1,S) B(S,2)`; it moves one element into the new slot. Batch byte append is `G(a,1) B(a,2)`. Length/capacity state publication belongs to the admitted operation, not a second arithmetic charge for the same addition. Obtain all move-block permits before moving any element when partial movement would invalidate the source; rejected reservation releases those base holds while keeping their administration. Empty first growth to one element requests `S`; repeated unit append requests `S,2S,4S,...,2^ceil(log2(n))*S` through final nonzero length `n`, omitting the last term when already listed. Sum is `(2^(ceil(log2(n))+1)-1)*S`; old-content moves total `(2^ceil(log2(n))-1)*S` octets. Exact known-length payload allocation is one `n*S` request, not this geometric series (`dec:execution:account-cleanup-reservation`), (`tab:execution:account-primitive-charges`).

**Decision (No implicit capacity work)** · `dec:execution:allowance-guide-capacity-work` Maintain logical capacity separately from any excess host capacity and issue the specified requests even when excess storage could avoid one. Use an explicit fresh allocation and element move for growth, so an allocator's realloc strategy cannot select a different copy charge. `Vec::reserve` and inspection of its unspecified growth are not the schedule. Reserved bytes and text compare transferred length with the reservation's admitted logical capacity, never `Vec::capacity()`; a logical mismatch refuses the transfer contract. Only after logical equality, check that the physical buffer has that length and capacity. Physical spare capacity is host resource failure, while a buffer length inconsistent with the transferred logical length is a contract failure; neither adds a charge or selects a charged operand or fallback. Both leave the buffer and its closing authority with the caller, without a completed transfer or an implicit shrink (`dec:execution:account-reserved-transfer`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`). An owned decoder unable to obtain its required exact-capacity representation returns host resource failure after the charged request and releases its buffer under retained close authority. This chooses a fallible exact-capacity route over hidden boxing allocation; qualifying its allocator behavior remains implementation evidence. Text retains its vector capacity in `String`, without boxing. Library typed moves obtain their ordered block permits before moving ownership, then start them together; a refusal during reservation leaves only the admitted administration. This reservation order is part of `G`, not a batching optimization interchangeable with immediate-start blocks. The byte cost prices the logical typed-slot span; it does not require reading uninitialized padding through byte references. Whole-pass safe text calls instead use their separately specified atomic boundary (`dec:execution:account-adapter-permits`), (`open:execution:account-guide-evidence`).

**Algorithm (Borrowed and owned transfer traces)** · `alg:execution:allowance-guide-transfer-traces` Borrowing an already checked slice executes `E I X`, no payload scan or request; an unchecked slice first needs its extent and text checks. For reserved bytes and text, let `n` be transferred logical length and `c` the logical capacity retained from the account's admission of that reservation. Transferring reserved bytes executes `E C(n,c) X`. Reserved text executes `E C(n,c) U(n) SafeText(n) X`; the first pass preserves the existing precheck and the second covers the admitted safe `String::from_utf8` call. Both admit `E` and then `C(n,c)` before examining physical compatibility. Logical inequality ends after `C` as `AdapterContractViolation`. After equality, a physical length different from `n` is `AdapterContractViolation`; physical capacity different from `c` is `HostResourceFailure`. The logical inequality and both physical boundary failures add no primitive or request and perform neither `X` nor, for text, `U` or `SafeText`. All three latch through the account's existing failure route, preserve the original buffer and closing lease, and report neither exhaustion nor completed transfer. Physical capacity is never a comparison operand, recorded logical capacity or selector of a charged branch. For bytes the success formula is `4 + (1+max(width(n),width(c))) + 1` base W plus administration; text adds the `U(n)` and `SafeText(n)` traces. Every admission refusal retains only its already performed prefix, and every boundary failure retains `E C(n,c)`; neither retries, shrinks nor invents a request. Invalid text on the first pass leaves the buffer unchanged; the second pass consumes only after its atomic permit is admitted. Reserved array transfer executes `E X` with no element traversal; reserved empty map transfer executes `E C(length,0) X`; a nonempty map ends after the comparison as the same latched `AdapterContractViolation`, preserving the map and its lease. These operations transfer the existing resource lease and admitted logical capacity as well as ownership; they do not request, copy or shrink its backing. Array and empty-map transfer observations also retain their reservation's logical slot capacity, multiplied by the fixed slot price, without reading physical capacity into an account figure. Ordinary Rust moves of the handle are structural bookkeeping, not a payload copy. General nonempty-map construction is the payload trace, not the empty-map transfer. A later disposal consumes retained close authority; it is not included in the transfer's work total (`dec:execution:account-cleanup-reservation`), (`impl:execution:allowance-guide-existing-owners`), (`dec:execution:account-reserved-transfer`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Exact bytes finalization)** · `alg:execution:allowance-guide-bytes-finalization` Internal decoder finalization differs from the public no-copy transfer: `FinishBytes(n)` executes `C(n,c)` against the buffer's logical capacity `c`. Equality permits the allocation-free vector-to-box conversion. Otherwise execute `Allocate(n,1) B(n,2) C(n,c')` with the new buffer's logical capacity `c'=n`, to obtain a separate exact-sized buffer, copy the payload and check the new capacity; conversion then spends the old buffer's retained release. Each conversion also requires the vector's physical capacity to equal its logical capacity: a difference is host resource failure after that comparison and releases the buffers under their retained authority, without a further attempt or implicit shrink. The host's capacity choice can therefore end the operation but never selects a different charge sequence (`cav:execution:account-algorithm-agreement`). A refused allocation/copy admission leaves the old buffer intact; a copy needed before ownership transfer reserves its blocks before moving ownership. The zero branch of `Allocate` supplies an empty vector without requesting storage, so this same sequence can release an old empty reserved buffer and produce the canonical empty box. The formula adds the comparison, and on the replacement branch the allocation trace, copy trace, second comparison and old release. A boxed-slice shrink hidden inside `into_boxed_slice` would otherwise leave request totals dependent on capacity rounding (`dec:execution:allowance-guide-capacity-work`), (`tab:execution:account-primitive-charges`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Counter growth trace)** · `alg:execution:allowance-guide-counter-trace` Counter administration is the existing nonrecursive algorithm, not `G`: evaluate the primitive's base deltas, calculate `L`, add `32L` work, find each counter/hold newly reaching greatest width `w>2` from these other deltas, and add exactly 32 W and `4w` request bytes for each. Record the new greatest width before considering the next admission. Width changes caused only by these growth additions are considered at the next admission. The logical request sequence for successive greatest widths 3, 4 and 6 is 12, 16 and 24 bytes, total 52, not capacities 4, 8 or a charge for the skipped width 5. The physical four-inline-limb representation does not cancel the 12-byte logical request at width 3. It does not generate a second charge when backing is physically obtained. Prepare arithmetic, refusal and close backing before productive start, including carry room, as the concrete count contract requires. A single scan per participating normalized limb computes widths, deltas and comparisons; multiplication uses its already charged schoolbook span. No recursively metered quote or attempted allocation on the refusal path is allowed (`alg:execution:account-growth-admission`), (`sig:execution:account-count-interface`), (`dec:execution:account-wide-failure-storage`), (`rule:execution:bounded-logical-work-units`).

**Decision (Ordered growth settlement)** · `dec:execution:allowance-guide-growth-settlement` Fix growth order to the five spent/peak fields in dimension order, the five held fields in that order, then `current_depth`, `allocation_requests`, `storage_requests`, `live_buffer_bytes` and `peak_buffer_bytes`. These are the account's logical counter identities; temporary arithmetic and prepared failure copies are backing for those identities, not additional counters selected by an implementation's local-variable count. Request observations count started logical requests, including virtual meter-growth requests, rather than a representation-dependent number of physical backing calls; width changes caused by growth-request observations join the growth-induced changes deferred to the next admission. Check the entire proposed admission against ceilings before committing any of it. Once admitted, spend administration, then start each required growth in that order, charging its contractual 32 W and `4w` bytes before preparing its backing. A physical preparation failure keeps that growth and its predecessors, releases the productive hold, and starts no later growth or productive action. Charge virtual inline growth at the same point. An all-or-nothing physical-growth debit would hide a started failed request, while unspecified growth order would leave failure totals unstable. Required carry/refusal backing is prepared ahead of this transition as required by the count contract, so recording the host failure needs no new allocation. A preparation failure before an admission can be formed has no admitted primitive or growth charge; it is a separate constructor/preparation failure, never an exhausted account (`dec:execution:account-admission-spend`), (`dec:execution:account-wide-failure-storage`), (`alg:execution:account-growth-admission`).

**Caveat (Comparison with existing work)** · `cav:execution:allowance-guide-source-traces` In the `decode.rs` walk behind the accounted entries of (`listing:execution:allowance-guide-retained-returns`), replace the uncharged break/header peeks, the whole-span `work` callback, native-capacity growth, transport's `values.len()` relocation approximation, strict `with_capacity(min(count,4))`, and implicit bytes boxing. The traces charge a separate head lookahead, real natural argument folds, actual copy spans and both text-validation passes where present. The decoder retains the source's `count > remaining_bytes` necessary test, with exact map multiplication and explicit charges; semantic reading establishes backing incrementally. The separate public token check adds a full walk that the source decoder does not perform. Transport keeps the source's sorted insertion and duplicate refusal, replacing its approximate search/shift charges with the fixed trace; only strict reading refuses descending input order. Transport sorting remains the known departure recorded in (`dec:cbor:account-transport-map-transition`). Validation-only paths still inspect heads and text but do not allocate materialized values; a later `completed` callback that rereads a head pays a fresh `H`. The normalized natural fold replaces the fixed scratch-array zero/copy in `read_argument`; those implementation instructions are not an additional logical acquisition pass. `frame.rs` caller scratch is not a host allocation, and its old account remains on the routes in (`dec:execution:allowance-guide-legacy-routes`); the future common-account completion illustration is `E C(roots,1) C(open,0) K(1) X`, with the scalar predicate testing the retained validity flag and each failure ending immediately. `value/budget.rs` supplies no-copy moves and both text passes, but its current `Bytes::take_reserved`, `Text::take_reserved`, `Array::take_reserved` and `Map::take_empty_reserved` accept raw vectors without an account, logical reservation or lease. The tests pass `vec!`, `to_vec` and `Vec::with_capacity` buffers directly. Those are legacy caller-owned ownership moves, not reserved transfers under this schedule. Their method names do not prove an admission. The accounted reserved transfers must carry the admitted logical capacity and existing resource lease with the buffer; it cannot infer a reservation from native capacity or retrospectively charge the caller's original allocation. A raw unadmitted buffer stays on the legacy route and cannot claim this trace or an accounted retained reservation (`dec:execution:account-reserved-transfer`). Fixed dispatch and debug assertions are not separately priced instructions. Old transport caps and overflow-as-limit checks do not survive as hidden validity decisions; transport sorting and duplicate refusal remain explicit until the native-value conversion. Observability callbacks remain separately admitted; disabling them does not remove any trace listed here (`cav:execution:account-algorithm-agreement`), (`impl:execution:allowance-guide-existing-owners`).

**Definition (Literal vector conditions)** · `def:execution:allowance-guide-vector-conditions` The following vectors start with zero spent and held counters unless stated; reserved-transfer vectors instead start after the reservation's admission with its resource and closing lease already held, report only transfer deltas, and retain one-limb account counters and holds unless stated, use unbounded selection or a sufficient bounded selection, and have one-limb operands, proposed deltas, counters and holds throughout unless stated otherwise. Consequently each ordinary admission adds 512 W. Totals stop at the named operation boundary, before later disposal, report formatting or observation. Representation sizes in every vector are the fixed logical 32/64/128 bytes. The vectors for payload suffixes exclude `H` and `X`, which are separately composed; this avoids charging a head twice. Request totals include only started requests and meter-growth charges, never spare capacity. A retained close permit contributes 512 W at reservation and 32 W at eventual release; tables say when it remains held. These are independently calculated expected values, not results from an implementation (`alg:execution:allowance-guide-trace-settlement`).

**Table (Charge-exact vectors)** · `tab:execution:allowance-guide-sequence-vectors`

|Name and input/operation|Arithmetic and expected W|Allocation-request bytes and retained state|
|------------------------|-------------------------|-------------------------------------------|
|`head-zero`: strict `00`, `N=1,p=0`, head only|Bases `4+2+3+2+2+1+2=16`; seven admissions: `16+7*512=3600`|0; major 0 payload suffix is empty; closing the scalar adds `1+512=513`, total 4113. Major 1 input `20` has the same trace.|
|`head-24`: strict `18 18`|Head read 2, then natural fold `5+2`; total bases `4+2+3+2+2+2+5+2+2+2=26`; `26+10*512=5146`|0; preferred-argument comparison included. The two arithmetic admissions are separate from the prepaid head read.|
|`head-short`: strict `19 00`, missing final byte|Bases through span comparison `4+2+3+2+2=13`; `13+5*512=2573`|0; malformed, no complete-head block or cursor addition.|
|`resident-three`: cursor 0 in three bytes, claim 3|`R`: `2+2+2+3*512=1542`; standalone wrapper adds `516+513`, total 2571|0; same suffix for borrowed bytes of length 3.|
|`resident-short`: cursor 0 in two bytes, claim 3|`2+2+2*512=1028`; standalone adds entry 516, total 1544|0; missing backing, no end-offset addition.|
|`text-a`: borrowed text suffix for payload `61`|`R(1)+U(1) =1542+(4+512)+(1+512)=2571`|0; major 3 suffix, no copy.|
|`bytes-copy-three`: owned bytes suffix for three backed bytes, logical capacity 3|`R=1542`; `Allocate=514+517+512+544=2087`; copy `6+512=518`; final capacity comparison 514; total `4661`|3; close base 32 remains held; release adds 32 W, not another admission.|
|`text-copy-a`: owned text suffix for `61`|`1542+1029+2087+(2+512)+1548=6720`|1; close base 32 held; the final 1548 is the quoted safe constructor.|
|`empty-array-backing`: standalone array claim 0 at empty cursor|`E S C C X`: `4+2+2+2+1+5*512=2571`|0 with the root continuation inline in the check; no child or item allocation.|
|`empty-map-backing`: standalone map claim 0 at empty cursor|Previous row plus `M(0,2)=5+512=517`: `3088`|0; major 5 obligation multiplication is charged even for zero.|
|`array-one`: strict borrowed `81 00`|Head 3600, necessary bound `514+514=1028`, loop 2055, child 4113, exit 513: `3600+1028+2055+4113+513=11309`|0; owned adds `Append(32)=3632+64+512=4208`, total 15517 W and 32 request bytes, retaining buffer close 32. Subtree-disposal reservation is separate.|
|`map-one`: strict borrowed `a1 00 01`|Necessary bound `517+514+514=1545`; prefix `3600+1545+2568+2*4113+513=16452`|0; strict owned adds `Append(64)=3632+128+512=4272`, total 20724 W and 64 request bytes, retaining buffer close 32.|
|`indefinite-bytes`: transport `5f 41 61 ff`, logical capacity 1|Outer head 3600; chunk `1028+3600+1542+3632+514+513=10829`; break preview/head `1028+3600=4628`; final comparison 514; exit 513: total `20084`|1; close 32 held.|
|`indefinite-array`: transport `9f 00 ff`|`3600+513+1028+4113+513+1028+3600+513=14908` before the child's owned `Append(32)`; transport reading is owned, so the total is `14908+4208=19116`|32 request bytes and close 32 held, with inline root continuation; an empty indefinite map `bf ff` requests nothing and costs `3600+513+1028+3600+513=9254`.|
|`stack-first`: first encountered nested continuation|`Append(128)=3632+256+512=4400`|128 bytes; close 32 held. No item vector is allocated by this stack operation.|
|`nested-backing`: standalone check of the outer array in `81 81 00`, cursor 1, claim 1|Root prefix 1544; outer child control/head 5141; inner lower bound 1028; stack append 4400; inner scalar loop/final `5654+514+513=6681`; outer final 1027; release 32: `1544+5141+1028+4400+6681+1027+32=19853`|128 request bytes, 0 remaining buffer close hold; semantic storage is not returned.|
|`decoder-count-check`: every definite array head, including nested or previously checked input|`S(N,p) C(n,N-p)=514+514=1028`; map adds `M(n,2)=517`, total 1545|0; no inherited-witness branch or full pass.|
|`nested-reading`: borrowed prefix `81 81 00`|`3600+1028+2055+3600+1028+4400+2055+4113+513+513+32=22937`|128 bytes for the semantic continuation buffer, released; no backing buffer is requested.|
|`indefinite-child-backing`: standalone outer check for `81 9f 00 ff`|`1544+5141+4400+(513+1028+4113)+(513+1028+3600)+513+1027+32=23452`|128 bytes, released. An empty map child in `81 bf ff` costs `1544+5141+4400+5141+513+1027+32=17798`.|
|`indefinite-string-backing`: standalone outer check for `81 5f 41 61 ff`|`1544+5141+4400+(513+1028+3600+1542+513)+5141+513+1027+32=24994`|128 bytes, released; no byte payload copy or UTF-8 pass.|
|`dangling-map-backing`: standalone outer check for `81 bf 00 ff`|`1544+5141+4400+(513+1028+4113)+5141+32=21912`|128 bytes, released after malformed break; no frame-success exits.|
|`missing-break-backing`: standalone outer check for `81 9f 00`|`1544+5141+4400+5654+513+514+32=17798`|128 bytes, released; missing preview byte ends after `C`, before its byte block or `H`.|
|`wrong-chunk-backing`: standalone outer check for `81 5f 01 ff`|`1544+5141+4400+5141+32=16258`|128 bytes, released; wrong major ends after chunk `H`, without reading the trailing break.|
|`transport-map-descending`: owned prefix `a2 61 62 00 61 61 01`|Head/bound `3600+1545`; pair control 4622; children `2*10833+2*4113=29892`; searches `514+2056=2570`; insertions `5303+6615=11918`; exit 513: `54660`|194 request bytes: two key buffers of 1, then pair capacities 64 and 128. Result stays sorted `a,b`; 96 W of buffer close credit remains. Strict borrowed reading refuses descending order after the second key: `31874-513-4113-514-513+2573=28794` W, 0 bytes; 31874 is its full trace without the comparison.|
|`transport-map-ascending`: owned prefix `a2 61 61 00 61 62 01`|Search visits one key then end: `2056+514+514=3084`; second insertion shifts no pair, saving 640: `54660+1028-640=55048`|194 request bytes; same retained buffer credit as descending order.|
|`transport-map-duplicate`: owned prefix `a2 61 61 00 61 61 01`|Through first pair: `3600+1545+1541+10833+514+513+4113+5303=27962`; second key/control/search: `1541+10833+2056=14430`; total `42392`|66 request bytes: key 1, first pair 64, second key 1. `DuplicateMapKey` precedes second value and pair growth; 96 W buffer-close credit remains before cleanup.|
|`transport-search-length`: one existing key, different lengths or two empty keys|`C(i,l) I C(existing_length,new_length)=514+513+514=1541`; greater returns position 0; equal empty keys refuse; less adds `A(i,1) C(i,l)=1028`, total 2569|0; unequal lengths and empty keys execute no byte block.|
|`transport-insertion`: completed pair, sufficient allowances, old close credit already held when nonempty|First search 514; one equal-length one-byte greater/duplicate search `514+513+514+515=2056`. First insertion `3632+514+517+0+640=5303`; insertion before one pair `3632+640+32+514+517+640+640=6615`; insertion at its end `6615-640=5975`|Search requests 0; first insertion requests 64; either insertion into length/capacity 1 requests 128. These are search/insertion boundaries, excluding already decoded children.|
|`decoder-short-count`: prefix `82 00`|Head and failed necessary bound: `3600+514+514=4628`|0; malformed before reading any child or requesting item storage.|
|`decoder-truncated-child`: prefix `82 00 18`|Borrowed: `3600+1028+1541+4113+1541+2573=14396`; owned adds first `Append(32)=4208`, total `18604`|Borrowed 0; owned 32 request bytes and 32 W buffer-close credit before cleanup. The present child is completed; the second head finds its missing argument before any second append.|
|`tag-borrowed`: strict `c0 00`|Tag `H`, child `H X`, tag `X`: `3600+4113+513=8226`|0 with inline root continuation; owned tag adds `2087+64+512=2663` W, requests 32 bytes and retains close 32.|
|`simple-extended`: major 7 suffix with argument 32|`C(32,32)=2+512=514`|0; argument 31 follows the same charge but is malformed. Bool/null suffixes cost 0.|
|`float-half`: strict major 7 suffix for half 1.0|Half widening: 13 admissions, base 23; reduction: 21 admissions, base 25; strict comparisons: two admissions, base 3. Total `23+25+3+36*512=18483`|0; transport finite suffix adds its finite predicate and omits the strict comparisons: `23+2+25+35*512=17970`.|
|`stream-open`: received 2, end false, claim 3|`E K X`: `4+1+1+3*512=1542`|0; incomplete.|
|`stream-short`: received 2, end true, claim 3|`E K C`: `4+1+2+3*512=1543`|0; malformed; equal counts add exit 513, total 2056.|
|`prefix-backed`: declared 2, available 3|`E C X`: `4+2+1+3*512=1543`|0; reversing operands refuses after `E C`, total 1030.|
|`borrow-transfer`: checked slice|`E I X`: `4+1+1+3*512=1542`|0; no byte inspection.|
|`bytes-transfer`: logical length `n=3`, admitted capacity `c=3`, compatible physical buffer|`E C X=(4+512)+(2+512)+(1+512)=1543`|0 additional request bytes; logical capacity 4 instead refuses after `E C=516+514=1030` as a contract failure, preserving input and lease. With `n=c=3`, physical capacity 4 instead gives host resource failure at the same 1030 W prefix.|
|`text-transfer`: logical length `n=1`, admitted capacity `c=1`, compatible buffer, payload `61`|`516+514+(516+513)+(517+514+517)+513=4120`|0 additional request bytes; payload `ff` refuses in first `U` block: `516+514+516=1546`. Logical capacity 2 is a contract refusal after 1030 W; physical capacity 2 with `n=c=1` is host resource failure after the same 1030 W, before any text scan.|
|`transfer-physical-capacity`: bytes or text, `n=c=1`; physical capacity 2 or symbolically `2^32`|Both reach the same `E C(n,c)`: `(4+512)+(2+512)=1030`, independent of physical capacity width|0 additional request bytes; host resource failure preserves the buffer and lease; neither physical magnitude is a charged operand. A compatible physical capacity 1 has the same 1030 W prefix, then its success suffix: bytes 513, text `1029+1548+513=3090`.|
|`transfer-logical-wide`: bytes or text, `n=1,c=2^32`; incoming allocation-request counter `2^32`, all other charged/held counters one limb|The counter gives `L=17`, administration 544; logical comparison base `1+max(1,2)=3`. Delta `E C=(4+544)+(3+544)=1095`|0 additional request bytes; logical inequality is a contract refusal before physical inspection or text scanning. Prior requests and close credit remain. Changing physical capacity changes none of these operands.|
|`safe-text-a`: admitted safe pass for one byte|Quote `M(1,4)=5+512=517`, `A(4,1)=2+512=514`, atomic pass `4+1+512=517`; total `1548`|0; a refused quote or call keeps its completed prefix. A started rejecting call keeps 1548 W; ownership is restored by the safe conversion error.|
|`array-transfer`: any existing reserved array|`E X=516+513=1029`|0; no iteration over its elements.|
|`empty-map-transfer`: reserved map length 0|`E C X=1543`|0; length 1 refuses after `E C=1030`.|
|`key-equal`: adjacent encoded one-byte ranges `00`, `00`|`I S S C B(1,3)`: `1+2+2+2+3+5*512=2570`|0; duplicate; descending one-byte ranges have the same total.|
|`first-byte-growth`: `G(1,1)` from length=capacity=0|`A C M C M`: bases `2+2+5+2+5=16`, plus five administrations 2560, close reservation 512 and request 544: `3632`|1; no old-content move; append adds `2+512=514`, total 4146; close 32 held.|
|`growth-series-five`: byte buffer, five unit appends|Request sequence `1,2,4,8`, sum 15; relocated spans `0,1,2,4`, sum 7. Four growing prefixes `4*3632`, three move blocks `2*7+3*512`, three old releases `3*32`, one fitting prefix `2+2+2*512=1028`, five appended-byte blocks `5*514`: total `14528+1550+96+1028+2570=19772`|15; final close 32 held; its release gives 19804 W.|
|`bytes-refit-three`: finalization of length 3, logical capacity 4|`514+2087+518+514+32=3665`|3 additional request bytes; old close spent, new close 32 held. If the replacement's physical capacity differs from 3, host resource failure follows its comparison and spends its close 32: 3697 W and 3 request bytes.|
|`meter-width-three`: work spent `2^64-1`, other counters/holds zero, next `E`|Incoming work has two limbs: `L=17`, admin 544, base 4, one growth 32: delta `580` W|12 logical request bytes; physical four-inline-limb backing need not request. New work width is three.|
|`meter-next`: immediately after previous vector, next `E`|`L=18`, admin 576, base 4, no new greatest width: delta `580` W|0 additional request bytes.|

**Caveat (Unconverted completion boundary)** · `cav:execution:allowance-guide-bridge-finish` A future bridge completion that prescribed `E C C K X` for roots 1, open 0 and valid true would price `4+2+2+1+1+5*512=2570` W; roots 0 would refuse at the first comparison after `516+514=1030` W, and valid false would end before exit at 2057 W. No converted route in this guide binds to that example; its operation owner must fix its own trace before it becomes acceptance evidence (`dec:execution:account-operation-traces`), (`impl:execution:allowance-guide-existing-owners`).

**Algorithm (Flat array capacity arithmetic)** · `alg:execution:allowance-guide-array-capacity` For strict whole-input reading of a flat definite array of `n` one-byte unsigned children, `256 <= n <= 65535`, all counters and operands here have one limb. The header costs 6178; the necessary bound 1028; semantic control `1541*n+514`; children `4113*n`; exit 513; final input comparison 514. Borrowed reading is therefore `5654*n+8747`. At `n=11867` this is `67096018+8747=67104765` W; the next child makes 67110419 W, beyond `2^26=67108864`. For owned reading, let `k=ceil(log2(n))`. Item capacities are `1,2,...,2^k`, requests total `32*(2^(k+1)-1)` logical bytes, and there are `k+1` growths. All appends together cost `1604*n + 2604*(k+1) + 64*(2^k-1) + 512*sum(j=0..k-1,ceil(2^j/32)) + 32*k` W: 1604 per fit-and-move, 2604 extra per growth, old-content move bases, their block administration, and old-buffer releases. The final buffer retains 32 W close credit. For `k>=5` the block-count sum is `4+2^(k-5)`; at the default boundary `k=14`, the append overhead is `39060+1048512+264192+448=1352212`. Owned reading thus costs `7258*n+1360959`; at `n=9058`, `65742964+1360959=67103923` W plus 32 held, and the next child costs 67111181 W plus 32 held. Requests total `32*32767=1048544` bytes, below `2^25`; semantic depth is two and the root continuation is inline. These are materialization boundaries with no additional observer, callback or subtree-disposal reservation; those caller obligations reduce available work and are not free. A caller requesting a public token additionally pays that separate walk (`arg:cbor:account-full-backing`), (`def:execution:allowance-guide-trace-state`).

**Table (Refusal vectors at every admission)** · `tab:execution:allowance-guide-refusal-vectors` Apply the indexed rows to every admission of every successful trace above, including each block of a multi-block run. This gives fixed prefix expectations at all admission points, rather than testing only a final total.

|Named vector family|Ceiling or fault and arithmetic|Expected retained result|
|-------------------|-------------------------------|------------------------|
|`cut-i`|At every immediate-start primitive, set work ceiling to its preceding spent plus preceding held work plus its full admission cost minus one; other dimensions sufficient. For traces without retained holds this is `sum(t_1,...,t_i)-1`.|Refuse admission `i`; spent is the preceding spent prefix, with the corresponding started-request prefix. For `head-zero`, costs are `516,514,515,514,514,513,514`; prefix spends are `0,516,1030,1545,2059,2573,3086`. Apply the same rule to every expanded block, branch and portable trace.|
|`transfer-cut-i`|For `bytes-transfer`, costs are `516,514,513`; preceding delta spends `0,516,1030`; cumulative one-short offsets `515,1029,1542`. For `text-transfer`, expand `U` and `SafeText`: costs `516,514,516,513,517,514,517,513`; preceding spends `0,516,1030,1546,2059,2576,3090,3607`; one-short offsets `515,1029,1545,2058,2575,3089,3606,4119`. Add incoming spent work and retained close hold to each offset for its ceiling.|Each cut keeps the stated preceding delta spend and 0 additional request bytes; input and prior close authority remain. Host mismatch after the comparison prevents reaching the success-suffix cuts, not the same-prefix admissions.|
|`transfer-wide-cut`|For `transfer-logical-wide`, costs `548,547`; preceding delta spends `0,548`; cumulative one-short offsets `547,1094`, plus incoming spent work and close hold. For `transfer-physical-capacity`, costs remain `516,514`, prefixes `0,516`, offsets `515,1029` even at physical capacity `2^32`.|0 additional request bytes; an admitted logical comparison ends in the specified contract or host failure at 1095 or 1030 W, never exhaustion. A refused comparison retains only 548 or 516 W respectively.|
|`unstarted-i`|Admit primitive `i`, then drop without start.|Previous spend plus its admin and growth only. At zero state, unstarted `E` leaves 512 W and 0 request bytes, not 0 or 516.|
|`copy-reserve-cut`|For a 1025-byte typed relocation `B(1025,2)`, refuse its second block admission after reserving the first.|First block base is released; 512 W remains spent, no element moved. Starting both blocks spends `2050+1024=3074` W before the move; no additional copy admission occurs.|
|`allocation-byte-cut`|At `Allocate(3,1)`, allocation-byte ceiling 2, work sufficient.|Comparison, multiplication and close reservation spend `514+517+512=1543`; request admission refuses; 0 request bytes, unused close base released.|
|`allocation-host-fault`|At the same allocation, permit sufficient, host request fails.|`2087` W, 3 request bytes; unused close base released; no copy or successful resource is reported.|
|`close-reserve-cut`|After the first two operations of `Allocate(3,1)`, refuse the retained release admission.|Spent `514+517=1031` W, 0 request bytes; no host request starts.|
|`relocate-cut`|Byte buffer logical length=capacity=1 with its old close 32 already held; `G(1,1)` obtains a new capacity-2 buffer but refuses the move-block admission.|Delta before cleanup `3632` W and 2 bytes requested; releasing the new buffer adds its prepaid 32 W, total delta 3664. Old buffer and old close hold remain intact.|
|`growth-byte-cut`|The `meter-width-three` input with allocation-request ceiling 11, sufficient work and other dimensions.|Refuse the entire admission before administration; retained delta 0 W and 0 request bytes, not a partial 12-byte charge.|
|`depth-cut`|At any value-entry `E` of absolute semantic depth `d`, set depth ceiling `d-1`, other dimensions sufficient.|Refuse that admission with zero additional W or request bytes; retain its preceding trace prefix. Helper entries do not add semantic depth.|
|`nested-depth-cut`|Standalone outer check of `81 81 00` with depth ceiling 2; refuse the grandchild's `E` after stack allocation.|Prefix `1544+5141+1028+4400+1541=13654` W, then retained release 32: 13686 W and 128 request bytes; no semantic walk starts.|
|`typed-request-cut`|First `G(1,32)` with logical allocation ceiling 31 and sufficient work.|Five quote primitives cost 2576 W and release reservation costs 512 W; request admission refuses: 3088 W, 0 request bytes, unused close base released on both 32- and 64-bit targets.|
|`growth-backing-fault`|Work spent `2^128-1`, other counters/holds zero, next `E`; first width-5 backing preparation fails after growth starts.|`L=19`, so retained delta `608+32=640` W and 20 request bytes; productive base 4 is released. Success would be 644 W and 20 bytes. A separate failure before admission formation retains 0 of these deltas.|

**Verification (Trace evidence boundary)** · `verif:execution:allowance-guide-trace-evidence` The literal vectors and indexed refusal families fix expected behavior under this revision's schedule; they are not executed codec evidence. Controls check native-size upper-bound assertions, multi-block payloads, successful and refused stack growth, nested definite/indefinite values, logical-capacity contract refusal, physical mismatch after the same logical prefix, and source adapter ownership. Reserved-transfer controls pair equal logical length/capacity/account state with different physical capacities, retain identical comparison charges and observations, and distinguish host failure from both exhaustion and completed transfer; the wide physical-capacity example is symbolic and needs no enormous allocation. A counted witness shows that dependency validation and construction have no unaccounted pass or request. Common controls also compare a serial successor after settled speculative descendants, fixed content handed over before final outcome, one logical delivery under different host fragments and poll counts, finite-action ending after bounded non-progress, retained closes on either side of a join at the same declared checkpoint, and full preparation with warm or cold physical caches when no repeated-use declaration exists. Retained-owner controls compile a borrowed result beyond a short Lane loan and use the same lane again, reject escape or finishing its account, and preserve the original owner through refusal, child completion, join, early or late physical release, pending close and failed close. The accounted owned-data readers and reserved transfers, not trace arithmetic alone, must run their existing vectors and retain source/input custody on refusal. Only owned-result escape, owned conversion and report-owner-drop controls wait for the qualified shared provider. These controls compare prescribed charges, holds, outcomes and completed totals, including the diagnostic slot for a speculative ending or host failure, without requiring the same first refused parallel child. These implementation obligations remain with the Accounting and Foundation owners under the separate guide-evidence condition; source, observation and grammar adapters retain their admission owners. An arithmetic table cannot qualify an adapter or prove allocation-return behavior (`verif:execution:account-retained-binding`), (`verif:execution:account-parallel-delivery`), (`verif:execution:account-finite-actions`), (`verif:execution:account-logical-reuse`), (`dec:execution:account-closing-transitions`), (`open:execution:account-guide-evidence`), (`open:execution:account-adapter-evidence`).

## Proof obligations and controls · `sec:execution:allowance-guide-proof`

**Argument (Ownership and failure precedence)** · `arg:execution:allowance-guide-proof` The admission linearization point is before the primitive; the lease transfer point is before taking responsibility for a resource; the extent verdict point is after its metered backing check. These three points establish that a failed next action neither uses unpaid work nor loses the prior owner's resource, and that completed missing backing is not masked by a speculative reservation. A started host request or resolver call retains its charge and can fail with its own cause. A cancelled or exhausted operation reports incompletion and retains only already completed findings; it cannot publish a partially sealed subject (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`def:cbor:extent-refusal-precedence`).

**Argument (Assertions and controls)** · `arg:execution:allowance-guide-assertion-intro` Implementation assertions apply only to adopted invariant routes; each requires an adjacent valid case and a deliberately broken case that reaches that exact predicate. The following table assigns their intended code boundary and evidence (`rule:practice:assertion-labels`), (`rule:practice:invariant-adoption`).

**Table (Assertion routes)** · `tab:execution:allowance-guide-assertions`

|Region|Invariant and predicate|Valid neighbour|Broken control|
|------|-----------------------|---------------|--------------|
|`account.rs` admission|(`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`): admitted spent plus held plus next cost stays within each bounded ceiling|exact-ceiling primitive|inject one-short ceiling before action; assertion test reaches the checked sum|
|`account.rs` latch|(`inv:execution:exhaustion-cannot-masquerade-as-completion`): no productive permit after failure|prepaid close after refusal|attempt a zero-delta productive permit after latch|
|`extents.rs` result|(`inv:composition:availability-and-completeness-claims-remain-honest`): checked extent has completed backing proof|backed small string|truncate the payload after the head and attempt checked construction|

**Argument (Selected paths)** · `arg:execution:allowance-guide-case-intro` The cases below choose independent literal inputs and expected observations, not a recomputation of the implementation's own arithmetic. The codec test battery and package-local recorder own the codec and account cases. A case whose support names a source owner or a lane-aware provider instantiates the common account controls at that owner's actual account boundary, consuming this account, and records a missing binding as its prerequisite rather than a guessed expectation (`verif:execution:account-focused-controls`), (`verif:testing:design-account-controls`), (`prin:practice:review-confidence`).

**Table (Focused path to case)** · `tab:execution:allowance-guide-cases`

|Case and input|Path and expected observation|Support and limit|
|--------------|-----------------------------|-----------------|
|`selection-516`: zero state, structural event|absent selects defaults; bounded 516 succeeds, 515 exhausts before action, zero refuses, unbounded and sufficient bounded produce 516 W|`AccountProbe` primitive trace; real account, no CPU-time claim|
|`widen-held`: injected small limb capacity and independently calculated arithmetic|exact sum, multiplication, hold settlement and width charge; growth allocation failure is host failure|scoped `AllocationPlan` at count growth; real fallible allocation|
|`one-latch`: two phases individually affordable but jointly one short|one cumulative refusal, zero-delta next admission refused, resolver recorder observes no new call|`AccountProbe` and resolver-call hook; excludes resolver-internal work|
|`close-after-stop`: resource acquired with quoted abort|productive exhaustion, then only prepaid close; spent and held differ in snapshot|account lease and package-local close event; no delivery guarantee|
|`close-checkpoint`: retained reservation physically released before or after its declared checkpoint|identical spent, held, live, peak and counter widths at that checkpoint; a failed late release retains the obligation|account lease, receiving lane and predecessor/occurrence trace; no completion claim from physical drop|
|`release-recorded-contradiction`: a successful physical outcome recorded before its release permit completes|`failed(&mut self, cause)` returns `Err(InvalidState)` without charge, stop or replacement of the recorded success; a matching `succeeded` also returns `InvalidState`; `complete_recorded` returns `Ok(None)` and settles once; any later signal or completion returns `Duplicate`. With a recorded failure instead, both signals return `InvalidState` and `complete_recorded` returns `Ok(Some(stop))` selecting the retained closing cause, with capacity and the remaining obligation kept; without a recorded outcome `complete_recorded` returns `InvalidState`|the same retained reservation and mutable release permit, with unchanged capacity and cause after each refused signal (`dec:execution:account-release-signals`)|
|`carrier-wide`: counters above 64 bits and the edition-0 carrier under the producing revision|exact minimal big-endian round trip; leading zero, inconsistent dimension and unbounded origin refused|report reservation and expected fields derived from (`listing:execution:account-exhaustion-cddl`); encoding attempt may fail separately|
|`resident-truncation`: `5a ff ff ff ff`|enough work yields malformed before payload allocation; insufficient head work yields exhaustion|actual accounted reader and allocation recorder|
|`container-prefix-stream`: short nested container, truncated prefix, streamed short payload|completed missing backing is malformed; early exhaustion remains exhaustion; a short received count is malformed only at end of input|actual iterative walk and count-only stream check; source pulls and remote I/O time excluded|
|`backed-host-failure`: backed input and failing request|host failure retains account request charge and input owner|scoped allocation fault at actual host request|
|`finite-ending`: an admitted finite action reaches its configured non-progress attempt bound with partial content|ActionEnded retains the partial owner, starts no further action and claims no completed page or exhaustion|source owner and account recorder; host attempts do not create charged occurrences|
|`speculative-diagnostic`: where an implementation carries out a prescribed speculative action, that action ends or its host request fails while its account remains determinable and settleable|prescribed charges and fixed content remain; a diagnostic occupies its prepared slot without an account-wide stop|lane-aware provider. Unresolved: the lane-aware diagnostic binding is supplied. Settles with (`open:execution:account-speculative-capability`).|
|`serial-successor`: a required serial step follows a result with speculative descendants|successor admission waits for the preceding account to settle; exhaustion there prevents it in every permitted arrival order|fork envelope and settled-account comparison; fixed content retains its earlier handoff|
|`logical-delivery`: one prescribed page fragmented or polled differently|one page charge and identical logical capacity and copy blocks; incomplete page remains incomplete|admitted source adapter; physical polls and fragments select no charge|
|`reuse-default`: the same decoding question repeated in one process after warm or cold allocator history and with or without spare buffers|the full trace and an identical account in every repetition, because the codec declares no repeated-use action|logical trace comparison, not allocator or cache telemetry|
|`fork-join`: two declared children with zero local deltas|fork spends 3116 W, holds 32 W metadata release plus the prepaid join quote, and requests 1536 logical bytes; join spends one 516 W composite event and the prepaid 32 W release, ending at 3664 W with no per-child merge charge|real Lane and Fork capabilities with the declared roster, account recorder and child completion|
|`borrowed-retained-reader`: each accounted owned-data reader returns from a short Lane loan|the caller reads the decoded `Value` through the owner; a prefix also exposes consumed length and remaining input; reads leave accounting unchanged, a later call can use the Lane, the result cannot escape or finish its account, and a refusal retains the actual partial owner|compile, runtime and applicable Miri evidence for the distinct accounted reader names and their accessors, including prefix input loan|
|`borrowed-validation`: canonical input with a checked item and a trailing-byte refusal|`validate_canonical_bytes_accounted` supplies provisional `CanonicalItem` loans through the selected lane and returns success only after whole-input checking; the visitor's declared work is admitted separately and the old validation entry retains its former account|actual shared grammar path, item fields, head/text vector and refusal prefix|
|`borrowed-retained-transfer`: each reserved bytes, text, array and empty-map transfer|an acquired reservation and its original child authorities construct `ReservedBuffer`; the result exposes its converted payload without settling, while refusal returns the actual input owner with its cause; early and late release give the same account and one release observation|actual accounted transfer route and recorder, with logical and physical capacity controls; a raw `Vec` cannot claim the reserved trace|
|`retained-join-close`: retained child result, child completion and join|the original record survives and closes at the receiving checkpoint without revising child deltas; pending or failed close returns the actual owner, and dropped or forgotten authority does not certify checked finish|borrowed lease and stable reservation record; owned escape waits for provider qualification|
|`deep-iterative`: fixture beyond prior 128 and 256 guards|sufficient bounded and unbounded paths complete on a small-stack thread; explicit smaller depth refuses|real traversal plus static path audit; does not prove all adapter paths|

**Verification (Selections)** · `verif:execution:allowance-guide-selections` The implementation change must run the repository's current `ci/check.sh` entry in its qualified environment, including `cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive --offline --locked --profile gate` and its selected `--release` counterpart. The account recorder controls additionally require `cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --offline --locked --profile gate`; this is an integration request until selected by the entry. Document declaration and release declaration selections apply where the converted route reaches them. The package owner puts focused tests in its existing test modules, so no new test target is needed. No guide command here is an executed code result. The detached syntax-provider witness must use its selected manifest without a CBOR or execution edge, actually read, write, refuse and close, and qualify its own provider. Ordinary tests and mocks do not prove the absence of all finite caps, allocator abort recovery or independently bounded callback internals (`impl:execution:account-entry-batteries`), (`dec:testing:design-text-provider`), (`dec:transport:foundation-readiness-notices`).

**Decision (Separate conversion of shared legacy routes)** · `dec:execution:allowance-guide-legacy-routes` The existing `Value::from_transport_bytes`, `Value::from_canonical_bytes`, `Value::from_canonical_prefix` and `Value::validate_canonical_bytes` keep their present signatures and account. Their callers in the codec, `pn-envelope`, `pn-document` and `pn-interchange` stay on that route; none is silently charged through the new account. The selected-lane entries are `from_transport_bytes_accounted`, `from_canonical_bytes_accounted`, `from_canonical_prefix_accounted` and `validate_canonical_bytes_accounted` in (`listing:execution:allowance-guide-retained-returns`). The existing `Bytes::take_reserved`, `Text::take_reserved`, `Array::take_reserved` and `Map::take_empty_reserved` likewise keep their signatures as the caller-owned ownership moves of (`cav:execution:allowance-guide-source-traces`); the accounted transfers are `take_reserved_bytes`, `take_reserved_text`, `take_reserved_array` and `take_empty_reserved_map`. Where (`sig:execution:account-retained-return-interface`) and (`verif:execution:account-retained-binding`) name the converted owned-data reader and reserved-transfer routes, and where the `decode.rs` rows of (`tab:execution:account-conversion-inventory`) require replacement, this guide renders them by those accounted entries and the walk behind them; the existing entries are not converted routes and claim no common account. The Accounting design owner and `pn-cbor-serde` package owner own the separate common-account bridge/encoding conversion of the slice bridge (`de.rs`), Serde encoder (`ser.rs`), stream encoder (`stream.rs`), canonical key comparison (`key.rs`) and length plan (`count.rs` `LengthPlan`). Each retains its documented limits, work counts and `frame.rs::Account` until that conversion supplies its own operation traces. The bridge completion example is only a future trace illustration, not a converted route or readiness claim; arbitrary Serde callbacks and source/sink adapters need their own admissions. New `Count` functionality may coexist in `count.rs` without converting `LengthPlan`. Those routes remain outside the cap-free facility until their separate conversion (`impl:execution:account-conversion-order`), (`dec:transport:foundation-readiness-notices`), (`dec:transport:stable-identities`).

## Files and integration requests · `sec:execution:allowance-guide-integration`

**Decision (Source ownership)** · `dec:execution:allowance-guide-files` `pn-cbor-serde` owns implementation in `packages/cbor-serde/src/count.rs`, new `src/account.rs` and `src/extents.rs`, the accounted entries in `src/decode.rs` and `src/value/budget.rs`; the shared `frame.rs` users retain their separate conversion boundary (`dec:execution:allowance-guide-legacy-routes`), and its package-local `src/test_support.rs` recorder and focused tests. This guide alone changes `docs/guides/allowance-extents.md`. Cross-package adapters, operation-context wiring and higher-package traversal conversions remain with their owning packages and require the account contract accepted here before they import it (`dec:execution:accounting-package-ownership`), (`impl:execution:account-conversion-order`).

**Decision (Package integration)** · `dec:execution:allowance-guide-package-integration` In `packages/cbor-serde/src/lib.rs`, export `account` under `any(feature = "serde", feature = "value")`, re-export `Count` through it, and export public `extents` under `value`, as fixed by the concrete design. Change the private `count` module gate to `any(feature = "serde", feature = "value")` while preserving `LengthPlan` under `serde`; keep `count` private and re-export `Count` through `account`. Preserve the existing Serde-only old routes until their separate conversion. The existing `test-support` feature and `src/test_support.rs` gate host the package-local recorder; no shared-support dependency or new feature is implied, and no `packages/cbor-serde/Cargo.toml` edit is requested (`dec:execution:account-concrete-interface`), (`dec:execution:allowance-guide-legacy-routes`), (`dec:testing:design-files`).

**Decision (Repository integration)** · `dec:execution:allowance-guide-repository-integration` Repository integration records the accepted guide revision by its commit id in `docs/design/transport-design-status.md` under (`rule:practice:completion-record`), appends (`guide:execution:allowance-extents`) to the design-material cell of (`tab:transport:implementation-gaps`) for (`rule:execution:caller-allowance-and-fallback`), (`rule:execution:counted-library-work`), (`rule:execution:no-calls-after-exhaustion`) and (`rule:execution:distinct-exhaustion-error`), appends `docs/guides/allowance-extents.md` to the fixed roster of the `step markdown` formatter command in `ci/check.sh`, and adds `step test-cbor-account cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --offline --locked --profile gate` after the existing codec profile test in `ci/check.sh`. Implementation and readiness evidence is recorded by its actual commit id; the guide asserts neither passing code nor a root manifest or lock edit for this facility (`dec:testing:design-files`), (`rule:practice:completion-record`).

**Argument (Compatibility and joins)** · `arg:execution:allowance-guide-compatibility` The common account gives converted routes their own root selection, typed failure categories and edition-0 schedule. `TransportLimit` and overflow-as-limit behavior do not alias typed exhaustion, malformed or host failures. The edition-0 schedule can change at any pre-stable revision without a new edition, and from stable a changed schedule takes a new edition (`def:execution:account-schedule-identity`), (`dec:transport:stable-identities`). The v0 default ceilings may change at any revision, before or after stable, without changing `defaults_v0`, `DefaultsV0` or any edition; a caller that needs fixed ceilings supplies them with `Some(Bounded(c))` (`dec:execution:account-default-selection`). Map acceptance and sorted transport construction follow (`dec:cbor:account-transport-map-transition`). CDDL, SDL, document and execution adapters consume the account contract with their own grammar and policy; the codec does not import their test support. The existing `test_support` functions `clear`, `fail_next`, `calls` and `accounted`, and the crate-private `requested` called from `src/encode.rs`, remain on the old route until their users migrate to the scoped plan, because `pn-document`'s row tests in `packages/document/src/rows.rs` and the codec's encoding budget tests call them; each user's package owner removes its use in its own change (`impl:execution:account-conversion-order`). Readiness evidence identifies supported routes, features and allocation-return behavior (`dec:transport:foundation-readiness-notices`).

## Open conditions and evidence · `sec:execution:allowance-guide-open`

**Open Question (Remaining account guide bindings)** · `open:execution:allowance-guide-api` The common count, context, permit, closing lease, report, failure and recorder surface is frozen by (`sec:execution:account-concrete-interface`), (`sig:execution:account-error-interface`), (`sig:execution:account-recorder-interface`) and (`dec:testing:design-recorder-storage`). The public extent seam and grammar ownership are frozen by (`sig:cbor:account-extent-interface`) and (`dec:cbor:account-extent-seam`). The listings transcribe those contracts; (`sig:execution:allowance-guide-external-allocation`) freezes the callable binding for (`dec:execution:account-external-sites`). Fork, join and owned-promotion sequences are fixed in (`dec:execution:account-lane-sequences`) and (`dec:execution:account-owned-closing`); the borrowed retained result binding is fixed in (`dec:execution:account-retained-binding`) and rendered here. Unresolved: A sendable account owner and capabilities are specified and qualified. Settles with (`open:execution:account-sendable-capability`). Unresolved: Lane-aware action-local diagnostics and account-only completion declarations are supplied. Settles with (`open:execution:account-speculative-capability`). Unresolved: The selected fallible local shared-owner provider for `OwnedAccount` has toolchain admission and qualification evidence. Settles with (`open:execution:account-owned-promotion`). Unresolved: Actual borrowed retained result implementations have compile, runtime and applicable Miri evidence through their closing checkpoints. Settles with (`open:execution:account-retained-owner-lifetime`).

**Decision (Fixed codec sequences)** · `dec:execution:allowance-guide-fixed-sequences` The accounted value-reader, extent, transfer and counter operations have fixed traces and vectors. Public full backing, incremental decoder backing, separate temporary backing storage, indefinite children and the existing transport insertion search are specified; the existing reader, validation and transfer entries and the shared `frame.rs` users explicitly retain their old account until their owning conversion. The owned-data reader and reserved-transfer traces use the borrowed retained owner of (`sig:execution:allowance-guide-retained-returns`), so their implementation does not wait for shared-owner promotion. Three parts of those routes are not rendered here: the logical slot size, admission point and growth of the holder that keeps a retained result's child reservations, the admission of the disposal traversal that closes a nested retained result, and an accessor and close for the `ReservedBuffer` that a refused transfer returns; until they are, a reader returning an owned string, container or tag, the close of a transferred array and every transfer's refusal path are not buildable from this guide (`dec:execution:allowance-guide-retained-access`), (`def:execution:allowance-guide-trace-state`). Typed prices are portable logical constants, not compiler layout (`dec:cbor:account-full-backing`), (`dec:execution:account-logical-layout`), (`rule:cbor:allowance-guide-backing-reuse`), (`alg:cbor:allowance-guide-backing-buffer`), (`alg:cbor:allowance-guide-indefinite-backing`), (`dec:execution:allowance-guide-legacy-routes`), (`tab:execution:allowance-guide-sequence-vectors`). Actual implementation evidence remains separate under (`open:execution:account-guide-evidence`), and the owned provider has its separate toolchain qualification under (`open:execution:account-owned-promotion`); other adapters retain their owners under (`open:execution:account-adapter-evidence`).

**Open Question (Readiness evidence)** · `open:execution:allowance-guide-readiness` Carriage of the distinct exhaustion carrier in a higher response follows (`dec:evidence:records-exhaustion-carrier`); the codec's standalone carrier and backed extents do not depend on combined-report encoding. Unresolved: Actual account implementation and focused results establish the 516 W and widening vectors, prepaid cleanup, host failure, iterative owned and borrowed paths, failure formatting, disposal and exact supported routes. Settles with (`open:execution:account-guide-evidence`). Unresolved: Source, observation and grammar adapters have qualified incremental or justified atomic costs. Settles with (`open:execution:account-adapter-evidence`). These evidence conditions prevent a code-readiness claim; the guide states its contract independently (`dec:transport:foundation-readiness-notices`).

**Caveat (Further tests)** · `cav:execution:allowance-guide-backlog` Extended random grammar combinations, sustained reservation churn and broad concurrent interleavings can be proposed in the existing testing backlog after the focused paths run: they could expose an unexamined traversal, retention or permit-order failure, while current selected vectors cover only named paths. Their trigger is a new affected route or a failure pattern in focused evidence, and their owner is the affected package owner. They cannot replace required exact vectors, host-failure controls or the static cap audit (`def:testing:deferred-test`), (`verif:execution:account-focused-controls`).

**Verification (Separate evidence)** · `verif:execution:allowance-guide-record` This interface is compared with Accounting, Foundation and its immediate testing consumers, and the repository completion record identifies the accepted guide revision. Code inspection compares implemented declarations, charge paths, ownership and gates with that revision. A clean label check or an accepted guide does not establish passing code; the status entry records each result by its own commit id and label (`rule:practice:commit-writer`), (`gate:practice:commit-publication`), (`prin:practice:review-confidence`).
