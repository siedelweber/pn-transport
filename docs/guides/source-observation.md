# Accounted source and observation adapters · `guide:adapters:source-observation`

**Abstract (Source and observation boundary)** · `abst:adapters:source-observation-guide` This guide specifies the source and observation adapter change in `pn-document` designed by (`spec:adapters:accounted-dependencies`). Its input tree is `92944ce16fc6685d1c997dbb3d480d5dafb6d139`. It specifies code and controls to be built; implementation status belongs in (`tab:transport:implementation-gaps`). Source admission, observed delivery and their closing work borrow the common account without changing source meaning or silently turning a diagnostic failure into a completed semantic answer (`sig:adapters:source`), (`dec:adapters:observation`), (`def:practice:document-stages`).

## Interface contract · `sec:adapters:source-observation-interface`

**Decision (Contract status and feature boundary)** · `dec:adapters:source-observation-contract-status` The declarations in this section render the source and observation protocol that the Adapters design fixes (`sig:adapters:source`), (`alg:adapters:observe`), (`def:adapters:sink-failure`), as the guide stage of (`dec:transport:component-guide-boundary`) requires. The accepted contract is exactly: the `Source` trait with its associated `Error`, `IDENTIFIER` and `EDITION` and its `claim`, `begin`, `pull` and `close` signatures; `SourceDelivery`; the variant set of `SourceStep`; `SourceClaim`; the adapter-constructed, noncopyable `SourcePermit<'a>`, `OwnedChunk<'a>` and `ObservationPermit<'a>` types, without their methods; `Event`; `Delivery`; `DeliveryStatus`; `ObservationClaim`; and the `ObservationSink` trait with its associated `Error`, `IDENTIFIER` and `EDITION` and its `claim`, `append`, `flush` and `close` signatures. Every declaration that names the account's `Context` or `OperationFailure` is **unresolved** with the account join: the `SourcePermit`, `ObservationPermit` and `OwnedChunk` methods, `SourceStop`, `ObservationStop`, and the `SourceSession` and `Observe` methods. The typed sequence bridge is **unresolved** as stated with its listing. These declarations are the provider contract for code still to be built, not evidence that the modules exist at the input tree. `pn_document::adapters::source` and `pn_document::adapters::observation` are public under the package's existing default configuration; the typed sequence bridge remains usable without `naming`, while its publication caller remains under the existing `naming` selection. No `Send` or `Sync` promise is made for a session, permit, account or sink; a host adapter requiring such a promise waits for the account and execution owners' accepted contracts (`dec:adapters:owners`), (`cav:adapters:suspension`).

**Caveat (Consumed account boundary unresolved)** · `cav:adapters:source-observation-account-unresolved` The accepted core of [the account guide](allowance-extents.md#interface-contract--secexecutionallowance-guide-interface) at `92944ce16fc6685d1c997dbb3d480d5dafb6d139` fixes `pn_cbor_serde::account::{Allowance, Ceilings, begin}`, the public `pn_cbor_serde::account::Count` path, seven failure class spellings and recorder method spellings. The concrete `Context` shape, `Context::admit`, permit, closing lease, failure payloads and feature gate are proposed pending Accounting confirmation (`dec:execution:allowance-guide-contract-status`), (`open:execution:allowance-guide-api`). The `Context` and `OperationFailure` references below identify intended owners; every account-dependent method body and failure mapping is **unresolved** until those shapes are accepted. The adapter does not publish an alternative account or copied balance (`dec:execution:accounting-package-ownership`), (`dec:adapters:permit-ownership`).

**Signature (Source inputs and delivery)** · `sig:adapters:source-observation-source-guide` This public surface lives at `packages/document/src/adapters/source.rs`. `SourceSession::begin` takes the caller's source by value only after admitting its declared preparation and close requirements; on failed admission the `Err` returns that original source unchanged. `pull` borrows the session so a `Borrowed` slice cannot outlive that pull or coexist with the next mutable advancement. `OwnedChunk` takes explicit release responsibility, and `Pending` retains the session and its buffers; it does not spawn work. `End` is terminal only after an admitted final probe. Constructors for `SourceSession`, `SourcePermit` and `OwnedChunk` are private to the adapter; the source implementation constructs `SourceDelivery` values, which the wrapper validates before exposing `SourceStep` (`sig:adapters:source`), (`alg:adapters:source-pull`), (`alg:adapters:closing`).

**Listing (Source declarations)** · `listing:adapters:source-observation-source-declarations`

```rust
// pn_document::adapters::source; status of each item as stated in the contract status
pub struct SourceSession<'a, S: Source> { /* private source, account, close hold, state */ }
pub struct SourcePermit<'a> { /* private borrow of the common account and refusal latch */ }
pub struct OwnedChunk<'a> { /* private bytes and prepaid release responsibility */ }
pub enum SourceDelivery<'s> { Borrowed(&'s [u8]), Owned(Vec<u8>), Pending, End }
pub enum SourceStep<'s, 'a> { Borrowed(&'s [u8]), Owned(OwnedChunk<'a>), Pending, End }
// unresolved: account failure payload
pub enum SourceStop<E> {
    Operation(pn_cbor_serde::account::OperationFailure),
    Source(E),
}
pub struct SourceClaim {
    pub identifier: &'static str,
    pub edition: u32,
    pub max_transfer: usize,
    pub may_wait: bool,
    pub begin_work: pn_cbor_serde::account::Count,
    pub pull_work: pn_cbor_serde::account::Count,
    pub close_work: pn_cbor_serde::account::Count,
    pub retained_capacity: pn_cbor_serde::account::Count,
}
// unresolved: account permit join
impl SourcePermit<'_> {
    pub fn admit_work(&mut self, work: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
    pub fn request_allocation(&mut self, capacity: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
    pub fn reserve_storage(&mut self, capacity: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
    pub fn enlarge_close(&mut self, work: pn_cbor_serde::account::Count,
        capacity: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
}
pub trait Source: core::fmt::Debug {
    type Error: core::fmt::Debug;
    const IDENTIFIER: &'static str;
    const EDITION: u32;
    fn claim(&self, permit: &mut SourcePermit<'_>) -> Result<SourceClaim, Self::Error>;
    fn begin(&mut self, permit: &mut SourcePermit<'_>) -> Result<(), Self::Error>;
    fn pull<'s>(&'s mut self, permit: &mut SourcePermit<'_>) -> Result<SourceDelivery<'s>, Self::Error>;
    fn close(&mut self, permit: &mut SourcePermit<'_>) -> Result<(), Self::Error>;
}
// unresolved: account context and failure join
impl<'a, S: Source> SourceSession<'a, S> {
    pub fn begin(source: S, account: &'a pn_cbor_serde::account::Context)
        -> Result<Self, (S, SourceStop<S::Error>)>;
    pub fn pull<'s>(&'s mut self) -> Result<SourceStep<'s, 'a>, SourceStop<S::Error>>;
    pub fn close(self) -> Result<S, (S, SourceStop<S::Error>)>;
}
// unresolved: account closing lease join
impl OwnedChunk<'_> {
    pub fn bytes(&self) -> &[u8];
    pub fn release(self) -> Result<(), pn_cbor_serde::account::OperationFailure>;
}
```

**Caveat (Source representation and failure ownership)** · `cav:adapters:source-observation-source-open` The source returns raw owned bytes, and the wrapper installs prepaid release responsibility in `OwnedChunk<'a>`; the closing lease that carries that responsibility belongs to the account and stays **unresolved** with it. A returned source error retains the source inside `SourceSession` for reserved close; a permit refusal takes precedence even if `Source::pull` ignores it and returns `Ok`, with the returned value retained only for paid disposal. The first stop is the one that `begin` or `pull` already returned, and the account latches it where it is an account failure. `close` returns the source on either outcome, and its `Err` carries the close outcome alone, which is the secondary failure whenever a stop preceded it; neither value replaces the other, and only their account payloads remain **unresolved**. Closing a session whose source last reported `Pending` needs the execution engine's settlement contract and stays **unresolved** with it (`dec:adapters:permit-ownership`), (`dec:adapters:failure`), (`alg:adapters:closing`), (`cav:adapters:suspension`).

**Argument (Claim evidence)** · `arg:adapters:source-observation-claims` `SourceClaim` and `ObservationClaim` declare quote inputs for an identified admitted implementation; neither value certifies itself. The wrapper resolves each fixed associated identifier and edition against the existing dependency admission declarations before calling `claim`, then admits the quote dispatch and supplier quote work under the appropriate permit. No accepted interface yet supplies the runtime lookup of a source or sink admission entry from those declarations; that lookup and its owner stay **unresolved** under (`open:adapters:source-observation-account-join`), and no adapter-local table substitutes for it. It checks the returned identity again before using the quote. The declaration must identify exact source and enabled backend and justify each fixed work and capacity field across successful, negative, error and close branches. A content-dependent branch uses `admit_work` before execution, and a retained-capacity increase uses `enlarge_close` before ownership changes. An implementation without that evidence is `EvidenceUnavailable` even under an unbounded caller account (`def:adapters:record`), (`dec:adapters:resolve`), (`alg:adapters:call`).

**Signature (Typed sequence bridge)** · `sig:adapters:source-observation-sequence-guide` The existing `pn_document::publication::storage::SequenceSource<N>` at this input tree exposes `fn next(&mut self, permit: &mut SourcePermit<'_>) -> Result<Option<[u8; N]>, Self::Error>` with a package-local high-water permit. The bridge below keeps that trait at its existing owner and replaces its permit with the adapter's `SourcePermit`. The existing `publication::storage::SourcePermit` and `SourceClaim` are removed rather than kept as second public types of the same names, and the existing crate-root and `publication` exports of `SourcePermit` and `SourceClaim` name the adapter types, so the source permit has one owner (`obs:adapters:source-seam`), (`dec:adapters:owners`). The publication driver's existing source admission supplies the begin of the design's lifecycle, `next` supplies its pulls and final probe, and the driver's stop cleanup supplies its close. A typed source whose own resources need fallible close implements `Source` instead, because the bridge gives it no close callback. The bridge is **unresolved** with the account join. `None` means end only at the declared final probe; a missing earlier word and an extra final word are shape failures owned by publication, not source exhaustion. No wrapper may synthesize `None` from `Pending` (`sig:composition:foundation-sealing-interface`), (`rule:composition:complete-streaming-sealing`), (`sig:adapters:source`).

**Listing (Sequence declaration)** · `listing:adapters:source-observation-sequence-declaration`

```rust
// pn_document::publication::storage; unresolved replacement with the account join
pub trait SequenceSource<const N: usize>: core::fmt::Debug {
    type Error: core::fmt::Debug;
    fn next(&mut self, permit: &mut pn_document::adapters::source::SourcePermit<'_>)
        -> Result<Option<[u8; N]>, Self::Error>;
}
```

**Signature (Observation selection and delivery)** · `sig:adapters:source-observation-observation-guide` The `packages/document/src/adapters/observation.rs` surface uses fixed event metadata and a previously available borrowed detail slice. `Observe::unobserved` constructs no event; `Observe::selected` admits the selected sink and its close responsibility before use. `emit` reports delivery separately from semantic completion. `append` receives the event itself, so the admitted sink performs any capture, formatting and collection under its claim and permit, and the wrapper defines no byte encoding of an event. A sink returning `Omitted` from `append` breaches its admitted contract, because omission is decided only by selection. `finish` returns the sink and delivery status, including undelivered queued events, and consumes the wrapper. The sink is borrowed only during an admitted append or flush; its implementation does not receive a reusable balance. Constructor authority for `ObservationPermit` and `Observe` is private to the adapter (`dec:adapters:observation`), (`alg:adapters:observe`), (`def:adapters:sink-failure`).

**Listing (Observation declarations)** · `listing:adapters:source-observation-observation-declarations`

```rust
// pn_document::adapters::observation; status of each item as stated in the contract status
pub struct ObservationPermit<'a> { /* private account scope and refusal latch */ }
pub struct Observe<'a, S: ObservationSink> { /* private selection, sink, hold, status */ }
pub struct Event<'a> {
    pub code: &'static str,
    pub phase: &'static str,
    pub detail: &'a [u8],
}
pub enum Delivery { Omitted, Delivered, Queued }
pub enum DeliveryStatus { Complete, Incomplete, Undelivered }
// unresolved: account failure payload
pub enum ObservationStop<E> {
    Operation(pn_cbor_serde::account::OperationFailure),
    Storage(E),
}
pub struct ObservationClaim {
    pub identifier: &'static str,
    pub edition: u32,
    pub append_work: pn_cbor_serde::account::Count,
    pub flush_work: pn_cbor_serde::account::Count,
    pub close_work: pn_cbor_serde::account::Count,
    pub retained_capacity: pn_cbor_serde::account::Count,
    pub may_queue: bool,
}
// unresolved: account permit join
impl ObservationPermit<'_> {
    pub fn admit_work(&mut self, work: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
    pub fn request_allocation(&mut self, capacity: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
    pub fn enlarge_close(&mut self, work: pn_cbor_serde::account::Count,
        capacity: pn_cbor_serde::account::Count)
        -> Result<(), pn_cbor_serde::account::OperationFailure>;
}
pub trait ObservationSink: core::fmt::Debug {
    type Error: core::fmt::Debug;
    const IDENTIFIER: &'static str;
    const EDITION: u32;
    fn claim(&self, permit: &mut ObservationPermit<'_>) -> Result<ObservationClaim, Self::Error>;
    fn append(&mut self, event: &Event<'_>, permit: &mut ObservationPermit<'_>) -> Result<Delivery, Self::Error>;
    fn flush(&mut self, permit: &mut ObservationPermit<'_>) -> Result<(), Self::Error>;
    fn close(&mut self, permit: &mut ObservationPermit<'_>) -> Result<(), Self::Error>;
}
// unresolved: account context and failure join
impl<'a, S: ObservationSink> Observe<'a, S> {
    pub fn unobserved(account: &'a pn_cbor_serde::account::Context) -> Self;
    pub fn selected(sink: S, account: &'a pn_cbor_serde::account::Context)
        -> Result<Self, (S, ObservationStop<S::Error>)>;
    pub fn emit(&mut self, event: Event<'_>) -> Result<Delivery, ObservationStop<S::Error>>;
    pub fn finish(self) -> Result<(Option<S>, DeliveryStatus), (Option<S>, DeliveryStatus, ObservationStop<S::Error>)>;
}
```

**Caveat (Observation carrier)** · `cav:adapters:source-observation-observation-open` `Delivery::Queued` means the sink admitted its owned copy, retained capacity and close or discard work before enqueueing, and the queue stays inside the sink until `flush` or `close`; for a selected sink, `Observe::finish` reports `Complete` only after a successful flush and `Undelivered` after a reserved discard. As for a source, the first stop is the one `emit` already returned, and `finish` carries its own close outcome separately as the secondary failure. Account failure payloads and the transfer of the closing reservation remain **unresolved** with Accounting. Returned append or flush failure maps to `StorageFailure`, allocation failure to `HostResourceFailure`, and admitted-contract breach to `AdapterContractViolation` after those account shapes are accepted; a raw `Storage(E)` cannot by itself express all three mappings (`def:adapters:sink-failure`), (`dec:adapters:meter-observation`).

**Definition (Known consumers)** · `def:adapters:source-observation-consumers` The source contract is consumed by `pn-document` publication's `SequenceSource` driver, streamed sealing and later sealed-storage adapters; an actual strong backing claim remains the sealed-storage design's obligation. The observation contract is consumed by `pn-document`'s own diagnostics and by the owner-local helpers in `pn-envelope` and `pn-interchange`, which already depend on `pn-document`, only after their package owners accept compatible dispatch. `pn-cbor-serde` lies beneath `pn-document` and cannot import this contract; where its converted `observe.rs` finds an admitted sink is **proposed** for the Adapters design in (`open:adapters:source-observation-account-join`). The execution engine consumes pending-source ownership and cancellation settlement through its own accepted scheduling interface; this guide does not define that interface (`cav:composition:foundation-strong-access-boundary`), (`cav:adapters:suspension`), (`assum:adapters:shared-interfaces`).

## Identity, behavior and files · `sec:adapters:source-observation-boundary`

**Observation (Existing seam)** · `obs:adapters:source-observation-existing` At the input tree, `packages/document/src/publication/storage.rs` has a noncopyable `SourcePermit`, `SequenceSource`, `SourceClaim` and `StreamLimits`; the permit charges machine-sized producer work and high-water scratch. `PrivateStage::pull_sequence` dispatches `next`, checks its independent refusal latch and calls cleanup on a stopped result. The package-local `observe.rs` helpers in `pn-cbor-serde`, `pn-envelope` and `pn-interchange` invoke tracing with arbitrary `Debug` arguments. These are source observations identifying conversion points, not proof of accounted source or subscriber behavior (`obs:adapters:source-seam`), (`dec:adapters:observation`).

**Decision (Exclusive implementation paths)** · `dec:adapters:source-observation-files` The change writes `packages/document/src/adapters/source.rs`, `packages/document/src/adapters/observation.rs`, `packages/document/tests/source_observation.rs` and, only if owner-local reusable recording support is needed, `packages/document/src/test_support/source_observation.rs`. It does not create another registry, storage engine, evaluator or observer service. Changes to package roots, the shared `packages/document/src/adapters/mod.rs` and `packages/document/src/test_support/mod.rs` parents, existing publication/storage code, observation helpers, manifests, common tests and shared documentation are integration requests below, each with one named writer (`dec:adapters:owners`), (`impl:adapters:production`), (`rule:testing:shared-file-owner`).

**Algorithm (Source session recipe)** · `alg:adapters:source-observation-source-recipe` Resolve the source identifier, edition, exact implementation and enabled features before `begin`; unsupported identity and missing admission evidence remain distinct. Validate the admitted maximum transfer against real buffer backing, compute preparation and closing holds, and only then call the producer. Each source action, namely the `claim` quote, `begin`, every `pull` including an empty or final probe, and `close`, admits the 32 W source adapter dispatch of (`tab:execution:account-primitive-charges`) together with its quoted work. On each pull, admit that dispatch, quoted producer work, allocation requests and any new closing hold before touching the source. Handing out an already borrowed slice does not charge a byte inspection; decoding, copying, traversal and later consumers do. Record delivered aggregate extent with exact `Count` arithmetic; a `usize` offset is permitted only within one checked actual slice. An empty chunk remains a delivered chunk, `Pending` retains owned buffers, and `End` requires its own admitted final probe (`dec:adapters:resolve`), (`alg:adapters:call`), (`alg:adapters:source-pull`), (`def:cbor:foundation-backed-extents`).

**Algorithm (Source stop and close)** · `alg:adapters:source-observation-source-close` Latch the first permit refusal independently of the source's return value; after it, no producer begin, pull, retry or semantic advancement starts. Preserve the source and existing close hold after a failed enlargement. A returned source failure preserves the exact delivered prefix and remains distinct from exhaustion, cancellation and contract violation. Close uses only prepaid authority, returns source ownership after settlement and records an admitted secondary failure separately. Ordinary drop may perform only bounded prepaid local release; a pending host call retains its buffers and explicit close continuation until settlement, so an asynchronous destructor is never assumed (`dec:adapters:failure`), (`alg:adapters:closing`), (`dec:adapters:source-host`).

**Algorithm (Observation recipe)** · `alg:adapters:source-observation-observation-recipe` Select the sink per operation. The unobserved route performs no event construction, but the selection test and any actual diagnostic computation are charged. For an observed event, admit the 4 W observation event and the 32 W adapter dispatch of each `append`, `flush` and `close` (`tab:execution:account-primitive-charges`), with the sink's quoted work, before executing them; the sink admits any content-dependent capture, formatting and collection through `admit_work`, and a queued copy through `request_allocation` and `enlarge_close`, before performing it. Keep event codes and phase static; do not invoke arbitrary `Debug`, advance lazy input or recurse into telemetry while metering telemetry. A synchronous append reports `Delivered` only after success; a queued append owns its admitted copy and closing responsibility. If an attempted event fails, preserve incomplete-observation status and its cause even when the semantic operation has already stopped. No automatic formatting, logging or flush occurs after exhaustion without a previously reserved terminal event (`dec:adapters:observation`), (`alg:adapters:observe`), (`dec:adapters:meter-observation`).

**Argument (Host and unbounded limits)** · `arg:adapters:source-observation-host` A host source admission names each request, represented transfer maximum, user-space preparation and completion, retries, buffers and cancellation settlement; kernel I/O time is outside logical work. Partial reads and retry probes keep their own charged events. An explicitly unbounded account still counts the same finite trace and can report source, storage, allocation or contract failures; it never synthesizes exhaustion from `StreamLimits`, a machine-sized counter or a source's advertised remaining length. This source protocol alone does not establish durable or strongly sealed backing (`dec:adapters:source-host`), (`rule:execution:caller-allowance-and-fallback`), (`cav:composition:foundation-strong-access-boundary`).

## Proof obligations and focused controls · `sec:adapters:source-observation-proof`

**Table (Trace and assertions)** · `tab:adapters:source-observation-trace` Each row identifies the implementation region, its reason and a control that must deliberately fail if the predicate is inverted. Each predicate is a control check active in every profile, not a debug assertion, so it carries no invariant label; a debug assertion added later cites the adopted invariant it tests (`rule:practice:assertion-labels`), (`verif:adapters:source-observation`).

|Region|Ground and argument|Assertion and broken neighbour|
|------|-------------------|------------------------------|
|`source.rs` admission and latch|(`dec:adapters:permit-ownership`): the producer's return cannot clear a refused account request.|At return from `pull`, compare the private first-refusal latch with the result before exposing `Borrowed`, `Owned` or `End`; an ignoring source must fail the success path.|
|`source.rs` extent and final probe|(`sig:adapters:source`), (`def:cbor:foundation-backed-extents`): a claim is not delivered backing.|Check the actual chunk length before advancing the exact position; an empty chunk followed by a missing final probe must fail completion.|
|`source.rs` close|(`alg:adapters:closing`): ownership needs a prepaid closing path.|Inspect that the close hold still covers retained state after a failed growth; a one-short hold must refuse growth before allocation.|
|`observation.rs` selection and delivery|(`alg:adapters:observe`): omission and attempted-but-undelivered observation have different evidence.|Inspect `Omitted`, `Complete` and `Undelivered` on coherent transitions; a sink that fails append must break a false delivered claim.|
|`observation.rs` exhausted path|(`dec:adapters:meter-observation`): metering cannot recursively emit or buy emergency work.|After a forced refusal, verify no new formatting or sink call; deliberately enabling either must fail the trace comparison.|

**Table (Path to case)** · `tab:adapters:source-observation-cases` The fixture identifiers here are requirements for owner-local literal cases, not assertions that files exist. The accepted shared recorder vocabulary is (`def:testing:shared-events`) and the account recorder spelling is (`sig:testing:shared-account`); its account-owned payloads remain unresolved as stated above (`cav:practice:mock-evidence`).

|Case and file|Input or vector ID; support and fault site|Expected boundary and evidence limit|
|-------------|------------------------------------------|------------------------------------|
|Two chunks and empty chunk; `packages/document/tests/source_observation.rs`|`source-two-chunks-empty-v1`; owner-local `Trace`, `AccountProbe`; `source.pull` ordinals 1–4|Two delivered chunks, one empty delivery and a separate paid final probe; a fake source proves the driver response, not actual host backing.|
|Source failure and ignored refusal; same file|`source-returned-error-v1`, `source-ignored-refusal-v1`; `AllocationPlan` or explicit one-short allowance at `source.pull` ordinal 2|Source failure stays distinct; ignored permit refusal latches, starts no next pull and leaves only reserved close.|
|Pending and cancellation; same file|`source-pending-cancel-v1`; owner-local trace `source.pending` then `source.close`|Buffers and source stay owned until settlement; a fake pending source does not prove kernel completion.|
|Observed and unobserved; same file|`observation-selected-v1`; trace `observation.event` and `observation.append`|No event on unobserved route; observed route pays event, capture and append separately.|
|Capacity, format and flush failure; same file|`observation-capacity-v1`, `observation-format-failure-v1`; allocation failure at `observation.grow` ordinal 1|No unadmitted growth; attempted delivery remains incomplete, queued discard is undelivered, and first operational failure remains primary.|
|Unbounded and opaque subscriber; same file|`source-unbounded-v1`, `observation-unqualified-subscriber-v1`; same finite trace under `Allowance::Unbounded`|No synthetic exhaustion; real returned failures persist; an unqualified global subscriber refuses selection rather than receiving arbitrary `Debug`.|
|Compiler boundaries; `compile_fail` doctests in `packages/document/src/adapters/source.rs` and `observation.rs`|Struct-literal construction of `SourcePermit` and `ObservationPermit` (`E0451`), `clone` of either permit (`E0599`), and a `Borrowed` slice used after the next `pull` (`E0499`)|The permits stay adapter-constructed and noncopyable, and a borrowed chunk cannot outlive its advancement; the existing `SourcePermit` doctests move with the type rather than being dropped.|

**Requirement (Retained source tests)** · `req:adapters:source-observation-retained-tests` The existing `publication/storage.rs` unit tests stay required evidence and are converted with the bridge by its writer: `source_permit_refusal_survives_ignored_result`, `sequence_pull_checked_work_and_order`, `sequence_pull_first_refusal_and_cancellation`, `sequence_pull_work_and_count_boundaries`, `source_claim_admission_exact_and_one_below` and `source_claim_overflow_and_cancellation` keep their outcomes under the common account, while the high-water assertions of `source_permit_latches_work_and_workspace` are superseded by cumulative allocation-request assertions with the same latch.

**Verification (Commands and limits)** · `verif:adapters:source-observation-guide` After code and the prerequisite interfaces land, the document package owner must run, from the repository root, `cargo +nightly test -p pn-document --features test-support --test source_observation --offline --locked --profile gate`, which also shows that the adapters need neither `naming` nor `derive`, and the publication controls through the document rows of (`tab:testing:shared-support-commands`), `cargo +nightly test -p pn-document --features derive,naming,test-support --offline --locked --profile gate`, under the current verification entry in its qualified environment. Run both again with `--release` in place of `--profile gate`, and compare default, explicit zero, exact sufficient, one-short and unbounded selections on the same trace. The shared `AccountProbe` and `AllocationPlan` expose admission, allocation request and close ordering; their mocked source and allocator paths do not qualify an opaque host source or sink. Independently inspect exact implementation source, feature closure, callback work, allocation and last-owner disposal before any readiness notice (`crit:adapters:readiness`), (`verif:adapters:source-observation`), (`cav:practice:mock-evidence`).

## Integration requests · `sec:adapters:source-observation-integration`

**Procedure (Document package integration)** · `alg:adapters:source-observation-document-request` The `pn-document` package integration writer is the single writer of every shared `pn-document` edit below. It adds `pub mod source;` and `pub mod observation;` to the shared `packages/document/src/adapters/mod.rs`, which the other adapter changes also extend, and declares that parent once in `packages/document/src/lib.rs` as `pub mod adapters;` without a feature gate, so these public children are reachable while each other child keeps its own visibility and gate. In `packages/document/src/publication/storage.rs` it removes the existing `SourcePermit` and `SourceClaim` definitions, points the `publication.rs` and crate-root exports of those names and of `SequenceSource` at the accepted types, and changes `PrivateStage::pull_sequence` to admit the 32 W dispatch and producer plan through the common account before `next`, inspect the independent refusal latch before the returned word, retain the first stop and reserve close before stage ownership. Replace high-water-only `SourcePermit::require_workspace` with full requested-capacity admission and retain live-capacity observation; widen aggregate source positions through the account `Count`. Change `packages/document/src/publication/storage/stream_seal.rs` through the same writer so its extra final probe and abort follow the accepted bridge, and convert the tests of (`req:adapters:source-observation-retained-tests`). In `packages/document/Cargo.toml` the writer adds the non-default `test-support` feature that the other adapter changes share, forwarding `pn-cbor-serde/test-support` through the existing dependency only if the document support leaf names codec support types, and declares the focused test target's fixture development dependency only when shared literals are actually used. When the support leaf exists, the writer declares `pub mod source_observation;` in the shared `packages/document/src/test_support/mod.rs`, which `src/lib.rs` declares under `#[cfg(feature = "test-support")]`. These edits wait for the unresolved account and source bindings (`obs:adapters:source-seam`), (`dec:adapters:owners`), (`dec:testing:shared-features`), (`rule:testing:shared-file-owner`).

**Procedure (Observation owner integration)** · `alg:adapters:source-observation-observe-request` The `pn-document` package integration writer replaces the `tracing` instrumentation that lies on accounted paths in `packages/document/src/publication.rs`, `src/evidence.rs`, `src/name.rs`, `src/publication/storage.rs` and `src/publication/storage/stream_seal.rs`, namely the `#[tracing::instrument]` attributes and the `tracing` span and event calls, with operation-selected `Observe::emit` calls carrying fixed code, phase and already available detail bytes; it removes direct formatting or `tracing` dispatch from those accounted paths and preserves fixed failure states when no terminal permit exists. The `pn-envelope` and `pn-interchange` package integration writers each replace their own `src/observe.rs::scope` and `Scope::finish` dispatch only for operations claiming the common account, using a local admitted sink wrapper over this observation contract. The `pn-cbor-serde` package integration writer converts its own `src/observe.rs` only after the placement in (`open:adapters:source-observation-account-join`) is decided. Unconverted paths remain expressly outside readiness rather than receiving a blanket claim. Each writer records exact source/features and subscriber admission before enabling it (`dec:adapters:observation`), (`dec:adapters:owners`), (`cav:execution:account-callback-boundary`).

**Procedure (Shared records and test index)** · `alg:adapters:source-observation-shared-request` The root and verification-entry integrator adds the accepted document `test-support` feature and `source_observation` target to entry selections only after the package code exists, using the current reader rules and measured entry contract; no root lock change is requested by this guide unless the package's accepted dependency set changes. The owner of `docs/testing.md` adds an index row for `packages/document/tests/source_observation.rs` with the six case families in (`tab:adapters:source-observation-cases`), selected feature and gate/release commands only in the code commit that creates the test. The status integrator records this guide's acceptance and later code evidence separately by commit ID under (`tab:transport:implementation-gaps`) and links the deferred entries of (`tab:adapters:source-observation-backlog`) from the completion record. The documentation integration writer adds `docs/guides/source-observation.md` to the entry's Markdown format selection when that selection covers the guides. No shared file is edited by this guide (`rule:testing:test-file-index`), (`rule:practice:development-order`).

## Compatibility, open conditions and examination · `sec:adapters:source-observation-open`

**Argument (Compatibility and consumer notice)** · `arg:adapters:source-observation-compatibility` The typed `SequenceSource` route retains its word and end meaning while changing permit accounting and failure propagation; callers must adapt to the accepted permit path and distinct account failure carrier, and the public `SourcePermit` and `SourceClaim` exports name the adapter types, whose methods and fields replace the existing ones. Source and observation adapters change no wire bytes or digest identity. An old tracing route is not an admitted observation sink, and an old machine-sized source ceiling is not an unbounded-mode failure. The package owners must compare each known consumer against the accepted signatures and publish any changed public import or error contract through the repository's consumer-notice rule (`rule:practice:consumer-notice`), (`dec:adapters:source-host`), (`dec:adapters:observation`).

**Open Question (Account and adapter joins)** · `open:adapters:source-observation-account-join` Accounting's design acceptance roles must settle `Context` feature availability, permit and closing-lease signatures, returned failure payloads, `Count` operations and recorder storage from (`open:execution:allowance-guide-api`); the declarations listed as unresolved in (`dec:adapters:source-observation-contract-status`) are then joined against that accepted revision. Two questions that the Adapters design leaves open are **proposed** for its acceptance roles. First, `pn-cbor-serde` cannot import `pn-document`, so converting its `observe.rs` needs a placement, for which the proposed design text is: “The observation sink contract used by converted helpers resides in `pn-cbor-serde` beside the account, and `pn-document` re-exports it at `pn_document::adapters::observation`.” Second, no accepted interface supplies the runtime lookup of a source or sink admission entry, for which the proposed design text is: “Source and sink admission entries are resolved at run time through the document's supplied-extension registry by identifier and edition, carrying the immutable admission identity of (`def:adapters:record`).” Until they are decided, the `pn-cbor-serde` conversion and the admission lookup stay **unresolved**. No builder substitutes a private account, an adapter-local admission table or a dropped failure to make the declarations compile (`dec:adapters:permit-ownership`), (`alg:adapters:closing`), (`def:adapters:record`).

**Open Question (Cross-facility readiness)** · `open:adapters:source-observation-readiness` The sealed-storage design owner must establish which actual backing supplies stable sealed access and bounded closing; the execution-engine design owner must settle pending-operation polling and cancellation transfer. The Adapters design acceptance roles must examine each concrete host source and observation sink's exact source, features, quote, callback closure, retained buffers, host failures and disposal before readiness. Fake source and collecting-sink controls show the wrapper's response only. No backend qualification or supplier admission is inferred from this guide or its tests (`open:adapters:supplier-evidence`), (`cav:adapters:suspension`), (`crit:adapters:readiness`).

**Table (Deferred tests)** · `tab:adapters:source-observation-backlog` Each row is a risk-backed entry beyond the focused floor, in the form of (`def:testing:deferred-test`); none replaces a case of (`tab:adapters:source-observation-cases`) (`rule:testing:focused-floor`).

|Owner and scenario|Rule at risk and concrete failure|Present evidence and its limit|Why deferred; trigger, owner and test form|
|------------------|---------------------------------|------------------------------|------------------------------------------|
|`pn-document` source adapter: varied chunk partitions of one byte sequence, mixing empty, one-byte, maximum-transfer, borrowed and owned chunks|(`sig:adapters:source`), (`def:cbor:foundation-backed-extents`): a partition-sensitive position or extent error, or a missed final probe after an empty chunk|Two-chunk, empty and final-probe cases and the borrow compile-fail case cover each designed transition once, not every partition|Each transition already has a focused case; trigger is a new admitted source supplier or a streaming workload expansion; `pn-document` package owner; property test over the fake source|
|`pn-document` source adapter with the execution engine: cancellation at each point between submissions of an admitted pending host source|(`cav:adapters:suspension`), (`dec:adapters:source-host`): buffers released before settlement, or a pull started after the stop|One controlled pending-then-close case with a fake source; no scheduler or kernel completion|The scheduling interface is not accepted; trigger is the execution engine's accepted pending-ownership interface; `pn-document` package owner with the execution-engine owner; controlled-schedule test|
|`pn-document` observation adapter: sustained append, flush and discard through one admitted queueing sink|(`alg:adapters:observe`), (`alg:adapters:allocation`): retained queue capacity outgrowing its admitted hold, or a release refunding cumulative requests|One capacity-growth case and one queued-discard case|No queueing sink is admitted yet; trigger is the first admitted queueing sink; `pn-document` package owner; retention test with the recording allocator|

**Caveat (Examination record)** · `cav:adapters:source-observation-examination` Independent examination of this guide belongs in the status record under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). A later code examination checks the accepted provider joins, implementation regions and focused controls on its actual tree. Guide acceptance, code acceptance and a readiness notice are separate records; this text claims none of those results for code that has yet to be built (`def:practice:document-stages`), (`dec:transport:foundation-readiness-notices`).
