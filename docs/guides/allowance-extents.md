# Cumulative allowance and backed extents · `guide:execution:allowance-extents`

## Interface contract · `sec:execution:allowance-guide-interface`

**Decision (Contract status)** · `dec:execution:allowance-guide-contract-status` This guide specifies the account and extent change in `pn-cbor-serde`; it does not report that its code exists. The declarations expressly called design-fixed below transcribe (`sig:execution:account-selection-interface`) and (`sig:execution:account-error-interface`). Every declaration called proposed is a recommended Rust shape awaiting confirmation by the Accounting design's acceptance roles. A builder must not treat a proposed spelling as an accepted interface; where the Accounting design's concrete surface (`sec:execution:account-concrete-interface`) differs from a proposal here, the design governs. The package's existing `src/lib.rs` must export the accepted public modules and preserve the feature selection recorded below before callers compile (`def:practice:document-stages`), (`rule:practice:development-order`).

**Signature (Design-fixed selection)** · `sig:execution:allowance-guide-selection` In `pn_cbor_serde::account`, the design fixes the following public declarations; `Count`, `Context` and `Usage` are opaque here because their concrete shape is proposed separately. Gating this account on either existing `serde` or `value` feature is proposed, awaiting Accounting confirmation, because the conversions below reach both the `serde`-gated slice bridge in `src/frame.rs` and the `value`-gated decoder in `src/decode.rs`, and the repository entry builds each feature alone. `begin` creates one root account and performs no parser, adapter, resolver or allocator request. Absence selects the versioned finite defaults, explicit bounded values include zero, and unbounded retains counting and semantic checks (`sig:execution:account-selection-interface`), (`def:execution:account-selection-meaning`).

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

**Signature (Proposed natural and snapshot shapes)** · `sig:execution:allowance-guide-count-proposal` The following complete public surface is proposed, awaiting confirmation by the Accounting design's acceptance roles. The private representation uses two inline `u32` limbs followed by a fallibly grown little-endian `Vec<u32>` when needed; no public machine-sized maximum or sentinel represents infinity. `try_add`, `try_mul` and `try_sub_known` preserve exact arithmetic, with host backing failure distinct from allowance exhaustion. `try_sub_known` is private to known held-credit settlement. `Usage` stores admitted counters and observations, not a second balance. The five default values are 67,108,864 W, 256 calls, 33,554,432 allocation-request bytes, 268,435,456 storage-reservation bytes and depth 4,096 (`dec:execution:account-widening-naturals`), (`def:execution:account-observations`), (`tab:execution:account-default-magnitudes`).

**Listing (Proposed count and usage declarations)** · `listing:execution:allowance-guide-count-proposal`

```rust
// pn_cbor_serde::count; proposed, awaiting Accounting confirmation
pub struct Count { repr: CountRepr }
enum CountRepr { Inline { lo: u32, hi: u32 }, Limbs(Vec<u32>) }
impl Count {
    pub const fn zero() -> Self;
    pub const fn from_u64(value: u64) -> Self;
    pub fn from_be_bytes(bytes: &[u8]) -> Result<Self, CountInputFailure>;
    pub fn cmp_exact(&self, other: &Self) -> std::cmp::Ordering;
    pub fn try_add(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub fn try_mul(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub(crate) fn try_sub_known(&self, other: &Self) -> Result<Self, HostResourceFailure>;
    pub fn write_minimal_be(&self, out: &mut Vec<u8>, permit: &mut ReportPermit<'_, '_>) -> Result<(), OperationFailure>;
}
pub enum CountInputFailure { Empty, Nonminimal }

// pn_cbor_serde::account; proposed, awaiting Accounting confirmation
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
pub enum Selection { DefaultsV1, ExplicitBounded, ExplicitUnbounded }
pub fn defaults_v1() -> Ceilings;
```

**Argument (Proposed count boundary)** · `arg:execution:allowance-guide-count-boundary` The count constructor can be infallible for at most two limbs, while widening arithmetic must use the host failure route. Minimal big-endian bytes are the exhaustion carrier's representation, so parsing rejects empty or leading-zero encodings instead of normalizing a malformed carrier. Reporting bytes require a prepaid reporting permit. Private normalization is essential because logical limb width determines administrative charge; a representation-dependent width would make identical mathematical states charge differently (`alg:execution:account-administrative-charge`), (`def:execution:account-exhaustion-consistency`).

**Signature (Proposed account capabilities)** · `sig:execution:allowance-guide-capability-proposal` The following is proposed, awaiting confirmation by the Accounting design's acceptance roles. `Context` uses inline interior state with checked, non-reentrant access, allowing retained leases to borrow the account while later primitives use that same account. A permit is tied to one account and one declared phase; it is neither a copied allowance nor a reset. A closing lease owns only prepaid authority for its resource, and a report reservation owns only prepaid encoding authority. Dropping an unstarted permit releases its hold; dropping a resource's closing lease is not a successful close. Ordinary resource drop uses the lease's prepaid close path, recording any failure without claiming successful settlement. `Context::finish` is available only after retained resources close or transfer their lease and returns the final usage and latched cause (`def:execution:account-permit-state`), (`dec:execution:account-concurrent-permits`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-report-permit`).

**Listing (Proposed account capability declarations)** · `listing:execution:allowance-guide-capability-proposal`

```rust
// pn_cbor_serde::account; proposed, awaiting Accounting confirmation
pub struct Context { state: std::cell::RefCell<AccountState> }
pub struct PrimitiveCost { pub work: Count, pub resolver_calls: Count,
    pub allocation_request_bytes: Count, pub storage_reservation_bytes: Count,
    pub proposed_depth: Count }
pub struct Permit<'a> { account: &'a Context, id: Count, cost: PrimitiveCost }
pub struct ClosingLease<'a> { account: &'a Context, id: Count, remaining: Counters }
pub struct ReportReservation<'a> { account: &'a Context, id: Count, remaining: Counters }
pub struct ReportPermit<'r, 'a> { reservation: &'r mut ReportReservation<'a> }
pub struct AccountReport { pub usage: Usage, pub failure: Option<OperationFailure> }
impl Context {
    pub fn selection(&self) -> Selection;
    pub fn snapshot(&self) -> Result<Usage, HostResourceFailure>;
    pub fn failure(&self) -> Result<Option<OperationFailure>, HostResourceFailure>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'_>, OperationFailure>;
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'_>, OperationFailure>;
    pub fn hold_report(&self, phase: &'static str, cost: Counters) -> Result<ReportReservation<'_>, OperationFailure>;
    pub fn finish(self) -> AccountReport;
}
impl Permit<'_> {
    pub fn start(self) -> Result<(), OperationFailure>;
}
impl ClosingLease<'_> {
    pub fn enlarge(&mut self, cost: Counters) -> Result<(), OperationFailure>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), OperationFailure>;
    pub fn close(self) -> Result<(), OperationFailure>;
}
impl<'a> ReportReservation<'a> {
    pub fn permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReportPermit<'r, 'a>, OperationFailure>;
    pub fn release(self);
}
```

**Argument (Capability transitions)** · `arg:execution:allowance-guide-capability-transitions` `admit` computes the proposed primitive and meter growth before any productive action; `start` commits its charge once. A failed admission latches its cause and starts nothing, including on a later zero-delta request. `hold_close` must precede resource acquisition, and `enlarge` must precede growth; a failed enlargement leaves the old resource and close hold intact. Closing after a latch can settle only existing close authority and cannot call a resolver, continue checking or publish. `hold_report` is optional and grows from checked counter and phase widths before productive widening. `ReportReservation::release` frees unused hold without clearing the latch. A finished operation can retain a value only with a lease whose account outlives that value. The proposed `RefCell` access must end before host callbacks to avoid reentrant borrows; an admitted parallel implementation would require a separately reviewed state owner while preserving the same permit semantics (`alg:execution:account-before-action`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-report-permit`).

**Signature (Design-fixed failure classes)** · `sig:execution:allowance-guide-failure-fixed` The Accounting design fixes these failure classes and their separation but leaves the payload shapes and some existing source, storage and cancellation variants open. The next listing is therefore the recommended complete Rust enum, proposed and awaiting Accounting confirmation for its payload declarations and the three explicit retained variants. The seven named class spellings transcribe (`sig:execution:account-error-interface`); no domain failure or completed reference outcome stands in for exhaustion (`rule:execution:distinct-exhaustion-error`).

**Listing (Proposed complete failure declarations)** · `listing:execution:allowance-guide-failure-proposal`

```rust
// pn_cbor_serde::account; proposed payloads and retained variants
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
}
pub struct Exhaustion { pub schedule_edition: u32, pub origin: BoundedOrigin,
    pub dimension: Dimension, pub limit: Count, pub at_refusal: Usage,
    pub held_in_dimension: Count, pub attempted: Count, pub phase: &'static str,
    pub location: Option<Location> }
pub enum BoundedOrigin { DefaultsV1, Explicit }
pub enum Dimension { Work, ResolverCalls, AllocationRequestBytes, StorageReservationBytes, Depth }
pub struct Location { pub offset: Count }
pub struct ConstraintFailure { pub location: Location, pub contract: &'static str }
pub struct UnsupportedContract { pub identifier: &'static str }
pub struct EvidenceNeed { pub identifier: &'static str }
pub struct AdapterFailure { pub adapter: &'static str, pub phase: &'static str }
pub struct HostResourceFailure { pub phase: &'static str, pub requested: Option<Count> }
pub struct SourceFailure { pub phase: &'static str }
pub struct StorageFailure { pub phase: &'static str }
pub struct Cancellation { pub phase: &'static str }
```

**Argument (Failure ownership and carrier)** · `arg:execution:allowance-guide-failure-ownership` A refusal captures the first failed dimension in the design's ID order, its original limit, spent or peak snapshot, held credit, full attempted delta or absolute depth, a prepared phase identifier and any already available location. It is fixed control state and allocates no diagnostic text; whether copying counters wider than the inline limbs into it needs backing acquired with the refused admission remains open below. Returned source or storage ownership remains with the operation or its retained close lease until explicit settlement; an attempted reservation that fails leaves its input with the caller. A started resolver or atomic adapter retains its committed charge on failure. Encoding the distinct edition-one exhaustion carrier is a separate admitted action and uses the minimal unsigned big-endian counters; no report is automatically allocated after a latch (`def:execution:account-exhaustion-form`), (`def:execution:account-exhaustion-consistency`), (`dec:execution:account-partial-findings`).

**Signature (Proposed checked extents and account hooks)** · `sig:cbor:allowance-guide-extent-proposal` The design fixes the order and meaning of backing checks but does not fix a Rust spelling. The following internal seam is proposed, awaiting Accounting and Foundation acceptance. `ExtentCursor` carries a validated immutable position, not a reusable verdict after mutation. `check_resident`, `check_container` and `check_prefix` return an extent only after the relevant backing or grammar check finishes. `check_stream` returns incomplete until end-of-input. The account hooks reside in `pn_cbor_serde`, with no dependency on shared test-support crates (`alg:cbor:extent-resident-backing`), (`alg:cbor:extent-container-backing`), (`alg:cbor:extent-stream-backing`), (`alg:cbor:extent-prefix-backing`).

**Listing (Proposed extent and hook declarations)** · `listing:cbor:allowance-guide-extent-proposal`

```rust
// pn_cbor_serde::extents; proposed, awaiting Accounting and Foundation confirmation
pub(crate) struct CheckedExtent { pub magnitude: crate::count::Count, pub end: crate::count::Count }
pub(crate) struct ExtentCursor<'a> { pub input: &'a [u8], pub offset: usize }
pub(crate) enum StreamExtent { Incomplete, Backed(CheckedExtent) }
pub(crate) fn check_resident(input: &[u8], start: usize, declared: &crate::count::Count,
    account: &crate::account::Context) -> Result<CheckedExtent, crate::account::OperationFailure>;
pub(crate) fn check_container(input: &[u8], start: usize, declared: &crate::count::Count,
    account: &crate::account::Context) -> Result<CheckedExtent, crate::account::OperationFailure>;
pub(crate) fn check_prefix(input: &[u8], start: usize, grammar: &str,
    account: &crate::account::Context) -> Result<CheckedExtent, crate::account::OperationFailure>;
pub(crate) fn check_stream(received: &[u8], end_of_input: bool, declared: &crate::count::Count,
    account: &crate::account::Context) -> Result<StreamExtent, crate::account::OperationFailure>;

// pn_cbor_serde::account; proposed hook names, awaiting Accounting confirmation
pub fn admit_resolver_call(account: &Context, phase: &'static str) -> Result<Permit<'_>, OperationFailure>;
pub fn admit_allocation(account: &Context, phase: &'static str, requested: Count) -> Result<Permit<'_>, OperationFailure>;
pub fn admit_storage_reservation(account: &Context, phase: &'static str, requested: Count) -> Result<Permit<'_>, OperationFailure>;
```

**Argument (Extent refusal precedence)** · `arg:cbor:allowance-guide-extent-precedence` A completed resident comparison uses the actual remaining slice length, without `start + declared` overflow. A container walk uses an explicit stack and charges encountered children rather than allocating from the claimed count. A stream admits each receive and transfer buffer request, then compares at end-of-input. A prefix parser retains its original bytes, exact magnitude and consumed length; unsupported grammar and nonminimal spelling retain distinct refusals. Completed missing backing is malformed before an extent-sized allocation, even under unbounded allowance. If admission fails before the check completes, the result is exhaustion; a backed but host-unrepresentable single allocation is a host capacity failure. The checked extent does not itself reserve storage (`def:cbor:extent-refusal-precedence`), (`dec:execution:account-host-allocation`).

**Signature (Account recorder proposal)** · `sig:execution:allowance-guide-recorder-proposal` The test seam extends the existing `pn_cbor_serde::test_support` hook under its existing support feature. The design for testing fixes `AccountProbe::attach(context: &mut Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>`, `snapshot(&self) -> Result<Snapshot, SetupFailure>` and `events(&self) -> Result<Vec<Event>, SetupFailure>`, the `AllocationPlan` methods including `install(&self, probe: &mut AccountProbe) -> Result<AllocationScope<'_>, SetupFailure>`, whose elided lifetime borrows the plan rather than the probe, the `Site`, `Event`, `EventKind` and `Trace::events` vocabulary, and the five `SetupFailure` cases; the next listing transcribes those spellings. The `Snapshot` fields, the `SetupFailure` payload and the probe's recording storage are proposed, awaiting Accounting and Testing acceptance, and the storage behind `events` is the safe shared store of (`dec:testing:design-recorder-storage`). The probe retains storage rather than an exclusive borrow of `Context`, and a closed snapshot remains available. The proposed allocation sites of this package have owner `pn-cbor-serde` and points `counter-growth`, `value-reserve`, `extent-stack` and `transfer-buffer` (`sig:testing:design-account`), (`def:testing:design-allocation-plan`), (`def:testing:design-events`), (`def:testing:design-setup`).

**Listing (Proposed recorder declarations)** · `listing:execution:allowance-guide-recorder-proposal`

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

// Proposed payloads, awaiting Accounting and Testing confirmation.
pub struct Snapshot { pub usage: crate::account::Usage,
    pub allowance: Option<crate::account::Allowance>,
    pub failure: Option<crate::account::OperationFailure>, pub closed: bool }
pub struct SetupFailure { pub kind: SetupFailureKind, pub site: Site, pub reason: &'static str }
pub enum SetupFailureKind { InvalidPlan, HookBusy, TraceUnavailable, HostResourceFailure, UnsupportedState }
```

**Argument (Recorder boundary)** · `arg:execution:allowance-guide-recorder-boundary` The recorder observes real account state and host request sites; it does not compute a second schedule or acquire productive authority. Trace capacity and fault configuration are prepared before the measured call, and trace overflow fails evidence rather than becoming an empty successful trace. The allocation fault fires after actual account admission and preserves the request charge, input owner and prepaid close hold. The scope restores the prior hook on drop, including unwinding. A standalone syntax provider must be qualified independently; this local recorder cannot certify that provider (`verif:execution:account-focused-controls`), (`cav:testing:design-observation`), (`dec:testing:design-text-provider`).

## Identity and finished boundary · `sec:execution:allowance-guide-identity`

**Decision (Facility and input)** · `dec:execution:allowance-guide-identity` This guide applies to the `pn-transport` tree at `c95f7dd` and specifies the first common account and content-backed extent conversion for `pn-cbor-serde`. Accounting (`spec:execution:allowance-accounting-design`) owns its units, schedule and refusal meanings; Foundation (`spec:transport:foundation-facility-design`) owns the ordering and readiness boundary. The adopted rules are located at `110babf51645ad03ab200ffdb35acf4560b4ebb1`. The change keeps Foundation's internal order: selection, widening counters, permits, latch, closing holds and the carrier come first, and the content-backed extent conversion follows because its checks charge through that account (`tab:transport:foundation-production-dependencies`), (`tab:execution:account-focused-controls`). This text is a build requirement, not evidence that the implementation, tests or a readiness notice have landed (`dec:execution:accounting-design-contract`), (`dec:transport:foundation-readiness-notices`).

**Argument (Scope of one account)** · `arg:execution:allowance-guide-one-account` One root selects one allowance; codec preparation, parsing, allocation, checks, resolver dispatch and closing use that account. The same primitive sequence charges under bounded and unbounded selection. Bounded limits change whether admission refuses, not the grammar or the count formula. A nested call borrows the account instead of creating a fresh default. This is the lower accounting boundary that later syntax, document and execution facilities must compose with their own admitted adapters (`dec:execution:accounting-package-ownership`), (`def:execution:account-composition-schedule`).

## Implementation recipe · `sec:execution:allowance-guide-recipe`

**Implementation remark (Count and admission)** · `impl:execution:allowance-guide-count` In `packages/cbor-serde/src/count.rs`, replace machine-width total accounting with normalized base-2^32 naturals; cache logical width and use fallible limb growth. `packages/cbor-serde/src/account.rs` must own one state with five spent/peak counters, held counters, current depth, observed capacities and the latched failure. For each primitive compute `L = 1 +` the logical widths of five spent/peak slots, five held slots and five proposed-delta slots before meter charge; zero occupies one limb and depth hold is zero. Add `32 * L` W, then the fixed growth charge of 32 W and `4 * w` allocation-request bytes per newly greatest width above two limbs. Compute all deltas once, compare dimensions in work/calls/allocation/storage/depth order, acquire meter backing, record the permit, then start the productive action. The no-cost failed gate only returns fixed refusal control state. Do not recursively meter meter arithmetic (`alg:execution:account-administrative-charge`), (`alg:execution:account-growth-admission`), (`alg:execution:account-before-action`).

**Implementation remark (Primitive sequence)** · `impl:execution:allowance-guide-primitives` `account.rs` must implement the edition-one schedule identity `io.github.siedelweber.pntransport.accounting`. Inspecting and writing octets costs 1 W each; a fixed scalar costs 1 W per logical 32-bit word; natural addition, subtraction and comparison cost `1 + max(a,b)` W; natural multiplication costs `1 + 2*a*b + a + b` W. A structural entry costs 4 W and exit 1 W; an indexed access 1 W; allocation or release and storage/source dispatch cost 32 W; resolver invocation costs 64 W plus one call; observation or cancellation costs 4 W. Each contiguous octet run has 1,024-octet blocks admitted in full before the first octet. The same state machine must record started failed requests and never refund cumulative spend. A later algorithm may have a different sequence only with a new schedule edition and consumer notice (`tab:execution:account-primitive-charges`), (`def:execution:account-primitive-blocks`), (`dec:execution:account-default-scope`).

**Implementation remark (Lease and report)** · `impl:execution:allowance-guide-leases` Before creating a resource, quote its abort and close work, scratch and meter growth from its actual extent; admit and hold that credit. Enlarge the hold before extending the resource, leaving the old resource closeable when enlargement fails. A close consumes only its existing lease after a latch; unused held credit releases but spent work does not. A requested guaranteed exhaustion carrier has a separate report hold sized from checked counter and phase widths and enlarged before productive widening. Encoding follows the exact edition-one CDDL map, including selection origin, first failed dimension, refusal snapshot and `false` completion; without a reporting permit only the in-process failure remains. `packages/cbor-serde/src/value/budget.rs` must carry the lease through transferred bytes, text, arrays and maps, and preserve the caller's buffer on failed transfer (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-report-permit`), (`def:execution:account-exhaustion-form`).

**Implementation remark (Backed extents)** · `impl:cbor:allowance-guide-extents` `packages/cbor-serde/src/extents.rs` must check resident strings, containers, streams and exact external prefixes before any extent-sized request. `packages/cbor-serde/src/decode.rs` must call those checks before growing item or payload vectors and retain validated cursor identity if it reuses a preflight result. Resident strings compare exact declared magnitude to `input.len() - start`; maps multiply child obligations exactly; containers walk iteratively with stack proportional to encountered structure; streams grow a reusable transfer buffer only from received bytes. Prefix parsing preserves original bytes and consumed length and does not cast a wide claim into `usize` for its verdict. Allocation/layout failure after a backed check maps to host resource failure. Old `TransportLimit` and saturated early count refusals are not translated into malformed claims (`alg:cbor:extent-resident-backing`), (`alg:cbor:extent-container-backing`), (`alg:cbor:extent-stream-backing`), (`alg:cbor:extent-prefix-backing`).

**Implementation remark (Existing owners)** · `impl:execution:allowance-guide-existing-owners` `packages/cbor-serde/src/frame.rs` supplies the existing latch/admission boundary; `src/decode.rs` supplies an iterative stack; `src/count.rs` retains counting and completion concepts; `src/value/budget.rs` retains transfer and explicit disposal. Convert these paths to the common account before claiming this facility. A new cap-free notice also requires audit of ordinary drop, owned and borrowed paths, diagnostics and feature selections; a remaining higher-package parser depth guard does not become a codec extent limit. The CBOR extent primitive precedes descriptor grammar use, which belongs to the later constraint facility (`tab:execution:account-conversion-inventory`), (`impl:cbor:extent-conversion-order`), (`tab:transport:foundation-production-dependencies`).

## Proof obligations and controls · `sec:execution:allowance-guide-proof`

**Argument (Ownership and failure precedence)** · `arg:execution:allowance-guide-proof` The admission linearization point is before the primitive; the lease transfer point is before taking responsibility for a resource; the extent verdict point is after its metered backing check. These three points establish that a failed next action neither uses unpaid work nor loses the prior owner's resource, and that completed missing backing is not masked by a speculative reservation. A started host request or resolver call retains its charge and can fail with its own cause. A cancelled or exhausted operation reports incompletion and retains only already completed findings; it cannot publish a partially sealed subject (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`def:cbor:extent-refusal-precedence`).

**Argument (Assertions and controls)** · `arg:execution:allowance-guide-assertion-intro` Implementation assertions apply only to adopted invariant routes; each requires an adjacent valid case and a deliberately broken case that reaches that exact predicate. The following table assigns their intended code boundary and evidence (`rule:practice:assertion-labels`), (`rule:practice:invariant-adoption`).

**Table (Assertion routes)** · `tab:execution:allowance-guide-assertions`

|Region|Invariant and predicate|Valid neighbour|Broken control|
|------|-----------------------|---------------|--------------|
|`account.rs` admission|(`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`): admitted spent plus held plus next cost stays within each bounded ceiling|exact-ceiling primitive|inject one-short ceiling before action; assertion test reaches the checked sum|
|`account.rs` latch|(`inv:execution:exhaustion-cannot-masquerade-as-completion`): no productive permit after failure|prepaid close after refusal|attempt a zero-delta productive permit after latch|
|`extents.rs` result|(`inv:composition:availability-and-completeness-claims-remain-honest`): checked extent has completed backing proof|backed small string|truncate the payload after the head and attempt checked construction|

**Argument (Selected paths)** · `arg:execution:allowance-guide-case-intro` The cases below choose independent literal inputs and expected observations, not a recomputation of the implementation's own arithmetic. The existing codec test battery and the package-local recorder this change adds own these cases (`verif:execution:account-focused-controls`), (`prin:practice:review-confidence`).

**Table (Focused path to case)** · `tab:execution:allowance-guide-cases`

|Case and input|Path and expected observation|Support and limit|
|--------------|-----------------------------|-----------------|
|`selection-516`: zero state, structural event|absent selects defaults; bounded 516 succeeds, 515 exhausts before action, zero refuses, unbounded and sufficient bounded produce 516 W|`AccountProbe` primitive trace; real account, no CPU-time claim|
|`widen-held`: injected small limb capacity and independently calculated arithmetic|exact sum, multiplication, hold settlement and width charge; growth allocation failure is host failure|scoped `AllocationPlan` at count growth; real fallible allocation|
|`one-latch`: two phases individually affordable but jointly one short|one cumulative refusal, zero-delta next admission refused, resolver recorder observes no new call|`AccountProbe` and resolver-call hook; excludes resolver-internal work|
|`close-after-stop`: resource acquired with quoted abort|productive exhaustion, then only prepaid close; spent and held differ in snapshot|account lease and package-local close event; no delivery guarantee|
|`carrier-wide`: counters above 64 bits and literal edition-one bytes|exact minimal big-endian round trip; leading zero, inconsistent dimension and unbounded origin refused|report reservation and literal expected bytes; encoding attempt may fail separately|
|`resident-truncation`: `5a ff ff ff ff`|enough work yields malformed before payload allocation; insufficient head work yields exhaustion|actual decoder and allocation recorder|
|`container-prefix-stream`: short nested container, truncated prefix, streamed short payload|completed missing backing is malformed; early exhaustion remains exhaustion; stage only received bytes|actual iterative walk and transfer buffer; remote I/O time excluded|
|`backed-host-failure`: backed input and failing request|host failure retains account request charge and input owner|scoped allocation fault at actual host request|
|`deep-iterative`: fixture beyond prior 128 and 256 guards|sufficient bounded and unbounded paths complete on a small-stack thread; explicit smaller depth refuses|real traversal plus static path audit; does not prove all adapter paths|

**Verification (Selections)** · `verif:execution:allowance-guide-selections` The implementation change must run the repository's current `ci/check.sh` entry in its qualified environment, including `cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive --offline --locked --profile gate` and its selected `--release` counterpart. The account recorder controls additionally require `cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --offline --locked --profile gate`; this is an integration request until selected by the entry. Document declaration and release declaration selections apply where the converted route reaches them. The package owner puts focused tests in its existing test modules, so no new test target is needed. No guide command here is an executed code result. The detached syntax-provider witness must use its selected manifest without a CBOR or execution edge, actually read, write, refuse and close, and qualify its own provider. Ordinary tests and mocks do not prove the absence of all finite caps, allocator abort recovery or independently bounded callback internals (`impl:execution:account-entry-batteries`), (`dec:testing:design-text-provider`), (`dec:transport:foundation-readiness-notices`).

## Files and integration requests · `sec:execution:allowance-guide-integration`

**Decision (Source ownership)** · `dec:execution:allowance-guide-files` `pn-cbor-serde` owns implementation in `packages/cbor-serde/src/count.rs`, new `src/account.rs` and `src/extents.rs`, conversions in `src/frame.rs`, `src/decode.rs` and `src/value/budget.rs`, and its package-local `src/test_support.rs` recorder and focused tests. This guide alone changes `docs/guides/allowance-extents.md`. Cross-package adapters, operation-context wiring and higher-package traversal conversions remain with their owning packages and require the account contract accepted here before they import it (`dec:execution:accounting-package-ownership`), (`impl:execution:account-conversion-order`).

**Decision (Package integration)** · `dec:execution:allowance-guide-package-integration` The `pn-cbor-serde` package integration writer must add `#[cfg(any(feature = "serde", feature = "value"))] pub mod account;`, `#[cfg(feature = "value")] mod extents;` and a `Count` export through `account` in `packages/cbor-serde/src/lib.rs`, subject to acceptance of the proposed feature and module paths; the account gate matches the existing `grammar` and `scalar` gates so that the converted `serde`-only slice bridge still compiles under the entry's `serde` selections. Change the existing `count` module gate to `#[cfg(any(feature = "serde", feature = "value"))]` while preserving `LengthPlan` under `serde`; make `count` public only if the accepted account export requires it. Retain the existing `test-support` feature and `src/test_support.rs` gate without a shared support dependency. No `packages/cbor-serde/Cargo.toml` edit is requested: its existing `value` and `test-support` features already provide the selected dependency graph (`dec:testing:design-files`), (`dec:execution:accounting-package-ownership`).

**Decision (Repository integration)** · `dec:execution:allowance-guide-repository-integration` The repository integration writer must record this guide's examination by its commit id in `docs/design/transport-design-status.md` under (`rule:practice:completion-record`), append (`guide:execution:allowance-extents`) to the design-material cell of the rows of (`tab:transport:implementation-gaps`) for (`rule:execution:caller-allowance-and-fallback`), (`rule:execution:counted-library-work`), (`rule:execution:no-calls-after-exhaustion`) and (`rule:execution:distinct-exhaustion-error`), append the operand `docs/guides/allowance-extents.md` to the fixed roster of the `step markdown` formatter command in `ci/check.sh`, and add `step test-cbor-account cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --offline --locked --profile gate` after the existing codec profile test in `ci/check.sh`. The documentation writer records the eventual implementation and readiness notice by its actual commit id; the guide itself does not assert that fact. No root manifest or lock edit is requested for this facility (`dec:testing:design-files`), (`rule:practice:completion-record`).

**Argument (Compatibility and joins)** · `arg:execution:allowance-guide-compatibility` The common account changes root selection, error categories and charge edition. Existing `TransportLimit` or overflow-as-limit behavior cannot be preserved as an alias on converted routes; callers compare the new typed exhaustion, malformed and host failures. A default or schedule change needs its own edition and consumer notice. Later CDDL, SDL, document and execution adapters consume the accepted account contract and retain their own grammar and policy; the codec does not import their test support. The existing `test_support` functions `clear`, `fail_next`, `calls` and `accounted`, and the crate-private `requested` called from `src/encode.rs`, remain as a documented old route until their users migrate to the scoped plan, because `pn-document`'s row tests in `packages/document/src/rows.rs` and the codec's encoding budget tests call them; each user's package owner removes its use in its own change (`impl:execution:account-conversion-order`). A public readiness notice must name supported routes, features and allocation-return behavior before a consumer relies on it (`rule:compatibility:pre-stable-coordination`), (`dec:transport:foundation-readiness-notices`).

## Open conditions and examination · `sec:execution:allowance-guide-open`

**Open Question (Concrete account API)** · `open:execution:allowance-guide-api` Accounting's acceptance roles must confirm or revise the proposed `Count`, `Usage`, `Context`, permit, lease, report, failure-payload and recorder declarations before interface acceptance. They must check return ownership, `RefCell` reentrancy, close-on-drop failure reporting, probe attachment without an exclusive borrow, and whether the approved surface can support retained results. They must also settle five further points. First, whether the administrative charge of an admitted permit is spent at admission or released with an unstarted permit, since a refundable admission would let repeated admission probes escape the charge for administrative work. Second, whether copying counters wider than the inline limbs into a refusal or snapshot needs backing acquired before the refusal, since the refusal is fixed control state (`dec:execution:account-zero-allowance-result`). Third, the `Send` and `Sync` status of `Context`, permits and leases: the proposed `RefCell` state makes every borrowing permit and lease thread-local, which later asynchronous consumers must know before they close. Fourth, the derived traits of each public type, at least the `Debug` implementations that the crate's `missing_debug_implementations` lint demands under the entry's warnings-denied lint selections, the equality and copying traits that consumers' assertions need, and the `Default` that a public `AllocationPlan::new` needs under the same lint selections. Fifth, the phase that `Count`'s arithmetic failures report. The Accounting and Testing designs settle these points and the recorder storage in (`sec:execution:account-concrete-interface`) and (`dec:testing:design-recorder-storage`), except per-operation sequences (`open:execution:account-operation-sequences`); where a proposed spelling in this guide differs, the design governs until this guide transcribes it. Foundation's acceptance roles must also confirm the checked-extent seam and cursor identity, including two consumer questions: the proposed seam is crate-private, so `pn-document`'s descriptor prefix checks and checked document paths cannot call it, and its `grammar` parameter would place prefix-grammar interpretation in the codec although that interpretation belongs to the later constraint facility (`impl:cbor:extent-conversion-order`). The design's public seam without a grammar parameter settles both questions (`sig:cbor:account-extent-interface`), (`dec:cbor:account-extent-seam`). Any changed semantic requirement returns to the owning design instead of being silently settled in this guide (`def:practice:acceptance-roles`), (`sig:execution:account-selection-interface`), (`sig:execution:account-error-interface`), (`crit:practice:finished-set`).

**Open Question (Primitive sequences)** · `open:execution:allowance-guide-sequences` The design requires the owning guide to list the primitive sequence of each supported operation, and the element layout and growth policy on which allocation-request bytes depend, as part of the identified schedule edition (`cav:execution:account-algorithm-agreement`). This guide states the primitive charges and the single structural-event vector, but not the sequences for converted head and payload decoding, extent checks, value transfer and counter growth. Until the Accounting owner adds them, two builders can follow this recipe and report different work or allocation-request totals for the same operation, so the charge vectors beyond the structural event cannot serve as fixed expected values (`tab:execution:account-composed-charges`), (`tab:execution:account-primitive-charges`).

**Open Question (Readiness evidence)** · `open:execution:allowance-guide-readiness` The Accounting owner must supply actual implementation and selected focused results, including the 516 W and widening vectors, prepaid cleanup and host failure, before this facility's code can claim readiness. The Foundation owner must examine the iterative owned, borrowed, failure-formatting and disposal paths and the exact supported routes. The report-carriage owner must settle placement of the distinct exhaustion carrier in a higher response, and the adapter owners must qualify their incremental or justified atomic costs. These conditions do not prevent review of this guide's stated boundary but prevent a code-readiness claim (`open:execution:account-guide-evidence`), (`open:execution:exhaustion-report-carriage`), (`open:execution:account-adapter-evidence`).

**Caveat (Further tests)** · `cav:execution:allowance-guide-backlog` Extended random grammar combinations, sustained reservation churn and broad concurrent interleavings can be proposed in the existing testing backlog after the focused paths run: they could expose an unexamined traversal, retention or permit-order failure, while current selected vectors cover only named paths. Their trigger is a new affected route or a failure pattern in focused evidence, and their owner is the affected package owner. They cannot replace required exact vectors, host-failure controls or the static cap audit (`def:testing:deferred-test`), (`verif:execution:account-focused-controls`).

**Verification (Separate evidence)** · `verif:execution:allowance-guide-record` An independent guide examination must compare this interface to Accounting, Foundation and its immediate testing consumers, and the repository completion record must identify the accepted guide revision. Code examination later compares implemented declarations, charge paths, ownership and gates with that revision. A clean label check or an accepted guide does not establish passing code; the status entry records each result by its own commit id and label (`rule:practice:commit-writer`), (`gate:practice:commit-publication`), (`prin:practice:review-confidence`).
