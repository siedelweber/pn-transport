# Allowance accounting · `spec:execution:allowance-accounting-design`

**Abstract (One cumulative account)** · `abst:execution:accounting-design-scope` One requested operation has one cumulative account. Its work, resolver calls, allocation requests and storage reservations accumulate across preparation, checking, construction, retrieval and publication; nesting has a separate peak ceiling. Absence selects bounded defaults. Explicit unbounded operation keeps the same counting and semantic checks but imposes no library ceiling. Admission precedes the action it pays for, and neither an exhausted account nor an incomplete check can produce a completed acceptance claim (`rule:execution:caller-allowance-and-fallback`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

## Grounds and ownership · `sec:execution:accounting-design-grounds`

**Decision (Accounted operation)** · `dec:execution:accounting-design-contract` This design serves the adopted basis at `110babf51645ad03ab200ffdb35acf4560b4ebb1`, especially (`rule:execution:caller-allowance-and-fallback`), (`rule:execution:counted-library-work`), (`rule:execution:no-calls-after-exhaustion`), (`rule:execution:distinct-exhaustion-error`), (`rule:cbor:selected-root-evaluation`) and (`rule:cbor:bound-constraint-extensions`), with (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`) and (`inv:composition:availability-and-completeness-claims-remain-honest`). This design specifies the units, schedule, defaults, unbounded representation and exhaustion encoding that the adopted allowance rules leave to design. Count library work and resolver invocations, not resolver-internal work; a completed unbacked extent is malformed under either allowance. The numerical and interface choices below are this design's specification, not descriptions of the current implementation; no new invariant is proposed.

**Caveat (Inspection evidence)** · `cav:execution:accounting-inspection-evidence` Code and entry locators remain historical inspection evidence at `ba1577d1bcc91f41109a75baf3bfbc4a23a57abd`, not passing results. Rule and wire authority is the labelled repository text at `110babf51645ad03ab200ffdb35acf4560b4ebb1`, with (`dec:transport:basis-precedence`) and (`dec:transport:faithful-view-and-typed-name-amendment`).

**Decision (Account ownership)** · `dec:execution:accounting-package-ownership` The common account belongs beside the codec's existing account in `pn-cbor-serde`; `pn-document` composes it with operation context, adapters and publication. `pn-cddl-serde` and `pn-sdl-serde` define CBOR-independent syntax/resource ports. Composed transport roots use the common account factory and integration adapters; the SDL binding belongs to `pn-graphql-cbor` under (`assum:sdlserde:resource-handoff`). Direct syntax roots may receive admitted caller-owned implementations of their ports, with no CBOR or execution package edge in the selected detached consumer graph. This does not add a production meter to either text package or move the common account. `pn-hash` remains an independent hashing protocol; its adapter costs are admitted by its caller rather than importing an execution account into the hash trait. Higher facilities borrow the account, not its remaining allowance copied into a new account. No new package, observer service or accounting interpreter is needed (`sig:cddl:syntax-account-port`), (`sig:execution:account-selection-interface`), (`inv:architecture:dependencies-preserve-ownership-boundaries`).

## Units · `sec:execution:accounting-units`

**Definition (Five dimensions)** · `def:execution:account-dimensions` Use five named dimensions in one account, with the following fixed order for selection of the first failed dimension. A work unit, W, is a deterministic charge for a specified logical action under the schedule below. It is not a nanosecond, instruction count, price, deadline or proof of host availability. The allocation and storage dimensions count admitted requests, not allocator bookkeeping, resident-set size or a filesystem's physical blocks. The API and reports use those names explicitly (`rule:execution:counted-library-work`), (`rule:execution:caller-allowance-and-fallback`).

**Table (Dimension definitions)** · `tab:execution:account-dimensions` The following display gives the dimension definitions fixed by this design.

|ID|Dimension|Meaning|
|--|---------|-------|
|0|`work`|Cumulative W committed to started actions, including preparation, failed alternatives, repeated scans, comparisons, hash passes, observation construction and adapter work. Work already performed never disappears after refusal.|
|1|`resolver_calls`|Cumulative invocations of consumer resolvers, including by-name acquisition through the resolver boundary. A call that fails or returns missing still counts once. One invocation serving retrieval is not counted twice as a retrieval and a resolver call.|
|2|`allocation_request_bytes`|Cumulative requested capacities in bytes for allocations/reallocations the library or an admitted library adapter initiates. A reallocation charges the full requested new capacity, not only its increase. A started allocator request counts even if the allocator returns failure. Release does not refund this cumulative count.|
|3|`storage_reservation_bytes`|Cumulative newly requested backing capacity outside the resident allocation account, including private publication storage. Repeated reservation after release counts again. A resident memory store charges its buffer to allocation requests, not a second copy to this dimension; its admission states the classification.|
|4|`depth`|Peak semantic traversal depth. A root is one; entering a child value, nested syntax/constraint expression or followed definition adds one to that traversal's depth. The depth of each concurrent traversal is checked, and the account retains the greatest. A sequential second traversal does not reset that peak.|

**Argument (Separate ceilings)** · `arg:execution:account-dimension-separation` Work prevents unbounded repeated effort within bounded operation; calls independently limit externally initiated actions whose internal cost is excluded; cumulative allocation requests prevent repeated allocate/free cycles from evading a space-request ceiling; storage reservations do the same for staging; depth lets a caller set an explicit nesting policy without relying on call-stack capacity. There is no independent hidden input-size, output-size, item-count, regex-operation or traversal-frame ceiling. Their work and allocations are charged to the common dimensions. Borrowing an already supplied byte string need not inspect every opaque payload byte: a bounds check and a borrow are not a copy or a hash, and their charges reflect that distinction (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Definition (Observed capacities)** · `def:execution:account-observations` Usage additionally records operation counts and logical live/peak buffer capacities for diagnosis, using the same widening representation. They are observations, not extra refusal thresholds. Requested capacities can differ from host capacity rounding, so neither the peak nor the allocation-request ceiling claims to bound physical memory exactly. Newly returned excess capacity is not silently used as free backing for another logical reservation. Caller-owned input existing before the operation is not retrospectively charged as a library allocation; inspecting or copying it is charged. Ownership transfer records the retained logical capacity without pretending the library allocated it (`rule:execution:counted-library-work`).

**Caveat (Callback boundary)** · `cav:execution:account-callback-boundary` Storage I/O, predicate calls, hashing calls, cancellation checks and observation sinks are not consumer resolvers merely because they are callbacks. Their library-controlled work must have an admitted schedule. The host allocator's internals and kernel I/O time are not library instructions; their requests, dispatches and library-side handling are counted. A resolver's internal loops, allocations, I/O and domain computation alone are outside this account. No property here bounds a resolver's elapsed time or interrupts one already running (`rule:execution:counted-library-work`).

## Representation and selection · `sec:execution:account-representation`

**Signature (Account interface)** · `sig:execution:account-selection-interface` The following interface defines the public allowance selection and shared account types for composed transport roots. A direct syntax root may instead supply an admitted implementation of its syntax/resource port. That provider selects absent/default, explicit bounded (including zero) or explicit unbounded operation once, under (`def:execution:account-selection-meaning`), and implements the published schedule and widening cumulative counts, primitive admission before action, peak depth, reservations and a latched stop that forbids further productive work even for a zero-delta admission. Nested syntax calls share that provider and never create another balance. Fallible typed storage and output preserve the original exhaustion, cancellation, host-resource or adapter-contract cause. Returned models, source copies and completed text retain prepaid closing authority and the state needed to settle release after the productive call, without fresh admission. Admission examines the provider's cost, storage and closing paths; implementing a trait alone establishes none of them. A detached usability witness must actually read and write, exercise a refusal, and close retained results after the productive call using the admitted provider, with the selected graph excluding CBOR and execution packages. A local `MeterRecorder` is test support, not evidence that a production provider is admitted (`rule:execution:caller-allowance-and-fallback`), (`tab:execution:account-primitive-charges`), (`dec:execution:account-adapter-permits`), (`dec:execution:account-cleanup-reservation`).

**Listing (Selection types)** · `listing:execution:account-selection-types` The following display gives the selection types fixed by this design.

```rust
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

// Count, Context and Usage are defined by the concrete listings below.
pub use crate::count::Count;

pub fn begin(allowance: Option<Allowance>) -> Context;
// Composed operations and nested adapters share Context through a port or scoped permit.
```

**Definition (Explicit selection)** · `def:execution:account-selection-meaning` `None` selects `defaults_v1()` and records that selection in the context. `Some(Bounded(c))` uses every supplied finite ceiling exactly, including zero; a zero value never means unspecified. `Some(Unbounded)` compares against no ceiling in any dimension. There is no sentinel integer or null field meaning unbounded, and no maximum machine integer serving as infinity. A bounded context that has refused an admission remains failed even if its next requested delta is zero. Spending exactly a ceiling is not a failure: an operation that needs no further primitive then completes. Changing the allowance requires a separately requested root operation, not a child operation's fallback or an adapter's private reset. `begin` constructs administrative state; it executes no parser, adapter, resolver or allocator request. Count values and defaults can be constructed before entering the operation (`rule:execution:caller-allowance-and-fallback`).

**Decision (Widening counters)** · `dec:execution:account-widening-naturals` Every counter is a normalized natural number with a small inline representation and a widening base-2^32 limb representation. A limb is a value unit, independent of host pointer width. Addition, multiplication for costs, comparison and subtraction of known reservations are exact. No saturation, wrap, carry loss, decimal conversion or fixed limb maximum is permitted. Large byte prefixes are compared by exact magnitudes or streaming limb/byte comparison; they are not forced into `usize` to obtain a verdict. Counter growth uses the host allocation boundary; it can fail as a host allocation failure under unbounded operation, never as exhaustion or a semantic result. Borrowed input offsets can remain machine-sized within one actual slice, while aggregate offsets, counts and storage extents widen across slices (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Definition (Spent and reserved)** · `def:execution:account-permit-state` Internally distinguish `spent`, `held` and `available`. `spent` is committed accounting usage, not a claim that every possible instruction of a failed atomic adapter ran. `held` reserves an upper bound for a future action such as rollback; it is not spent work and is not reported as completed work. Admission checks `spent + held + requested <= ceiling` for the cumulative dimensions, and the proposed peak for depth. Unbounded performs the same arithmetic and reporting without the comparison. Unused held credit can be released, but spent work and started requests are never refunded. Failure is latched even if release later makes credit available. A depth return does not reduce the recorded peak (`rule:execution:counted-library-work`).

**Decision (Concurrent admission)** · `dec:execution:account-concurrent-permits` Parallel children receive explicit permits whose combined holds are admitted in the one parent account before they start. Their events settle into that account; neither a thread nor a future owns a copied allowance. An in-flight resolver is not cancelled by another child's exhaustion, but the coordinator starts no new resolver afterward. Permits already issued for indispensable closing actions remain valid only for those actions. The initial implementation may serialize these admissions; no concurrency machinery is required for the account conversion (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

### Concrete account surface · `sec:execution:account-concrete-interface`

**Decision (Account modules and scope)** · `dec:execution:account-concrete-interface` The declarations below fix the common account's Rust surface. `pn_cbor_serde::account` and the existing count implementation are available under `any(feature = "serde", feature = "value")`; `account` publicly re-exports `Count`, while the count module need not become public. The public `extents` module is available under `value`. This keeps the converted Serde-only slice bridge buildable and gives document consumers the common backing checks without importing their grammar interpretation into the codec. These are implementation requirements, not claims that the declarations are built (`sig:execution:account-selection-interface`), (`impl:cbor:extent-conversion-order`).

**Signature (Exact naturals and observations)** · `sig:execution:account-count-interface` Counts use four physical inline `u32` limbs followed by a normalized little-endian `Vec<u32>`; zero has one logical limb regardless of storage. The extra inline space carries administrative additions to infallible `from_u64` operands without allocating a refusal. Fallible constructors and arithmetic that produce larger operands prepare their carry and refusal backing before returning them. This physical choice does not move the schedule's two-limb growth threshold: logical width above two still pays (`alg:execution:account-growth-admission`), regardless of whether physical inline space suffices. `from_be_bytes` accepts only nonempty minimal unsigned big-endian bytes and reports host backing failure separately. Arithmetic and explicit copying are fallible, including parsing a wide count; no infallible `Clone` is promised. Standalone helper failures carry phases `count.parse`, `count.copy`, `count.add`, `count.mul` or `count.sub`; an accounted caller retains its enclosing operation phase when it latches that failure. Known-reservation subtraction is crate-private and cannot underflow. Closing uses already reserved destinations rather than requesting backing through an allocating helper after a stop (`dec:execution:account-widening-naturals`), (`alg:execution:account-growth-admission`), (`dec:execution:account-cleanup-reservation`).

**Listing (Count and usage declarations)** · `listing:execution:account-count-types`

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
pub enum Selection { DefaultsV1, ExplicitBounded, ExplicitUnbounded }
pub fn defaults_v1() -> Ceilings;
```

**Decision (Permit charge point)** · `dec:execution:account-admission-spend` Successful primitive admission spends its `32 * L` administrative work and any meter-growth work/requests performed at admission immediately, and holds the remaining productive charge and request deltas until `Permit::start`. Starting spends those held deltas once; dropping an unstarted permit releases only its unspent hold, never the administrative or meter-growth work/requests already performed. Atomic admission still checks the entire charge in dimension order; a refused admission debits no dimension and latches the stop. A later attempted admission, including zero delta, starts no action and returns that latch. A small structural event therefore spends 512 W at admission and 4 W on start, totaling the existing 516 W; admitting then abandoning it spends 512 W. This prevents successful admission probes from doing uncharged administration without changing the schedule or refunding spent work (`alg:execution:account-administrative-charge`), (`alg:execution:account-before-action`), (`def:execution:account-permit-state`), (`ex:execution:account-administrative-example`).

**Signature (Account capabilities and stop handle)** · `sig:execution:account-capability-interface` `Context` owns inline `RefCell` state, uses checked non-reentrant access and releases its internal borrow before returning or invoking host code. `Stop` is a read-only loan of a retained failure slot in the account, not an owned copy of its wide failure counters; repeated stopped calls can return it without allocation. Its `snapshot` and the context's observation methods make fallible owned copies outside the productive action. `fail` moves an already prepared operational cause into the first latch and preserves an existing first cause. A returned stop keeps the context alive but does not prevent prepaid closing. Its private slot selects the first productive, closing or reporting cause, so a failed close or encoding attempt returns its own cause even when productive exhaustion was already latched; later failures do not replace the first cause in any slot. One terminal latch selects the earliest of these causes for `Context::failure` and `AccountReport::failure`; the additional close/report fields preserve their distinct outcomes, not additional balances or renewed operation lifetimes. Leases borrow that same context; a retained result must keep its lease and the account that outlives it. `finish(self)` moves final usage and causes only after the borrows end. It cannot certify success merely because a lease was dropped (`dec:execution:account-wide-failure-storage`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-partial-findings`).

**Listing (Account capability declarations)** · `listing:execution:account-capability-types`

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
pub struct AccountReport {
    pub usage: Usage,
    pub failure: Option<OperationFailure>,
    pub close_failure: Option<OperationFailure>,
    pub report_failure: Option<OperationFailure>,
}
pub enum FailureClass {
    Exhausted, Malformed, Nonconforming, Unsupported, EvidenceUnavailable,
    AdapterContractViolation, HostResourceFailure, Source, Storage, Cancelled,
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
    pub fn finish(self) -> AccountReport;
}
impl<'a> Permit<'a> {
    pub fn start(self) -> Result<(), Stop<'a>>;
}
impl<'a> ClosingLease<'a> {
    pub fn enlarge(&mut self, cost: Counters) -> Result<(), Stop<'a>>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'a>>;
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a>;
    pub fn close(self) -> Result<(), Stop<'a>>;
}
impl<'a> ReportReservation<'a> {
    pub fn permit<'r>(&'r mut self, cost: PrimitiveCost) -> Result<ReportPermit<'r, 'a>, Stop<'a>>;
    pub fn release(self);
}
impl<'a> ReportPermit<'_, 'a> {
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a>;
}
pub fn admit_resolver_call<'a>(account: &'a Context, phase: &'static str) -> Result<Permit<'a>, Stop<'a>>;
pub fn admit_allocation<'a>(account: &'a Context, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>>;
pub fn admit_storage_reservation<'a>(account: &'a Context, phase: &'static str, requested: Count) -> Result<Permit<'a>, Stop<'a>>;
```

**Decision (Local capability traits and close outcomes)** · `dec:execution:account-capability-limits` Without the `test-support` feature, the owned `Context` is Send and not Sync. `Permit`, `ClosingLease`, `ReportReservation`, `ReportPermit` and `Stop` borrowing it are neither Send nor Sync. With `test-support`, the recorder's shared `Rc<RefCell<_>>` field also makes the owned context non-Send, even before a probe is attached; Cargo feature unification applies this to every user of the resolved codec package in that build, including test builds that enable the feature through a development dependency, so a Send-requiring consumer cannot compile against the account in such a graph. Moving an unborrowed production context does not make a borrowing capability transferable. No engine sendable route is qualified by this concrete local surface. Capability values are neither Clone nor Copy. A resource's ordinary drop must settle its prepaid release through its lease; dropping the lease alone records an unsettled obligation, not a successful close. `ClosingLease::fail` records an already prepared release failure in the closing slot while retaining the lease for its remaining obligations; `ReportPermit::fail` similarly records a failed encoding in the reporting slot. These methods record outcomes of actual owner actions, not authority to perform another action. Explicit close returns the retained closing failure and retains its details in `close_failure` without replacing the first productive failure; unused credit releases only after the resource's closing contract permits it. A failed enlargement preserves the old close authority. Report permits authorize only their quoted encoding and cannot restart productive work; an encoding failure is retained in `report_failure` and its returned stop selects that slot. Failure to close or encode also blocks later productive admission without overwriting an earlier productive cause (`dec:execution:account-concurrent-permits`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-report-permit`).

**Decision (Wide failure ownership)** · `dec:execution:account-wide-failure-storage` Preserve the first refusal without allocating at the refusal point. Move owned attempted operands and applicable limits into the retained failure where possible; any duplication of wide spent/held counters needed to preserve refusal-time state while cleanup or reporting continues uses backing prepared before the corresponding productive widening, together with the closing/report scratch. Root `begin` consumes supplied counts and creates only inline administration; it does not copy wide ceilings or request backing. A new wide input's prepared operands must carry the storage needed to retain its exact attempted delta, including administrative and growth additions, before admission can use them. Counter preparation and growth must account for that backing under the meter-growth contract; an inability to prepare it is a host failure before the productive primitive, not a fabricated exhaustion. An initial zero refusal remains allocation-free, including a `from_u64(u64::MAX)` work request whose full attempted charge needs more than two logical limbs; its physical inline carry space is specified in (`sig:execution:account-count-interface`). Immediate results borrow through `Stop`; repeated stopped calls never allocate fresh copies. `snapshot`, `failure` and `Stop::snapshot` are explicitly fallible observation copies and cannot replace the preserved cause when copying fails. `finish` moves prepared state, including independently retained close and reporting failures. The first-failure selector may refer to a closing or reporting cause without duplicating it during a stop; any duplicate payload required by the final report must also use prepared backing. This choice requires controls with wide limits, attempts, refusal snapshots and later cleanup, and a refusal-point allocation trap; a passing inline-only control is insufficient (`dec:execution:account-zero-allowance-result`), (`alg:execution:account-growth-admission`), (`dec:execution:account-cleanup-reservation`), (`def:execution:account-exhaustion-consistency`).

**Argument (Why failures borrow before copying)** · `arg:execution:account-stop-ownership` Returning an owned wide `OperationFailure` on every admission attempt would either allocate after latching or exhaust a finite stock of preallocated copies. A borrowed stop handle keeps the first cause reachable while allowing the account's reserved cleanup transitions; it holds no `RefCell` guard across a call. Owned copies are an explicit fallible observation, and final transfer moves the retained cause. Preparing the one retained refusal and cleanup state before widening avoids discovering a need for diagnostic backing only after an action has consumed its allowance (`sig:execution:account-capability-interface`), (`dec:execution:account-wide-failure-storage`).

**Decision (Public value traits)** · `dec:execution:account-public-traits` Every public type in these listings implements Debug. `Count`, `CountInputFailure`, `Allowance`, `Ceilings`, `Counters`, `Usage`, `PrimitiveCost`, `OperationFailure`, their payloads and `AccountReport` implement PartialEq and Eq by value; counts compare normalized magnitudes, not reserved capacity. `Selection`, `BoundedOrigin`, `Dimension`, `FailureClass`, `ContainerKind` and `StreamExtent` implement Clone, Copy, PartialEq and Eq. Owned types containing wide counts have no infallible Clone or Copy contract; capability and context types have neither equality nor cloning authority. Debug and observation copies are outside productive execution unless separately admitted as diagnostics. Test-support traits and snapshot payloads are fixed by (`sig:execution:account-recorder-interface`), (`dec:testing:design-recorder-storage`); the lint and comparison requirements are (`rule:testing:lint-contract`), (`verif:testing:design-account-controls`).

**Open Question (Sendable account capability)** · `open:execution:account-sendable-capability` Accounting and execution must specify and qualify a sendable account owner and capabilities before an asynchronous consumer requiring Send closes against this interface. The local RefCell-backed borrowing contract does not satisfy that requirement. The cumulative schedule, first latch, prepaid cleanup and single-account semantics remain the constraints on that separate surface; no unsafe Send implementation or concurrency engine is admitted here (`dec:execution:account-capability-limits`), (`dec:execution:account-concurrent-permits`), (`dec:execution:engine-send`).

**Decision (Shared productive account borrow)** · `dec:execution:account-shared-borrow` Productive callers in every package borrow the common account through a shared reference. Exclusive access belongs to a mutable cursor, sink or capability, not to the account loan. Setup may require exclusive access before capabilities exist, and final report transfer consumes the context after its loans end. This follows the interior-state and short-borrow contract in (`sig:execution:account-capability-interface`): retained closing leases and nested operations must coexist without holding an exclusive account borrow across a callback. It does not make the local context Sync or its capabilities sendable (`dec:execution:account-capability-limits`).

**Decision (Started operational failures stop the account)** · `dec:execution:account-started-failure` The driver of a started action records a returned host, source or storage failure, cancellation or adapter-contract violation through the account's first-cause latch before returning. Later productive calls return the retained cause without fresh admission; only prepaid closing or reporting can proceed. A previously latched cause wins, and closing/reporting failures retain their separate slots. These are operational stops, not a completed negative predicate or a failed union candidate, which can still be part of a productive search. Latching at the common account prevents another adapter from starting work after the operation has stopped while preserving already spent charges (`sig:execution:account-capability-interface`), (`alg:execution:account-before-action`), (`dec:execution:account-cleanup-reservation`), (`dec:adapters:failure`).

## Bounded defaults · `sec:execution:account-defaults`

**Decision (Fallback policy)** · `dec:execution:account-default-selection` The edition-1 default is a single versioned set for a root operation, including its preparation and any requested nested work. It is a safe fallback for a caller who has not selected resource policy, not a bound on valid document size or a promise to handle every normal workload. A caller can select different finite values or explicit unbounded operation. These numbers are engineering defaults, not measured entry timings or host recommendations (`rule:execution:caller-allowance-and-fallback`).

**Table (Default magnitudes and reasons)** · `tab:execution:account-default-magnitudes` The following display gives the default magnitudes and reasons fixed by this design.

|Dimension|`defaults_v1()`|Reason|
|---------|---------------|------|
|Work|67,108,864 W (`2^26`)|A finite envelope that admits, with the accounting overhead below included, about 44.7 million octets inspected once in full blocks, 26.8 million copied, 7.9 million hashed with the supplied adapter, or 43,520 one-octet CBOR items counting only their structural event, head octet and exit. Repeated candidate searches and pathological predicates still consume it.|
|Resolver calls|256|Enough for a finite set of explicit dependencies without making an absent caller policy an unrestricted acquisition request. Recursive following consumes the same allowance.|
|Allocation request bytes|33,554,432 (`2^25`)|Bounds cumulative logical buffer requests, including reallocation and scratch churn, rather than assuming a single live allocation describes the operation.|
|Storage reservation bytes|268,435,456 (`2^28`)|Allows private staging beyond the resident fallback without permitting an unlimited spill-to-storage operation by default. A default account exhausts its work after copying about 27 million octets, well before filling this ceiling, so it bounds repeated reservations rather than the size of one staged object.|
|Depth|4,096|Allows substantially nested data while retaining a caller-visible finite fallback. Iterative traversal makes this independent of the call stack; it is not an implementation recursion guard.|

**Decision (Default selection and publication)** · `dec:execution:account-default-scope` Defaults are selected once, not once per file, alternative, hash pass, resolver result or store transaction. In particular, a bundle is not permission to multiply the default by its members. An explicitly unbounded caller gets none of these five ceilings. Publishing a changed default set or charge schedule is a consumer-visible change under (`rule:compatibility:pre-stable-coordination`); the selected schedule/default identifiers travel with usage.

**Caveat (Resource-cost compatibility limit)** · `cav:execution:account-default-compatibility` (`rule:compatibility:mechanisms-without-host-policy`) does not promise that later releases keep identical resource costs or impose a consumer's allowance-stability policy.

## Charge schedule · `sec:execution:account-charge-schedule`

**Definition (Schedule identity)** · `def:execution:account-schedule-identity` The schedule uses identity `io.github.siedelweber.pntransport.accounting`, edition 1. The identifier and error carrier appear in the wire-forms identifier table (`tab:transport:wire-identifier-suffix-table`). A changed schedule takes a new edition. Costs are mathematical integers. “Before” means the permit is obtained before the byte read/write, state transition, allocation request or call, not after an operation has consumed resources (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

### Primitive charges · `sec:execution:account-primitive-charges`

**Definition (Logical blocks)** · `def:execution:account-primitive-blocks` The following are base work charges. Add the common metering charge described next exactly once per primitive admission. Octet work over one contiguous run is admitted in logical blocks. A run is one head, payload chunk, compared key pair, copy, hash write or transfer; it is split from its start into blocks of 1,024 octets and a final shorter block. Each block is one primitive whose base charge is the sum of its octet reads, writes and per-octet scalar operations. A block is admitted in full before its first octet is touched, an early end keeps that charge, and the first refusal falls on a block boundary. The block size belongs to the schedule edition, so a vectorized implementation neither enlarges nor splits a block. Every other batch is a repetition of primitive admissions with the same total charge and first-refusal point. An admitted atomic adapter call is a separately specified primitive whose declared cost is reserved before the call (`rule:execution:counted-library-work`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Table (Primitive schedule)** · `tab:execution:account-primitive-charges` The following display gives the primitive schedule fixed by this design.

|Primitive|Base W|Definition|
|---------|------|----------|
|Inspect one octet|1|One logical read of a byte for syntax, comparison, UTF-8, numeric interpretation or a content check. Re-reading it in another pass counts again. A validated borrow with no payload inspection does not generate these events.|
|Write/copy/move/zero one octet|1|One destination-byte action. A copy additionally charges its source read, so copying `n` bytes costs `2n` base W. Overlapping moves use the same rule. Host allocator zeroing is represented by the admitted allocation operation, not asserted to be an observed library loop.|
|Fixed scalar operation|1|One comparison, arithmetic or bit operation on an operand of at most 32 bits, including a fixed scalar predicate. A fixed-width value wider than 32 bits costs one unit per 32-bit word. Lengths, offsets, counts and decoded CBOR arguments always use the natural-number rule below on their logical magnitude, so the host's pointer width changes no charge.|
|Exact natural-number operation|`1 + max(a, b)` for addition, subtraction or comparison; `1 + 2*a*b + a + b` for multiplication|Normalized base-2^32 operands have `a` and `b` limbs; zero has one logical limb. Charge the full declared span, even if a comparison determines its result early. The multiplication charge covers the specified schoolbook limb products and carry accumulation. These are whole arithmetic primitives, including their operand reads and internal limb operations; scratch allocation remains separate. An optimized implementation of the same primitive retains that charge.|
|Structural event|4|Enter/check one CBOR value, syntax node, contract rule application, constraint operator, alternative candidate or traversal continuation. Child events are additional. Exiting a frame is 1 W. Visiting a repeated definition or candidate counts again.|
|Indexed access|1|One already checked slot lookup. Searching is not one access: each examined slot and key comparison is charged. A hash-table lookup includes hashing and each probe/equality comparison; a tree lookup includes each comparison.|
|Allocation/deallocation request|32|Dispatch one host request or release. A started allocation adds the full requested new capacity to dimension 2; allocation itself does not imply a source copy, which is charged separately. Cleanup release work is prepaid as described below.|
|Storage or source adapter dispatch|32|Dispatch one quote, begin, pull, append, read, freeze, close or abort action, including empty/final probes. Add its admitted adapter cost and all library-side byte/structure work. A separately reserved nonresident capacity request adds dimension 3.|
|Resolver invocation|64|Admit and issue one resolver call, adding one to dimension 1. Arguments, binding checks, result inspection and observation are separate library primitives. No charge estimates the resolver's internal work.|
|Observation/cancellation event|4|Test a cancellation flag or create an observation event. Formatting, byte capture, allocation and an admitted sink call add their own charges. No event is a zero-cost escape from repeated work.|

**Caveat (Algorithm agreement)** · `cav:execution:account-algorithm-agreement` The unit vocabulary covers the library's logical processing, not every compiler instruction, cache miss or host allocator instruction. Scalar dispatch and meter administration are included in these charges rather than recursively producing events for every instruction used to count an event. Unconditional input-sized loops, searches, copies, formatting or dependency work cannot be hidden inside a fixed event. Two implementations presented with the same primitive, widths and account state compute the same charge. Different algorithms may perform different primitive sequences and therefore have different totals; this design does not force a quadratic search and an indexed search to report equal work. A composite primitive's admitted cost includes its internal reads and arithmetic; do not charge them a second time as child primitives. Separate acquisition, projection, copying or a later pass remains separately charged. The owning guide lists these boundaries and the primitive sequence of each supported operation as part of the identified schedule edition, so that nesting APIs cannot double-debit one action or omit another. Implementations that follow one edition's sequences agree on the work and resolver-call charges of the same operation; an implementation with a different algorithm does not claim that agreement, and no stability across editions is promised. Allocation-request bytes also depend on element layout and growth policy, so they agree only where the guide fixes both (`rule:execution:counted-library-work`).

### Metering the meter · `sec:execution:account-meter-charges`

**Algorithm (Administrative charge)** · `alg:execution:account-administrative-charge` For each primitive, let `L` be one plus the sum of the logical 32-bit limb widths of the five spent/peak counters, the held counters and the primitive's proposed deltas, using its base work delta before the metering charge. Zero has width one; absent holds have value zero. Add `32 * L` W for account inspection, comparisons, exact updates, latching and ordinary fixed-size outcome bookkeeping. Use the same formula in bounded and unbounded modes: it describes the common operation, not a bonus ceiling check charged only to bounded callers. Representation choice, CPU width and SIMD path do not change these logical widths. Limits' normalized lengths are cached; comparing a short counter with a much longer limit does not scan the longer limit. When lengths agree, their scan is covered by `L` (`rule:execution:counted-library-work`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Counter backing)** · `alg:execution:account-growth-admission` This is a fixed contractual charge for meter administration, not recursive self-measurement. Its own calculation does not generate another metering charge. Implement it with bounded work per participating limb and document that argument in the guide. Counter growth is charged by logical width, not by representation. When an admission raises a counter or hold to a new greatest width of `w` limbs, with `w` above two, it adds 32 W and `4 * w` allocation-request bytes for that counter. These additions are computed once from the admission's other deltas and are not part of `L`; a further width change that they cause is charged by the next admission. An implementation with another inline capacity or growth policy keeps this charge, does not charge its physical request again, and acquires the backing it needs before the action. If that backing cannot be acquired, no productive action starts. All counter lengths and their sums are themselves exact; a host-sized limb count is not a silent ceiling on the mathematical account (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Example (Administrative arithmetic)** · `ex:execution:account-administrative-example` The constants deliberately favor a simple reviewable upper accounting cost over a CPU calibration. For example, with five zero counters, five zero holds and five zero proposed deltas, `L = 16`, so the administration charge is 512 W; replacing the work delta by a small nonzero base charge leaves its width one. A structural event at that state therefore charges 516 W. Counter growth can change that charge; batching must use the sequential states, not multiply the first state's cost across a widening boundary. The five deltas always occupy the same slots, including zeros, so omitted dimensions cannot change the cost. The held depth slot is zero because depth is a proposed peak, not consumable credit (`alg:execution:account-administrative-charge`).

### Composed operations · `sec:execution:account-composed-charges`

**Definition (Operation charges)** · `def:execution:account-composition-schedule` The following schedule specifies the charge of each composed operation (`rule:execution:counted-library-work`), (`rule:cbor:selected-root-evaluation`).

**Table (Composed schedule)** · `tab:execution:account-composed-charges` The following display gives the composed schedule fixed by this design.

|Operation|Required primitive accounting|
|---------|-----------------------------|
|CBOR head and payload|One structural event per item/head, octet inspections for the actual head and any examined payload, scalar/limb operations for decoded arguments, and frame entry/exit. Definite and indefinite encodings charge the heads actually present, including empty chunks. Writing charges emitted head and payload octets.|
|Map order/uniqueness|Charge the indexed/search operations and both key byte reads for each compared byte, plus scalar comparisons. Equality is confirmed on actual values, not assumed from equal digests. A repeated comparison costs again. No sorting is performed by a reader to repair order.|
|Extent check|Charge the head/prefix grammar, exact magnitude comparison and each actual child/byte examined by the backing walk. The extent itself is not a reservation or work proportional to nonexistent content. Opaque bytes already resident can establish presence by a checked remaining-length comparison.|
|CDDL syntax/resolution|Charge examined source octets, syntax transitions, symbol/key comparisons, rule-reference follows, copying and storage requests. Backtracking alternatives keep their costs; neither the work counter nor its refusal latch is restored with a parser cursor.|
|Selected roots and alternatives|Charge each rule/type application and candidate check, including failed candidates and the work proving uniqueness. An unfinished candidate is not a cheap negative result. Reusing an already checked immutable contract avoids actual repeated preparation, but checking its identity and fetching a cached plan still costs its own work.|
|Declarative constraints|Charge each operator, path access and quantified member, then its byte/limb comparisons and allocations. Exact prefix magnitude, byte order, branch selection, compound emptiness and two-collection quantification share the schedule. Short-circuiting skips only work genuinely not performed; support discovery is still complete for reachable operators.|
|Predicate/prefix adapters|Charge dispatch, resolved identity lookup and the admitted primitive sequence or atomic cost formula. A prefix grammar returns magnitude and consumed length; its absence is unsupported, not a zero-cost false predicate. All library-controlled parsing inside it remains counted.|
|Hashing|Charge each fresh state, every consumed byte and finalization under the selected algorithm adapter schedule. Projection construction and copying are separate; emission and frozen read-back are separate hash passes. No charge is inferred from digest width.|
|Storage and publication|Charge quotes, capacity reservations, source acquisition, actual encoding, each I/O dispatch and transferred-byte handling, read-back, binding checks and finalization. A read-back does not inherit the emission's paid byte inspections. Reserve cleanup before taking responsibility for private resources.|
|Retrieval|Charge the resolver invocation once, then library result handling, exact-byte/name checking, contract preparation and any explicitly requested further following. Missing or mismatching results consume their actual work; cycles cannot reset the account.|
|Diagnostics and observations|Charge construction, captured bytes, formatting, collection and admitted sink work. A completed finding is not free because it describes a failure. Opaque global subscribers cannot be treated as automatically admitted accounting adapters.|

**Definition (BLAKE3 charge proposal)** · `def:execution:account-blake3-formula` For the initially supplied BLAKE3-32 adapter, the proposed schedule assigns base charges of 64 W for state initialization, 8 W per consumed input byte, 64 W per write dispatch and 512 W for finish, plus 64 W per level in the final tree reduction. A level is counted from the logical 1,024-byte chunk tree, independent of SIMD width: use `ceil(log2(max(1, ceil(total_bytes / 1024))))`. The formula uses exact arithmetic. Finalization reserves its cost before calling the backend. These are contractual logical costs for this adapter, not measurements or claims of an exact instruction bound. Admission must inspect initialization, all enabled backend paths, writes and finish and their workspace, and reconcile any missing input-sized work before the adapter is marked ready. Other algorithms supply their own reviewed schedule; the hash protocol itself remains unchanged by accounting (`rule:composition:minimal-hashing-contract`), (`rule:execution:counted-library-work`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Hash admission blocks)** · `alg:execution:account-hash-blocks` State initialization and finish are one admission each. A hash write is admitted in the schedule's 1,024-octet blocks: the first admission carries the dispatch and its block's per-byte charge, and each further block is one admission. Chunking can therefore change dispatch and metering charges, but not the base per-byte cost or the final tree formula. A zero-length hash write still pays its dispatch and one metering charge. Similarly, a storage request that returns zero bytes pays the dispatch and its actual work. Optimization may combine physical operations only while preserving logical charge points and outcomes; it cannot change the refusal boundary by hashing an unadmitted block first and charging it later (`rule:composition:minimal-hashing-contract`), (`rule:execution:counted-library-work`).

## Admitted adapters · `sec:execution:account-adapters`

**Decision (Adapter editions and fixed hasher identities)** · `dec:execution:account-adapter-admission` A registry admission records the adapter identifier/edition and source revision, supported operations and input domain, incremental primitive reporting or an atomic cost formula, workspace/capacity requests, termination/cleanup behavior, and independent controls. For adapters, recipes and hashers, an edition is an unsigned integer, as in descriptor extension entries, not a release-version triple. The edition changes whenever the identified meaning changes; an existing identifier/edition pair keeps its meaning (`rule:compatibility:one-meaning-per-identifier`). A hasher's digest function never changes under its identifier: a different function takes a new algorithm identifier. A naming procedure fixes that hash identity; a standalone name carries its procedure identifier and no procedure edition, so a changed reading, hash selection or uniqueness flag requires a new naming-procedure identifier. The hasher's edition therefore covers only its admission, such as its cost declaration. All formula operands come from already checked content or explicit operation parameters. Computing a quote is itself charged and cannot recursively call unmetered user code. The built-in quote arithmetic uses the natural-number schedule; a custom quote routine needs a previously admitted finite quote cost or an incremental permit. A document naming procedure's reading and uniqueness flag are separate from the byte-hash algorithm and from its cost-admission edition. Naming declarations keep their meaning under their identifier, while accounting for the reading and hash remains cumulative. Library reference positions retain exact-byte BLAKE3-32; this does not change the supplied adapter's proposed cost formula or waive its evidence (`rule:composition:declared-naming-readings`), (`rule:composition:wire-name-type-declarations`), (`rule:documents:library-form-reference-algorithm`). The descriptor binds supplied predicate and grammar admissions through (`dec:constraints:descriptor-predicate-admission`) and (`dec:constraints:descriptor-grammar-admission`).

**Decision (Incremental admission)** · `dec:execution:account-adapter-permits` Prefer incremental adapters: a scoped permit admits each work unit and request before performing it. For an atomic dependency call, reserve its full declared cost and all possible workspace first; commit that contractual cost when the call starts, even if it returns early. Do not describe that charge as measured internal operations. An adapter with data-dependent work lacking either incremental metering or a justified atomic bound cannot support the accounted facility. A resolver is the explicit exception for its internal work, not a model that predicate, regex, observation or storage adapters may adopt by renaming themselves (`rule:execution:counted-library-work`).

**Decision (Understated costs)** · `dec:execution:account-understated-costs` An attempted increment beyond an adapter's own declared operation allowance, before the work occurs, is `AdapterContractViolation`, not caller exhaustion, malformed content or a false predicate. The library latches failure and exposes no acceptance token. A declared allowance is a cost formula over checked content, never a fixed ceiling on content-dependent work; an adapter that can state only a fixed ceiling is not admitted for explicitly unbounded operation, where reaching that ceiling would be a library resource refusal. If the caller account itself cannot admit a correctly declared next operation, that is `Exhausted`. Controls distinguish these cases by giving the caller ample allowance while deliberately understating the adapter declaration. A primitive performed without asking its permit is an implementation defect that the type interface alone cannot detect; review and independent operation/allocation observations are required. If discovered after execution, invalidate that admission and its successful accounting claim rather than inventing retrospective boundedness or silently increasing the cost. Any replacement admission and pin needs its own review and consumer notice (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Caveat (Regular-expression admission)** · `cav:execution:account-regexp-evidence` The existing regex wrapper calls only a bounded-match entry and receives a result rather than an operation trace (`packages/document/src/evaluation/regexp.rs:157`). Passing the largest integer as its budget cannot implement unbounded counting. Its readiness needs an instrumented compile/match adapter or a dependency change exposing the required incremental counts and iteration guarantees. Whether the dependency can expose them is not established. The wrapper's current fixed budget is not retained as a fallback inside an explicitly unbounded call (`rule:execution:counted-library-work`).

## Admission and exhaustion · `sec:execution:account-action-admission`

**Algorithm (Admission before action)** · `alg:execution:account-before-action` Before a primitive, compute its exact proposed deltas and any required growth/closing reservations without performing its productive action. Admit all dimensions atomically in ID order, record the permit, then perform the action. If more than one dimension would fail, report the lowest ID; no failed admission partially debits the other dimensions. A started atomic operation keeps its committed contractual charge even on host or adapter failure. A permitted continuation settles held work into spent work; it does not mint credit (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Decision (Zero allowance)** · `dec:execution:account-zero-allowance-result` An initial zero ceiling can refuse the first requested primitive, before an allocator, parser or resolver starts. The immediate refusal is a fixed `Stop` handle borrowing its account; the account retains the exact failure by moving prepared operands and using already reserved backing, without allocating a diagnostic string or copying wide counters at refusal (`dec:execution:account-wide-failure-storage`). Meter gates and fixed outcome bookkeeping belong to the primitive admission protocol and its scheduled administrative cost; returning a refusal is not permission to execute a failed primitive or begin a formatting pass. This schedule counts logical operations, not a claim that a zero allowance prevents the CPU instructions needed to reject a call. Rich diagnostics, traversal, serialization and observation after a refusal are real operations and require paid permits (`rule:execution:caller-allowance-and-fallback`).

**Decision (Cleanup reservation)** · `dec:execution:account-cleanup-reservation` Before creating a resource whose failure path needs cleanup, hold the admitted cleanup work, capacity and any needed scratch. Increase that hold before extending the private resource. An adapter's abort cost must cover the resource extent already accepted, not a constant guessed independently of it. Closing quotes also cover meter costs at closing: under either allowance selection, raise the existing holds before any productive action that would widen the relevant counters, including widening caused by the enlarged holds themselves. Use the same quoting algorithm in both modes, rather than a bounded-only estimate derived from the ceiling; equivalent admitted traces then retain identical charges. Failure to establish the enlarged hold prevents that action, leaving the old resource and its existing closing permit intact. At exhaustion only those already admitted closing actions may run, and they may not invoke a resolver, continue semantic checking or publish a subject. No emergency allowance is added after failure. The reported failure distinguishes work already spent from credit still held for closing, and a final close report can record what was actually settled. Unused holds release without clearing the latch. This permits responsible cleanup without treating exhaustion as authorization for new work (`inv:composition:availability-and-completeness-claims-remain-honest`), (`rule:execution:no-calls-after-exhaustion`).

**Caveat (Closing contracts)** · `cav:execution:account-adapter-completion` If the source/storage cannot supply a bounded closing contract for bounded operation, it is not an admitted bounded adapter. Under unbounded operation the cleanup still counts and can fail according to the host/storage contract; it is not promised to terminate. The library may not leak resources deliberately as a substitute for designing its cleanup path. Iterative disposal with already reserved workspace is preferred to an allocating recursive destructor. Host termination or a caller-owned panic policy does not become a library completeness claim (`inv:composition:availability-and-completeness-claims-remain-honest`).

**Signature (Local outcomes)** · `sig:execution:account-error-interface` The following owned payloads preserve the local failure classes, including source, storage and cancellation. Immediate account calls return the borrowed `Stop` in (`sig:execution:account-capability-interface`); an owned observation is copied fallibly and final transfer moves it. `Location::offset` is absent when no location is already available; magnitude-only checks must not invent a byte offset. `HostResourceFailure::requested` is present only when its exact count is already owned or backed, otherwise `None`; constructing a host failure never needs another failed allocation. Static phase and identifier fields do not allocate diagnostic text (`dec:execution:account-wide-failure-storage`), (`rule:execution:distinct-exhaustion-error`).

**Listing (Error types including HostResourceFailure)** · `listing:execution:account-error-types` The following display gives the error types including hostresourcefailure fixed by this design.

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
pub enum BoundedOrigin { DefaultsV1, Explicit }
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
```

**Decision (Partial findings)** · `dec:execution:account-partial-findings` The error distinguishes an attempt that did not start from partial effects of an earlier started resolver or delivery. It is never a domain error or a fifth standard reference outcome. A partial return may carry individually completed findings with their input bindings; it must state that the operation is incomplete, must not fill unchecked findings with success or “missing”, and must not expose a partially sealed subject. A failed next check does not revoke a genuinely completed earlier finding, but those findings do not establish completeness of the requested set. There is no automatic retry with a fresh allowance or a current substitute for missing material. A demonstrated violation of a name type's uniqueness claim follows the separately adopted release/debug panic, not any OperationFailure variant or exhaustion carrier; the existing absence of a universal host-allocation panic policy does not weaken this specific requirement (`rule:composition:release-enabled-uniqueness-assertion`).

### Exhaustion carrier · `sec:execution:account-exhaustion-carrier`

**Definition (Separate exhaustion result)** · `def:execution:account-exhaustion-form` The design defines a separate rules-layer control carrier identified by `io.github.siedelweber.pntransport.exhaustion`, edition 1. It is not a document kind, a reference result, a domain error code or a new finding class in the existing report. A caller can encode it for a failed operation without claiming that a normal complete response was produced. Its wire placement in a higher response is explicit: the response/execution guide selects a terminal control result rather than disguising it inside an ordinary complete answer. No HTTP status or listener behavior is chosen here (`rule:execution:distinct-exhaustion-error`), (`tab:transport:wire-identifier-suffix-table`).

**Listing (Exhaustion CDDL)** · `listing:execution:account-exhaustion-cddl` The following display gives the exhaustion cddl fixed by this design.

```cddl
counter = bstr .ne h''
usage = [work: counter, calls: counter, allocations: counter,
         storage: counter, depth-peak: counter]
exhaustion = {
  0: "io.github.siedelweber.pntransport.exhaustion",
  1: 1,
  2: ["io.github.siedelweber.pntransport.accounting", 1],
  3: 0 / 1,                 ; explicit bounded / defaults-v1
  4: 0..4,                  ; dimension ID
  5: counter,               ; applicable ceiling
  6: usage,                 ; spent/peak snapshot at refused admission
  7: counter,               ; held in the failed dimension
  8: counter,               ; attempted delta, or proposed absolute depth
  9: tstr,                  ; declared library phase/operation identifier
  10: false                 ; the requested operation did not complete
}
```

**Example (Exhaustion bytes)** · `ex:execution:account-exhaustion-example` **Layout example.** A defaults-selected account has spent 67,108,608 W with nothing held, and one structural event asks for 516 W against the 67,108,864 W ceiling. The phase text `decode` is illustrative. The carrier is 141 bytes in the deterministic profile; it awaits implementation verification (`def:execution:account-exhaustion-form`).

**Listing (Exhaustion example hex)** · `listing:execution:account-exhaustion-hex` The following display gives the exhaustion example hex fixed by this design.

```text
ab
00 78 2c 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e
   70 6e 74 72 61 6e 73 70 6f 72 74 2e 65 78 68 61 75 73 74 69 6f 6e
01 01
02 82 78 2c 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e
      70 6e 74 72 61 6e 73 70 6f 72 74 2e 61 63 63 6f 75 6e 74 69 6e 67 01
03 01
04 00
05 44 04 00 00 00
06 85 44 03 ff ff 00 41 00 41 00 41 00 41 01
07 41 00
08 42 02 04
09 66 64 65 63 6f 64 65
0a f4
```

**Definition (Carrier consistency)** · `def:execution:account-exhaustion-consistency` Each counter is the minimal nonempty unsigned big-endian byte string: zero is `h'00'`; leading zeros in a longer string are refused. This avoids a 64-bit reporting limit without changing count semantics into floats or text. The attempted value is the complete refused delta, including its metering and growth charges and any hold it asks for. The map is written in the library deterministic profile. For cumulative dimensions, a well-formed carrier requires `spent[dimension] + held + attempted > ceiling`; for depth, `held` is zero and the proposed absolute depth exceeds the ceiling. The carrier is impossible for an unbounded origin. A schedule or edition the receiver does not understand is unsupported; it is not reinterpreted under a newer schedule. The phase identifier is supplied from prepared operation metadata, not arbitrary formatted exception text. The carrier records the refusal-time snapshot, not an assertion that cleanup and later error delivery cost nothing (`rule:execution:distinct-exhaustion-error`).

**Caveat (Reports remain separate)** · `cav:execution:account-report-separation` Already completed findings, request correlation and any subsequently settled cleanup report remain separately bound material. They are not hidden in key 10 or encoded as successful reference results. A location can be supplied by the containing protocol from already retained evidence; this minimal carrier does not require allocating a path at exhaustion. A consumer must not mistake the absence of a delivered carrier for successful completion (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Decision (Report admission)** · `dec:execution:account-report-permit` Encoding and delivering this carrier are accounted work. Reserve a reporting permit before the operation if the caller requests a guaranteed attempt to encode it, or let the caller request a separate encoding operation with an explicit account afterward. Do not silently replenish the exhausted operation. A reporting reservation is computed from checked counter/phase widths and grows before a width-changing productive action; it is not an unbounded fixed-size promise. If no reporting permit exists, the in-process failure remains available, but the library promises no automatic CBOR allocation or network delivery. A separately exhausted encoding attempt produces no completed carrier. This resolves the self-reporting problem without an uncounted diagnostic path or a recursive carrier describing its own serialization cost (`rule:execution:counted-library-work`).

## Content-backed extents · `sec:cbor:account-content-extents`

**Algorithm (Resident backing)** · `alg:cbor:extent-resident-backing` **Resident strings.** Inspect the head under the account, retain its exact declared magnitude, and compare it with the bytes remaining in the supplied slice. Use subtraction or exact magnitudes rather than an overflowing `start + length`. A completed comparison showing too little content returns malformed before an allocation request sized by that declaration. UTF-8 and semantic checks remain separate later obligations. A bounded account that cannot finish reading/comparing the head returns exhaustion, not a guessed malformed verdict. No byte loop proportional to a nonexistent payload runs merely to discover its absence (`rule:cbor:selected-root-evaluation`).

**Algorithm (Container backing)** · `alg:cbor:extent-container-backing` **Containers.** Do not reject a claimed element count merely because it exceeds the remaining item allowance and call that an extent judgment. First establish backing by a metered iterative structural walk, without allocating a vector of the claimed count. It can use stack storage proportional to structure actually encountered. On early end, malformed wins because that completed check found unbacked content; if traversal exhausts first, return exhaustion. Map entry counts are converted to child obligations with exact arithmetic, not saturating multiplication. A validated cursor or immutable preflight index can be reused by the later allocation, with its identity retained; a mutable second pass must re-establish the claim (`rule:cbor:selected-root-evaluation`).

**Algorithm (Stream backing)** · `alg:cbor:extent-stream-backing` **Streamed input.** Receive into a reusable, explicitly admitted transfer buffer. Each dispatch and received byte is counted; private accumulation grows only as bytes actually arrive, never from a remote length promise. An empty receive still pays dispatch. At end-of-input, compare received structure with the declared extent; truncated content is malformed if that check completes. A bounded account can exhaust while receiving a long prefix of otherwise unbacked input; (`rule:cbor:selected-root-evaluation`) does not require completing arbitrary I/O outside the allowance to discover the eventual truncation. Storage capacity beyond received content is not reserved on the strength of the declaration. A small transfer buffer's capacity is operational workspace, not a promise that unreceived extent bytes exist.

**Algorithm (Prefix backing)** · `alg:cbor:extent-prefix-backing` **External prefixes.** Decode the admitted prefix grammar and its consumed length, preserving the original byte field. A truncated prefix payload is malformed; a complete nonminimal spelling is nonconforming; unknown grammar support is unsupported. Compare its exact magnitude against actual items/bytes before any allocation for that extent. A wider-than-machine magnitude cannot wrap into a small request. A larger declared extent with sufficient completed evidence is malformed; a backed but unequal relational count can instead fail its declared constraint. These checks occur identically in construction and reading, including supplied predicate/grammar adapters (`rule:cbor:bound-constraint-extensions`). Descriptor prefix checks use the identified grammar and operand rules in (`spec:constraints:descriptor-design`).

**Signature (Public backing seam)** · `sig:cbor:account-extent-interface` `pn_cbor_serde::extents` exposes resident/container backing and exact-magnitude comparison to document consumers under `value`. `ExtentCursor::new` validates that `start` is within the immutable slice; private cursor and checked-extent fields prevent fabrication. A `CheckedExtent` retains that same input loan, start and validated end; its magnitude is the backed byte length for a string or the declared entry count for a container. `start` is the first payload byte for `check_resident` and the first child after the already inspected definite container head for `check_container`; indefinite traversal remains with the codec walker. `ContainerKind` distinguishes array elements from map pairs, whose child obligations multiply by two exactly. A container token ends immediately after the declared children, without claiming that following bytes belong to it. These checks finish before extent-sized allocation and supply no grammar or semantic acceptance token (`alg:cbor:extent-resident-backing`), (`alg:cbor:extent-container-backing`), (`def:cbor:extent-refusal-precedence`).

**Listing (Public extent declarations)** · `listing:cbor:account-extent-types`

```rust
// pn_cbor_serde::extents, using account::{Context, Count, Location, Stop}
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
    account: &'a Context) -> Result<CheckedExtent<'input>, Stop<'a>>;
pub fn check_container<'input, 'a>(cursor: ExtentCursor<'input>, declared: &Count,
    kind: ContainerKind, account: &'a Context) -> Result<CheckedExtent<'input>, Stop<'a>>;
pub fn check_stream<'a>(received: &Count, end_of_input: bool, declared: &Count,
    account: &'a Context) -> Result<StreamExtent, Stop<'a>>;
pub fn check_prefix<'a>(declared: &Count, available: &Count,
    account: &'a Context) -> Result<(), Stop<'a>>;
```

**Decision (Prefix interpretation and stream evidence)** · `dec:cbor:account-extent-seam` The constraint facility decodes the identified admitted prefix grammar, retains original bytes and consumed length, and distinguishes truncation, nonminimality and unsupported grammar. It supplies the exact decoded magnitude and independently established available item/byte count to `check_prefix`; the codec compares magnitudes only and receives no grammar string. A completed `declared > available` comparison is malformed; equality or another relation required by a descriptor remains the constraint facility's check. Likewise `check_stream` compares the cumulative count of actually received bytes at end-of-input, returning `Incomplete` before then and `Backed` when the declared magnitude is no greater than the actual received count; it neither receives I/O nor proves structural validity. Its caller owns admitted receives and metered accumulation, and must not substitute a remote promise for `received`. Count-only success is not a reusable validated-cursor token. Resident/container tokens instead retain the actual immutable slice and cannot survive its mutation; cached use keeps that input identity. These seams expose the common arithmetic without transferring grammar ownership or manufacturing content evidence (`alg:cbor:extent-prefix-backing`), (`alg:cbor:extent-stream-backing`), (`impl:cbor:extent-conversion-order`), (`dec:constraints:descriptor-grammar-admission`).

**Definition (Completed extent findings)** · `def:cbor:extent-refusal-precedence` **Malformed precedence is local, not global.** Once a backing check has completed and established missing content, do not subsequently attempt the claimed reservation and replace the malformed result with exhaustion or allocation failure. There is no obligation to predict that result before completing the metered check. For example, the bytes `5a ff ff ff ff` declare a byte string of 4,294,967,295 bytes and contain no payload: sufficient bounded or unbounded checking returns malformed without a payload allocation; insufficient work to inspect its head returns exhaustion. A claimed container with a short actual prefix likewise never triggers an allocation from the claimed total, although its checking stack may have needed legitimate workspace for content already present (`rule:cbor:selected-root-evaluation`).

**Decision (Iterative traversal)** · `dec:execution:iterative-accounted-walks` Every input-controlled walk uses explicit continuation storage on both allowance selections: decoding, syntax parsing, resolution, interpretation, constraints, formatting, clone/equality/hash helpers and disposal. A caller's depth ceiling is checked on semantic depth, not translated into recursion. Nonproductive definition cycles are contract failures, while productive recursion continues under the common account. Finite helper recursion with an input-independent, reviewed bound may remain; no input-sized call-stack growth is admitted. Root depth, child depths and the accounting of following a definition are published consistently across owned and borrowed paths. For explicit graph retrieval, visited-state handling and work/calls—not an invented fixed graph-depth guard—bound repetition when bounded (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Decision (Returned host resource failures)** · `dec:execution:account-host-allocation` Only after content is backed does the host allocation/layout boundary run. A size that cannot be represented by that host's actual allocation interface is a host capacity/layout failure, not malformed content, unsupported grammar or fabricated exhaustion. Where the host API returns a failure, retain it as `HostResourceFailure`; where its allocator aborts, this design supplies no recovery or fixed panic policy. The consumer may choose its own treatment of a returned failure. An admitted adapter with a smaller operational capacity cannot pass it off as an unbounded library contract: its actual host/storage limitation is reported as such, never as a hidden library quota. Chunked storage and widening aggregate positions avoid a needless single-allocation or `u64` total-size requirement (`rule:execution:distinct-exhaustion-error`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

## Existing counters and caps · `sec:execution:account-conversion-inventory`

**Implementation remark (Conversion inventory)** · `impl:execution:account-conversion-reading` The following inventory identifies existing counters and conversions required before a route claims the common account (`rule:execution:counted-library-work`), (`rule:practice:development-order`).

**Table (Counter and traversal inventory)** · `tab:execution:account-conversion-inventory` The following display gives the counter and traversal inventory fixed by this design.

|Present code or record|Reuse, replacement and readiness obligation|
|----------------------|-------------------------------------------|
|`packages/cbor-serde/src/frame.rs:54`, `packages/cbor-serde/src/frame.rs:86`|Reuse the account/latch boundary. Replace `usize` totals, overflow-as-refusal and isolated codec ceilings with the shared natural-number account. Preserve check-before-action behavior.|
|`packages/cbor-serde/src/profile.rs:444`, `packages/cbor-serde/src/profile.rs:464`|Retire per-call finite `Limits` as the root authority on converted paths. The current encoded-key-length-plus-one work formula is an old schedule, not silently equivalent to the new primitive schedule. Record that consumer-visible change.|
|`packages/cbor-serde/src/decode.rs:257`, `packages/cbor-serde/src/decode.rs:281`, `packages/cbor-serde/src/decode.rs:302`|Replace overflow mapped to `TransportLimit`, container count versus remaining-items early refusal, and saturated reservation arithmetic. Put content-backed preflight before extent-sized allocation; map actual host failures separately.|
|`packages/cbor-serde/src/decode.rs:562`|Reuse the iterative decode stack. Convert its growth, item/byte charges and callbacks; an iterative walk alone does not establish common accounting.|
|`packages/cbor-serde/src/count.rs:39`, `packages/cbor-serde/src/count.rs:136`|Reuse counting and completion concepts; replace finite scratch capacity and recursive serde child traversal for the unbounded-ready route. An opaque user `Serialize` implementation cannot certify iterative, accounted library traversal. Generated/runtime adapters need the shared explicit continuation protocol.|
|`packages/cbor-serde/src/value.rs:326`, `packages/cbor-serde/src/value.rs:405`, `packages/cbor-serde/src/value.rs:440`, `packages/cbor-serde/src/value.rs:1265`|Reuse iterative clone/equality/hash/teardown foundations where applicable. Charge their work/workspace and audit ordinary destruction as well as explicitly consuming disposal; no unmetered cleanup escape remains on a ready route.|
|`packages/cddl-serde/src/parse.rs:76`, `packages/cddl-serde/src/parse.rs:99`, `packages/cddl-serde/src/parse.rs:163`|Remove the fixed 128 parse cap and `usize::MAX` surrogate; replace recursive traversal with explicit continuations under either allowance. Preserve syntax faults separately from exhaustion.|
|`packages/cddl-serde/src/schema.rs:17`, `packages/cddl-serde/src/schema.rs:43`, `packages/cddl-serde/src/schema.rs:466`|Reconcile the per-source-byte storage estimate, independent per-phase allowances and saturating remaining-work arithmetic with one account. Estimates may reserve justified work; they may not become hidden caps or substitute for actual content backing.|
|`packages/cddl-serde/src/print.rs:236`, `packages/cddl-serde/src/print.rs:396`|Convert recursive syntax printing and its descendants to iterative metered formatting, including refusal diagnostics. Printing is not an exception because the main operation failed.|
|`packages/cddl-serde/src/resolve.rs:263`, `packages/cddl-serde/src/ast.rs:602`, `packages/document/src/evaluation/borrowed.rs:160`, `packages/document/src/evaluation/borrowed.rs:523`|Convert recursive resolution, operator walks, borrowed preparation and borrowed evaluation to explicit continuations; their depth follows nested syntax and chains of rule references. Reuse the iterative drain at `packages/cddl-serde/src/schema.rs:575` for every owner of a syntax tree, whose derived clone and ordinary drop also recurse.|
|`packages/document/src/internal/budget.rs:16`, `packages/document/src/internal/budget.rs:48`, `packages/document/src/internal/limits.rs:20`|Extend the existing allocation ledger and remove phase-private root limits. Retain the distinction among representation, limit, reservation and allocation causes, but translate them to the new honest public classifications.|
|`packages/document/src/binding.rs:213`, `packages/document/src/binding.rs:304`, `packages/document/src/binding.rs:318`|Replace predicate-local work/depth counters and recursive scopes with permits and explicit frames. Preserve the same prepared constraint on reading and construction.|
|`packages/document/src/evaluation/mod.rs:242`, `packages/document/src/evaluation/mod.rs:1327`, `packages/document/src/evaluation/prepared.rs:26`|Remove the depth-256 non-match guard and depth-16 reference/pattern-follow guards on converted supported paths. Depth/resource inability must not be a false membership verdict. Nonproductive cycles retain their distinct definition check.|
|`packages/document/src/evaluation/borrowed.rs:66`, `packages/document/src/evaluation/borrowed.rs:79`|Reuse borrowed workspace and located failures; replace finite pre-reservation as the only model with charged growth and exact counts. Borrowing does not excuse repeated cursor scans or diagnostics.|
|`packages/document/src/evaluation/regexp.rs:109`, `packages/document/src/evaluation/regexp.rs:157`|Replace the fixed 100,000-operation budget and opaque bounded result with an admitted counted adapter. Compilation also needs accounting and iterative/dependency evidence. The wrapper alone cannot settle its dependency's internal behavior.|
|`packages/document/src/name.rs:28`, `packages/document/src/publication/storage/stream_seal.rs:533`|Reuse recipe identification and fresh state, but admit the actual start/write/finish schedule and workspace. Count every emission/read-back pass; no zero-cost recipe declaration is accepted merely because its trait compiles.|
|`packages/document/src/publication/storage.rs:174`, `packages/document/src/publication/storage.rs:185`, `packages/document/src/publication/storage.rs:445`, `packages/document/src/publication/storage.rs:749`|Reuse quote/permit/reservation and cleanup structure. Replace separate finite stream accounts with one account, remove overflow ceilings, and stop reserving unbacked declared maximum extents. Capacity is acquired only for content actually present/received.|
|`packages/document/src/binding.rs:240`, `packages/document/src/publication.rs:97`, `packages/document/src/publication.rs:808`, `packages/document/src/publication.rs:869`|Replace fresh allocation ledgers whose limit is the maximum machine integer with the operation's own account. The surrogate is neither unbounded nor cumulative.|
|`packages/cddl-serde/src/lex.rs:368`|Widen source locations. The present 32-bit range refuses longer source as a syntax error, which is a size limit under another name.|
|`packages/cddl-serde/src/ast.rs:51`, `packages/document/src/evaluation/mod.rs:1339`, `packages/document/src/evaluation/mod.rs:1340`|Read contract numbers as exact magnitudes. An unrepresentable occurrence minimum currently becomes zero and an unrepresentable maximum becomes `u64::MAX`, which weakens the contract silently.|
|`packages/envelope/src/label.rs:28`|Keep the 255-byte label bound as a rule of the existing envelope only. The declaring forms' label grammar has no length bound, so their reader does not inherit it.|
|`adr/010-interchange-design.md:193`, `adr/010-interchange-design.md:1257`|Their narrower accounting and observation/allocation exclusions are historical scopes, not grounds for excluding new library-owned work. Their scoped text stays; a converted route meets (`rule:execution:counted-library-work`) only through this account, not through those exclusions.|

**Implementation remark (Account conversion)** · `impl:execution:account-conversion-order` The account conversion first introduces the common count/selection/permit/latch types and the fixed schedule, then converts primitive account boundaries: codec, allocation ledger, predicate work and storage holds. These can be reviewable subchanges with consumers still using explicitly documented old routes; no unbounded-ready notice is sent for a route that retains a hidden finite guard. Start default selection only at public roots, and identify all translated old failures before changing their classifications. Charge trace tests use the same public schedule data, not copies of implementation arithmetic as their expected values (`rule:execution:counted-library-work`), (`rule:practice:development-order`).

**Implementation remark (Extent conversion)** · `impl:cbor:extent-conversion-order` The extent conversion establishes extent-backed allocation and iterative traversal, first in the shared CBOR walk, then CDDL preparation/evaluation and external-prefix paths as their facilities land. Convert owned/borrowed diagnostics and cleanup with the productive path, not afterward. Remove a depth guard last on its path: the parser's guard also keeps resolution, operator walks, preparation, evaluation, printing, cloning and disposal of the syntax tree shallow, so it stays until each of those is iterative. Hash/storage/regex/predicate adapters each need their admission evidence before that facility is announced ready. The extent conversion supplies the exact extent-comparison primitive; the later descriptor work supplies the grammar interpretations using it. A missing semantic feature can remain explicitly unsupported; a supported input cannot be refused under an invented size threshold disguised as unsupported (`rule:cbor:selected-root-evaluation`), (`rule:practice:development-order`).

**Caveat (Resolver readiness)** · `cav:execution:account-resolver-readiness` Resolver-call accounting is supplied now as a small permit boundary and recording control, even though the full library-owned execution/retrieval pipeline is later work. That pipeline must use it before issuing calls and must account its library work before claiming readiness. The current GraphQL parser route and optional engine exposure are not evidence that every future execution path is already counted. This design makes no source-side server or consumer change (`rule:execution:counted-library-work`).

**Decision (Publication dependencies)** · `dec:execution:account-design-prerequisites` The accounting record belongs with execution design under the landed allowance rules, and values/composition cite its shared primitives. The adopted basis and wire forms are at `110babf51645ad03ab200ffdb35acf4560b4ebb1`; the mechanism design set and first guide still require their own completion record before dependent implementation. Add the accounting/exhaustion identifiers to the existing wire index without changing its other meanings; the exhaustion carrier is not inserted into an existing finding class (`rule:execution:distinct-exhaustion-error`). Open adapter and report-integration boundaries remain explicit; a cap-free facility is announced only at its public revision with its supported entry, feature and adapter paths (`rule:practice:development-order`), (`rule:practice:completion-record`), (`rule:compatibility:pre-stable-coordination`). The foundation facility order and notice boundaries are fixed in (`tab:transport:foundation-production-dependencies`) and (`dec:transport:foundation-readiness-notices`).

## Focused evidence · `sec:execution:account-focused-evidence`

**Signature (Concrete recorder payloads)** · `sig:execution:account-recorder-interface` The existing `pn_cbor_serde::test_support` owns the following payloads and uses the event and plan vocabulary from (`def:testing:design-events`) and (`def:testing:design-allocation-plan`). `Snapshot` is an owned, fallibly copied observation; `None` allowance means defaults, not unbounded. It retains the original selection even after failure and close; `closed` means the context ended, not that every hold settled successfully. A shared safe `Rc<RefCell<_>>` store contains preallocated events and prepared snapshot state; neither the probe nor an event snapshot lends into that interior store. Event overflow or a failed observation copy returns setup failure and cannot pass as a complete trace. `counter-growth`, `value-reserve`, `extent-stack` and `transfer-buffer` are the codec's allocation points, with owner `pn-cbor-serde` and operation supplied by the actual boundary. No shared-support dependency or second production account is introduced (`sig:testing:design-account`), (`dec:testing:design-recorder-storage`), (`verif:execution:account-focused-controls`).

**Decision (Caller-owned allocation sites)** · `dec:execution:account-external-sites` The existing account recorder exposes a public, test-support-only site-scoped route for an upper package's allocation admission and host request. The caller supplies its owner, operation and point using the codec support module's site vocabulary; the same actual account performs admission, and its permit must start before the selected host-request fault can fire. Admission refusal records no started request; a fault after start keeps the request charge and the resource's prior closing authority. Scope and ordinal are local to the attached probe and scenario, and the scope restores the preceding hook on every exit. The accounting guide fixes the callable binding to the existing recorder; package-local support converts its own site fields at this boundary. This extends the account's allocation hook rather than exporting a second meter or making product code depend on test support. It permits document allocations to use the same fault plan without moving their ownership into the codec (`def:testing:design-events`), (`def:testing:design-allocation-plan`), (`cav:testing:design-observation`), (`sig:execution:account-recorder-interface`).

**Listing (Recorder payload declarations)** · `listing:execution:account-recorder-types`

```rust
// pn_cbor_serde::test_support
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

**Verification (Concrete account controls)** · `verif:execution:account-concrete-controls` Exercise two admitted but unstarted structural permits and observe 1,024 W spent, no productive action and no refunded administration; starting one retains its own four-W base charge. Retain the single-event 516-W vector. Refuse `from_u64(u64::MAX)` work against an initial zero allowance without allocating while retaining the full attempted charge beyond 64 bits. Refuse after widening with an allocation trap at the refusal boundary, retain exact limit/attempt/refusal counters, return the same failure class on repeated zero-delta calls, settle prepaid close and compare refusal-time and final usage separately. Fail closing and reporting after productive exhaustion and verify that each returned stop selects its own cause while the original exhaustion remains unchanged. Force a snapshot-copy failure and verify the original latch is still observable. Verify local capabilities fail Send/Sync consumers for the intended reason and no RefCell borrow crosses host callbacks. Read event snapshots before and after new records and after context close, showing earlier snapshots remain unchanged; full/failed traces remain setup failures. For extents, compile an external `pn-document` consumer of the public seam and check prefix truncation/nonminimal/unsupported results at the grammar owner, with numerical backing comparison at the codec. These controls supply evidence for the concrete contracts; they are not reported as passing here (`dec:execution:account-admission-spend`), (`dec:execution:account-wide-failure-storage`), (`dec:cbor:account-extent-seam`), (`verif:execution:account-focused-controls`).

**Verification (Existing harness)** · `verif:execution:account-focused-controls` Use the existing codec, document, syntax and storage harnesses. Test adapters record calls and allocation requests; they are controls in those harnesses, not a second production meter. Keep assertions of adopted properties linked to the applicable invariant routes when implemented. No build or test verdict is asserted here (`rule:execution:counted-library-work`), (`rule:cbor:selected-root-evaluation`). The common account change extends the existing `pn-cbor-serde::test_support` recorder with account snapshots, primitive traces and scoped allocation-failure probes; it supplies initial package-local controls under the current entry without depending back on shared testing crates. Later shared support consumes this account-owned seam; it does not own another account or replace syntax-provider qualification (`impl:execution:account-conversion-order`), (`sig:execution:account-selection-interface`).

**Table (Account and extent controls)** · `tab:execution:account-focused-controls` The following display gives the account and extent controls fixed by this design.

|Change|Focused evidence|What it establishes and does not establish|
|------|----------------|------------------------------------------|
|1a: selection and schedule|Absent/default, explicit bounded zero, exact charge, one short and unbounded over the same short primitive trace. Include the 516 W structural-event vector and a widening-boundary trace independently calculated from the formula.|No absence/unbounded confusion; identical charge rules under both modes. It does not calibrate CPU time.|
|1a: exact counters|Inject a small test limb capacity so normal additions, held reservations and multiplication widen; compare exact expected integers. Inject failure at the growth allocation.|No wrap, saturation or fabricated exhaustion under unbounded operation; host failure retains its contract. It does not require enormous physical allocations.|
|1a: one account and latch|Two nested phases each individually below a ceiling but together above it; then a zero-delta request after refusal. A recording resolver proves no invocation after refusal and one count for a started failed call.|No suboperation reset or zero-charge escape. It does not stop work already inside a resolver.|
|1a: adapter and closing|With ample caller credit, an adapter asks beyond its declared permit; separately make the caller genuinely too small. Reserve an abort, exhaust productive work, and observe only prepaid cleanup.|Understatement, caller exhaustion and cleanup remain distinct. It cannot detect arbitrary opaque code that bypasses the admitted boundary.|
|1a: carrier|Encode/decode one exhaustion object with counters above 64 bits; reject an unbounded-origin carrier, a leading-zero counter and an inconsistent failed-dimension equation. With no reporting permit, assert no automatic allocation.|Exact distinct wire meaning without a fifth reference outcome or an uncounted error encoder. It does not guarantee delivery.|
|1b: extents|The truncated `5a ff ff ff ff` string, nested claimed counts and a truncated external prefix, with a recording allocator. Give enough bounded work and explicit unbounded work, then separately stop before checking completes.|Completed unbacked checks are malformed before extent-sized reservation; earlier exhaustion remains exhaustion.|
|1b: real backing and host refusal|A content-backed object with an injected host reservation failure, including unbounded operation; a stream grows staging only with recorded received bytes.|Real host failure is neither malformed nor hidden allowance exhaustion. No fixed panic policy is imposed.|
|1b: iterative paths|One nested fixture beyond the old 128/256 guards, including preparation, owned/borrowed checks, failure formatting and cleanup, on a thread whose stack is too small for a recursive walk of that depth, under sufficient bounded and unbounded selections; a smaller explicit depth ceiling fails as exhaustion.|Those converted paths no longer depend on the old call-stack guards. Static inspection remains necessary for all reachable traversal paths and admitted dependencies.|

**Implementation remark (Entry placement)** · `impl:execution:account-entry-batteries` The existing codec feature tests are `ci/check.sh:319` and `ci/check.sh:321`; document declaration tests run at `ci/check.sh:341` and the selected release declaration test at `ci/check.sh:343`. Hash feature evidence is at `ci/check.sh:301`, and envelope integration at `ci/check.sh:349` and `ci/check.sh:351`. Add controls to their owning tests and existing batteries, with any new test target explicitly selected. Extensive random partitions, scheduler stress, full storage-failure matrices and performance tuning are later chapters selected when they expose a concrete product risk (`verif:execution:account-focused-controls`), (`rule:practice:development-order`). Keep these entry locators until the successor selections are accepted. The shared testing concept's record-migration proposal assigns their replacement to the accounting owner: codec/document/hash/envelope Cargo selections with the applicable support features, and a local allowance arithmetic/indexing lint scope. Policy and tool acceptance remain with their named owners under (`def:practice:acceptance-roles`); neither the final concept nor this design establishes successor evidence, and historical inspection identities remain unchanged (`cav:execution:accounting-inspection-evidence`).

## Remaining choices · `sec:execution:account-remaining-choices`

**Caveat (Account design limits)** · `cav:execution:account-readiness-boundaries` The account design leaves implementation evidence, the combined report placement and adapter admission open under (`open:execution:account-guide-evidence`), (`open:execution:exhaustion-report-carriage`) and (`open:execution:account-adapter-evidence`). A hidden quota or excluded library work would require a change to the adopted rules rather than an implementation convenience (`rule:execution:caller-allowance-and-fallback`), (`rule:execution:counted-library-work`).

**Open Question (Operation sequence evidence)** · `open:execution:account-operation-sequences` The accounting guide must supply each supported operation's primitive sequence, element layout and growth policy before charge-exact vectors beyond the specified structural event can freeze. Head and payload decoding, extent checks, value transfer and counter growth need those declarations. The concrete surface and admission charge point do not supply them by implication; the existing readiness and adapter evidence obligations remain separate (`cav:execution:account-algorithm-agreement`), (`open:execution:account-guide-evidence`), (`open:execution:account-adapter-evidence`).
