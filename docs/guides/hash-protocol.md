# Independent algorithm protocol · `guide:composition:hash-protocol`

## Identity and boundary · `sec:composition:hash-guide-boundary`

**Argument (Independent bytes)** · `arg:composition:hash-guide-boundary` This guide specifies the independent algorithm change in `pn-hash` and its caller-side admission wiring in `pn-document` against the package sources at `92944ce16fc6685d1c997dbb3d480d5dafb6d139`, which are unchanged at `eb441d267b2d21c3c3714518b5a44a129341c499`, where the designs and provider guides it consumes are read; it does not claim that either implementation has landed. An algorithm consumes an exact byte sequence and returns one fixed-length digest under its identifier. It cannot select a document reading, a name kind, a uniqueness flag or an allowance, because those belong to composition and admission (`dec:composition:naming-owners`), (`rule:composition:minimal-hashing-contract`), (`inv:architecture:hashing-is-a-minimal-deterministic-byte-contract`), (`def:practice:document-stages`).

**Observation (Existing route)** · `obs:composition:hash-guide-source` At the input commit, `pn_hash::Hasher::finish(&self) -> [u8; 32]` permits repeated results and `pn_document::NameRecipe`, declared in `packages/document/src/name.rs`, selects only 32-byte infallible states. `pn_hash::Blake3Hasher`, `DefaultHasher` and `StdHasher<H>` serve that limited route. They are source observations, not the new identifier-sized protocol (`obs:composition:naming-source`), (`dec:composition:naming-migration`).

## Interface contract · `sec:composition:hash-guide-interface`

**Signature (Public byte algorithm)** · `sig:composition:hash-guide-byte-algorithm` `pn_hash::{ByteAlgorithm, ByteHashState}` are public at the crate root with no feature gate. Neither trait has a lifetime or a `Send`, `Sync`, `Clone` or `Default` requirement; the only `Sized` bounds are the implicit ones on the associated types and the by-value receiver that consuming `finish` places on an implementing state. The implementation chooses its error and fixed digest storage; no library enum erases its failure. The following is the complete public signature, **settled** by the owning design's listing (`listing:composition:naming-byte-protocol`) under (`sig:composition:naming-byte-protocol`), and is provided here for the document hash adapter, document naming and outside algorithm implementors.

```rust
// pn_hash, all feature selections
pub trait ByteAlgorithm {
    type Digest: AsRef<[u8]>;
    type Error;
    type State: ByteHashState<Digest = Self::Digest, Error = Self::Error>;
    const ID: &'static str;
    const OUTPUT_LEN: usize;
    fn start() -> Result<Self::State, Self::Error>;
}
pub trait ByteHashState {
    type Digest: AsRef<[u8]>;
    type Error;
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
    fn finish(self) -> Result<Self::Digest, Self::Error>;
}
```

**Argument (State and failure ownership)** · `arg:composition:hash-guide-state` `start` returns a new independent state; an error returns no state. A successful `write` appends every supplied byte, including a zero-length slice which changes no digest input. A failed `write` leaves the state owned by its caller for closure or drop but gives no completed digest; the caller must not resume it as a valid complete reading. `finish` consumes its state on either outcome, so a failed finalization cannot be replayed and a successful result cannot be obtained twice from that state. `Drop` releases state resources according to the implementation's declared close admission; the traits themselves provide no explicit close, cancellation, rollback, account or resumption method (`dec:composition:naming-hash-state`), (`dec:composition:naming-hash-account`), (`dec:execution:account-cleanup-reservation`).

**Signature (Supplied ordinary BLAKE3)** · `sig:composition:hash-guide-blake3` Under `blake3`, `pn_hash::Blake3Algorithm` is a public zero-sized selection with its unit constructor, and `pn_hash::Blake3State` is a public state with private backend storage and no direct constructor. The only state constructor for the new route is `<Blake3Algorithm as ByteAlgorithm>::start`. Its digest is `[u8; 32]`, its error is `core::convert::Infallible`, and `ByteAlgorithm::ID` is `"io.github.siedelweber.pntransport.blake332"`; `OUTPUT_LEN` is 32. The result is the first 32 bytes of ordinary unkeyed BLAKE3 output, regardless of write partitioning. The existing `Blake3Hasher` and `DefaultHasher` exports retain their explicitly limited legacy semantics; they are not aliases for the new state. The design fixes the identifier, function and width, and leaves the concrete feature exports and error mapping to this guide, so the Rust names and declarations below are **settled** by this guide's acceptance (`def:composition:naming-algorithm`), (`dec:composition:naming-migration`), (`impl:composition:naming-algorithm-change`).

```rust
// pn_hash, cfg(feature = "blake3")
#[derive(Debug)]
pub struct Blake3Algorithm;
pub struct Blake3State { state: blake3::Hasher }
impl core::fmt::Debug for Blake3State {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.write_str("Blake3State")
    }
}
impl ByteAlgorithm for Blake3Algorithm {
    type Digest = [u8; 32];
    type Error = core::convert::Infallible;
    type State = Blake3State;
    const ID: &'static str = "io.github.siedelweber.pntransport.blake332";
    const OUTPUT_LEN: usize = 32;
    fn start() -> Result<Self::State, Self::Error> {
        Ok(Blake3State { state: blake3::Hasher::new() })
    }
}
impl ByteHashState for Blake3State {
    type Digest = [u8; 32];
    type Error = core::convert::Infallible;
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.state.update(bytes);
        Ok(())
    }
    fn finish(self) -> Result<Self::Digest, Self::Error> {
        Ok(*self.state.finalize().as_bytes())
    }
}
```

**Argument (Outside implementations)** · `arg:composition:hash-guide-outside` An outside algorithm implements both public traits with its own immutable ID, declared width, error and storage. `OUTPUT_LEN` describes a single digest, never the accepted aggregate input length. A returned `Digest` whose `as_ref().len()` differs from `OUTPUT_LEN` violates the supplier contract at the admitted caller boundary, even if its width matches a requested name. A state may be internally fallible or allocate; implementing the traits alone does not qualify its cost, closure or input domain for library naming (`req:practice:outside-hasher`), (`sig:adapters:custom-hash`), (`dec:composition:naming-hash-account`).

**Signature (Consumed account surface)** · `sig:composition:hash-guide-account-core` `pn_cbor_serde::account` is available under `any(feature = "serde", feature = "value")` and publicly re-exports `Count` from its private count module. The Accounting design fixes `Count`, `Allowance`, `Ceilings`, `begin`, the shared `&Context` capability receivers, `Permit`, `ClosingLease`, borrowed `Stop` and ten `FailureClass` spellings; `docs/guides/allowance-extents.md` renders them in its Interface contract. A hash session borrows the same account through start, write, finish and prepaid close, and returned operational causes travel as `Stop` rather than an owned failure copied after a latch. The account's `fail` retains the first cause; a later zero-delta admission starts nothing. This guide consumes only the methods shown below, with the remaining payload and capability declarations owned by the account guide (`dec:execution:account-concrete-interface`), (`dec:execution:account-shared-borrow`), (`listing:execution:account-capability-types`), (`listing:execution:account-error-types`), (`sig:execution:allowance-guide-capability-proposal`).

```rust
// pn_cbor_serde::account, cfg(any(feature = "serde", feature = "value"))
pub use crate::count::Count;
pub enum Allowance { Bounded(Ceilings), Unbounded }
pub struct Ceilings {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub depth: Count,
}
pub fn begin(allowance: Option<Allowance>) -> Context;
pub struct Context { /* private account state */ }
pub struct PrimitiveCost {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub proposed_depth: Count,
}
pub struct Counters {
    pub work: Count,
    pub resolver_calls: Count,
    pub allocation_request_bytes: Count,
    pub storage_reservation_bytes: Count,
    pub depth: Count,
}
pub struct Permit<'a> { /* private account loan and hold */ }
pub struct ClosingLease<'a> { /* private account loan and close hold */ }
pub struct Stop<'a> { /* borrowed first cause */ }
pub enum FailureClass {
    Exhausted, Malformed, Nonconforming, Unsupported, EvidenceUnavailable,
    AdapterContractViolation, HostResourceFailure, Source, Storage, Cancelled,
}
impl Context {
    pub fn fail(&self, cause: OperationFailure) -> Stop<'_>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'_>, Stop<'_>>;
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'_>, Stop<'_>>;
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
impl Stop<'_> {
    pub fn class(&self) -> FailureClass;
}
```

**Signature (Consumed test recorder)** · `sig:composition:hash-guide-recorder` The `docs/testing.md` Interface contract fixes these spellings under `pn_cbor_serde::test_support` with feature `test-support`, using the Accounting design's recorder payload. `AccountProbe` shares safe recording storage with the account; its owned snapshot and event copy can fail and remain observable after context close. Only `attach` takes `&mut Context`, as a setup receiver that stays exclusive during installation; productive hash calls borrow `&Context`. A probe creates no second balance, and a failed event copy is a `SetupFailure`, never an empty trace (`sig:testing:shared-account`), (`sig:execution:account-recorder-interface`), (`listing:execution:account-recorder-types`), (`dec:execution:account-shared-borrow`).

```rust
// pn_cbor_serde::test_support, cfg(feature = "test-support")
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
impl AccountProbe {
    pub fn attach(context: &mut crate::account::Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>;
    pub fn snapshot(&self) -> Result<Snapshot, SetupFailure>;
    pub fn events(&self) -> Result<Vec<Event>, SetupFailure>;
}
```

**Signature (Consumed admitted handle)** · `sig:composition:hash-guide-admitted-handle` The caller-side hash session belongs to `pn_document::adapters::hashing` in the admitted hash adapter guide, whose (`sig:adapters:hash-guide-session`) fixes its generic start, write, consuming finish and close contract. Its (`sig:adapters:hash-guide-erased`) renders the immutable erased admitted-algorithm handle of (`dec:adapters:hash-entry`) as the crate-local `AdmittedHashAlgorithm<'entry>`, built by `from_record` over one reviewed `HashAdmission`; its `start` borrows that entry and the shared account and owns one typed session, so a support table holds handles for differing state, error and digest types. This guide's `ByteAlgorithm` and `ByteHashState` supply the typed calls of the records behind those handles (`alg:composition:hash-guide-bridge`); no second bridge, registry, quote, width check or close operation is introduced here. The selected BLAKE3 record uses `Blake3Algorithm` and `Blake3State`, rather than the legacy `Blake3Hasher`, so one admitted identifier reaches one backend route. The supplied implementation's backend evidence remains a separate readiness condition (`dec:composition:naming-hash-account`), (`dec:adapters:hash-wrapper`), (`sig:composition:hash-guide-byte-algorithm`).

**Open Question (Document consumers)** · `open:composition:hash-guide-name-join` Document procedures consume the admitted erased handle from their `Support` table; the naming `CheckedSubject` reaches composition inside `NameMatched` with its acquisition occurrence. The result relationship and flag-directed `CompleteRetrieval` branches are fixed, so the hash protocol invents no competing checked-subject or candidate type (`dec:composition:naming-support`), (`dec:composition:naming-result-shape`), (`sig:composition:declared-names-declarations`), (`sig:composition:mechanisms-results`). Unresolved: concrete lifetime, cache and transfer evidence for complete subjects across naming and composition. Settles with (`open:composition:naming-integration`).

## Behavior and implementation · `sec:composition:hash-guide-implementation`

**Algorithm (Crate root)** · `alg:composition:hash-guide-root` Add the two traits and their documentation in `packages/hash/src/lib.rs`, including an `# Errors` section on `start`, `write` and `finish`, which the workspace's denied pedantic Clippy group requires of documented public functions returning `Result`; export `Blake3Algorithm` and `Blake3State` behind the existing `blake3` feature, and retain the existing `Hash`, `Hasher`, `Blake3Hasher`, `DefaultHasher` and `StdHasher` exports while their fixed-width callers remain. Do not make `pn-hash` depend on `pn-document`, CBOR, the account, a procedure registry or a naming feature. The bare build must compile an outside implementation of the traits without enabling a backend (`dec:composition:naming-owners`), (`dec:composition:naming-migration`).

**Algorithm (Backend state)** · `alg:composition:hash-guide-backend` In `packages/hash/src/backend.rs`, `Blake3Algorithm::start` constructs a fresh ordinary `blake3::Hasher`; `Blake3State::write` passes the exact slice to `update`, and consuming `finish` calls `finalize`, copies its 32-byte result into the associated array and drops the backend. Give both exported types source documentation and `Debug` implementations, with the state formatter exposing no backend contents, to meet the crate's warnings. The backend's `Infallible` mapping has no error or allocation branch in the wrapper itself. An empty write still reaches `update` when called, so caller-side dispatch admission cannot be bypassed by short-circuiting the state method. A new demand constructs a fresh state rather than cloning or resetting an old one (`def:composition:naming-algorithm`), (`dec:composition:naming-hash-state`), (`alg:adapters:blake3-write`).

**Algorithm (Legacy standard adapter)** · `alg:composition:hash-guide-standard` `packages/hash/src/std_adapter.rs` remains bound to `Hasher` and projects the first eight bytes of its legacy 32-byte result to `u64` in little-endian order. A `std::hash::Hasher` requires repeated non-consuming `finish(&self)`, so it cannot implement that interface by consuming `ByteHashState::finish(self)` without retaining a separate legacy state or caching an admitted result. Preserve the existing route and document its limited meaning instead of silently mapping a width-varying algorithm into `StdHasher` (`dec:composition:naming-migration`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Algorithm (Caller join)** · `alg:composition:hash-guide-bridge` The admitted hash adapter in `packages/document/src/adapters/hashing.rs` presents an implementation `A` of `ByteAlgorithm` behind its erased handle: `A::ID` and `A::OUTPUT_LEN` are the retained identifier and declared length, while `A::start`, `ByteHashState::write` and consuming `ByteHashState::finish` are the backend calls. The adapter owns identifier resolution, the selected cost edition, quotes, block splitting, returned-length check and prepaid close; a separate `hash_protocol.rs` module would duplicate those responsibilities (`dec:adapters:hash-entry`), (`sig:adapters:hash-guide-session`). It refuses unknown support before start, admits BLAKE3 writes in 1,024-byte logical blocks and retains a paid prefix without publishing a digest after interruption. A returned width other than the declaration is `AdapterContractViolation`, never a name check's `HashMismatch`; outside algorithms use their own admitted block and cost formula (`alg:adapters:hash-guide-start`), (`alg:adapters:hash-guide-write`), (`alg:adapters:hash-guide-finish`), (`sig:adapters:custom-hash`). This change lands after the admitted hash adapter and supplies the typed wiring that adapter cannot compile before the traits exist (`impl:composition:naming-algorithm-change`); the document package integration writer applies it in the adapter owner's files. In `hashing.rs`, `BLAKE3_EDITION_ONE` becomes `HashAdmission<pn_hash::Blake3State, [u8; 32], core::convert::Infallible>` whose calls are `<pn_hash::Blake3Algorithm as pn_hash::ByteAlgorithm>::start`, `<pn_hash::Blake3State as pn_hash::ByteHashState>::write` and `::finish`, a non-capturing `close` that drops the state, and the unchanged `failure` over the uninhabited error; its identifier, `cost_edition` 1, `output_len` 32, `HashCosts::Blake3EditionOne` and `blake3` gate are unchanged, and the legacy `Blake3Hasher` calls leave that record. In `packages/document/src/test_support/hash_admission.rs`, the supplied test algorithm of (`def:adapters:hash-guide-test-algorithm`) gains `ByteAlgorithm` and `ByteHashState` implementations that call its existing start, write and finish functions, so `outside_width` admits a record whose calls are those trait functions over the same state rather than a second implementation. A record's `failure` mapping stays its own, because a trait error carries no account class (`def:adapters:record`). The two document cases of (`tab:composition:hash-guide-cases`) join the adapter's inline test module. Each record reaches naming support through `AdmittedHashAlgorithm::from_record` as (`sig:adapters:hash-guide-erased`) renders it, consumed at (`sig:composition:hash-guide-admitted-handle`).

**Argument (Charge separation)** · `arg:composition:hash-guide-charge` For supplied BLAKE3, initialization admits 64 base W; each write admits 64 dispatch W plus 8 W per byte in logical blocks, including the dispatch for an empty write; finish admits `512 + 64 * ceil(log2(max(1, ceil(n / 1024))))` base W for exact total `n`. Add the common metering charge once to each primitive. Backend input reads covered by the formula are not charged again; acquisition, projection, copies, output transfer, allocation, quote arithmetic and cleanup have their own admissions. An outside algorithm instead requires its own identified cost edition and qualified formula, not a width-derived estimate. The account's exact `Count`, reservation and borrowed `Stop` declarations are fixed (`def:execution:account-blake3-formula`), (`alg:adapters:blake3-write`), (`alg:adapters:blake3-finish`), (`sig:adapters:custom-hash`). Unresolved: charge-exact operation sequences, element layout and growth policy beyond the stated hash formula. Settles with (`open:execution:account-operation-sequences`).

**Argument (Failure and lifetime)** · `arg:composition:hash-guide-failure` The hash state owns only algorithm work and any resources its implementation uses; the document session holds `&Context`, retained source and prepaid close authority. A refused quote calls no backend operation. A started backend call may fail and retains its spent charge; state and original input remain with their current owner until reserved closure. Exhaustion latches before further productive work, even for zero-byte writes, and no partial digest, name, matching finding or completed reading escapes. The supplied BLAKE3 implementation is synchronous; there is no poll or scheduler state. Explicit cancellation is checked only between admitted blocks under the adapter contract, and ordinary drop must use prepaid cleanup rather than a new admission (`dec:execution:account-shared-borrow`), (`rule:execution:no-calls-after-exhaustion`), (`dec:execution:account-cleanup-reservation`), (`cav:composition:naming-failure`).

## Trace and focused evidence · `sec:composition:hash-guide-evidence`

**Table (Assertions and controls)** · `tab:composition:hash-guide-trace` The local checks establish the protocol and its call boundary; they do not prove backend resource qualification or collision resistance (`rule:composition:hash-test-vectors`), (`cav:practice:mock-evidence`).

|Region|Ground and argument|Assertion and activation|Valid neighbour and broken control|
|------|-------------------|------------------------|----------------------------------|
|`packages/hash/src/backend.rs`|(`def:composition:naming-algorithm`); one ordinary function under one ID|The vector tests compare all 32 result bytes in debug and release.|A published empty-input vector matches; changing one expected octet fails.|
|`packages/hash/tests/protocol.rs`|(`dec:composition:naming-hash-state`); partitions do not change bytes|Compare whole, split, empty-write and fresh-state results through the traits: with `Blake3Algorithm` under `blake3`, and with the non-32-byte test algorithm of `outside_width` in an ungated case, so the bare Clippy selection compiles an outside implementation and the options test runs it.|Equal complete input matches; an omitted final byte fails.|
|`packages/document/src/adapters/hashing.rs` with the admitted session|(`dec:composition:naming-hash-account`); a supplier must deliver its declared width, and the session checks it|The erased entry passes `A::OUTPUT_LEN` unchanged as the declared length; the session's ordinary width comparison after the consuming finish refuses a mismatch as `AdapterContractViolation` in every profile, with no published digest.|The admitted non-32-byte result succeeds through the entry; a record declaring length 9 is refused.|
|`packages/document/src/adapters/hashing.rs` with the admitted session|(`alg:execution:account-before-action`); backend work follows admission|The supplied test algorithm's recorder observes start and write calls; unit tests selected by the gate and release native batteries assert none at a refused start or block.|A funded block calls once; one-short work allowance calls zero times for the refused block.|

**Table (Path to case)** · `tab:composition:hash-guide-cases` Expected BLAKE3 bytes come from the already retained independent source in `packages/hash/tests/ordinary_vectors.rs`, whose recipe uses byte `i mod 251` at position `i` and the first 32 output bytes of the upstream ordinary-mode vectors at source revision `282d06646f0f47d90091e3413d0be2ba5bee3b1e` (`verif:composition:naming-algorithm-vectors`). The existing `dual_hash_traits` and `chunks_and_finish` in `protocol.rs`, `ordinary_authors_vectors` in `ordinary_vectors.rs` and both cases in `packages/hash/tests/std_adapter.rs` are retained unchanged as controls of the limited legacy route. The document cases are inline unit tests in the admitted adapter's `hashing.rs`, because its erased entry and session are crate-internal; the document gate and release batteries select them through `--lib` (`impl:adapters:hash-guide-files`).

|Case and path|Exact input and expected identity|Support and assertion|Ownership or evidence limit|
|-------------|---------------------------------|---------------------|---------------------------|
|`ordinary_empty`, `packages/hash/tests/ordinary_vectors.rs`|Published length-0 row and its 32 expected bytes; no writes, then one empty write.|Direct `ByteAlgorithm` calls; both equal the row.|Fresh state per run; no account claim.|
|`ordinary_one`, same path|Published length-1 row; whole and one-byte partition.|Direct state; compare all bytes.|A wrong expected byte is the broken control.|
|`ordinary_chunk_edges`, same path|Published length-2048 and length-2049 rows; whole, 1024-byte splits and irregular splits.|Direct state; compare each with its independent row.|Partition agreement alone is secondary to independent bytes.|
|`outside_width`, `packages/hash/tests/protocol.rs` and the unit-test module of `packages/document/src/adapters/hashing.rs`|Test ID `org.example.test.fnv1a64`, output length 8: empty input → `cbf29ce484222325`, `a` → `af63dc4c8601ec8c`, `foobar` → `85944171f73967e8`. A neighbour record declares length 9 over the same calls.|In `protocol.rs`, a test-local implementation of the same FNV-1a definition, because `pn-hash` cannot depend on `pn-document`, compared with the shared fixture rows; in `hashing.rs`, the record built from the trait implementations of (`alg:composition:hash-guide-bridge`), whose width check rejects the neighbour as `AdapterContractViolation`.|The test algorithm proves generic storage and refusal, not production admission (`def:adapters:hash-guide-test-algorithm`).|
|`refused_block`, the unit-test module of `packages/document/src/adapters/hashing.rs`|1,025-byte input with allowance one W short of the next admitted logical block.|Account probe and the test algorithm's call recorder, through the trait-built record of `outside_width`, which separates this case from the adapter's own direct-record block refusal; refused block has no backend call, no finish and no digest.|The paid prefix and close authority remain retained; the probe does not qualify an external backend.|

**Verification (Selections)** · `verif:composition:hash-guide-selections` On a tree containing the code and its accepted providers, select from the repository root `cargo clippy -p pn-hash --all-targets --no-default-features --no-deps --offline --locked --profile gate -- -D warnings`, repeat with `--features blake3` and `--features std-adapter`, and run `cargo test -p pn-hash --no-default-features --features blake3,std-adapter --offline --locked --profile gate`. Select `cargo clippy -p pn-document --all-targets --no-default-features --features hash-protocol --no-deps --offline --locked --profile gate -- -D warnings`, repeat with `--features naming` and with `--features blake3`, and run `cargo +nightly test -p pn-document --no-default-features --features hash-protocol,test-support --lib --offline --locked --profile gate` and its `--release` counterpart for the generic and supplied test algorithm. The BLAKE3 admission additionally requires `cargo +nightly test -p pn-document --no-default-features --features blake3,test-support --lib --offline --locked --profile gate` and its `--release` counterpart after the explicit document feature and backend evidence exist. Retain the current entry's document native and doctest selections; the verification integrator adds the BLAKE3 selections to the applicable entry when the code lands. The fixture and inline controls are requirements for that code, not results from this guide-only tree (`dec:composition:naming-blake3-feature`), (`verif:adapters:hash-guide-checks`), (`verif:composition:naming-entry`), (`rule:practice:documentation-verification`).

**Open Question (Backend evidence)** · `open:composition:hash-guide-backend` BLAKE3 1.8.8 is the observed selected backend, but its wrapper and lock alone do not prove allocation behavior, close cost or an unbounded aggregate-input domain. A hidden input maximum or unadmitted backend allocation requires a design decision, not a local fallback (`dec:adapters:blake3-evidence`), (`rule:execution:caller-allowance-and-fallback`). Unresolved: the supplied BLAKE3 backend's source, allocation, close and input-domain qualification. Settles with (`open:adapters:backend-qualification`) and (`open:execution:account-adapter-evidence`).

## Integration requests · `sec:composition:hash-guide-integration`

**Requirement (Hash package integrator)** · `req:composition:hash-guide-package` In `packages/hash/src/lib.rs`, add the two public traits and the two `#[cfg(feature = "blake3")]` exports shown in (`sec:composition:hash-guide-interface`). Keep `Hash`, `Hasher`, `Blake3Hasher`, `DefaultHasher` and `StdHasher` available for limited legacy callers. In `packages/hash/Cargo.toml`, replace the description's fixed-width claim with “Independent byte hashing protocol and optional adapters”; retain `default = []`, `blake3 = ["dep:blake3"]` and `std-adapter = []`, with no new normal dependency. Add the fixture crate as a development dependency only when the shared non-32-byte record of (`req:composition:hash-guide-fixture`) exists, so the root lock changes by that development edge alone. In `packages/hash/README.md`, revise the existing ``def:hash:protocol`` paragraph rather than minting a second definition, and document the ID, ordinary mode, 32-byte convention, feature selection, bare outside implementation and distinct legacy route. Extend existing `packages/hash/tests/protocol.rs` and `ordinary_vectors.rs`; do not add a duplicate protocol target (`dec:composition:naming-owners`), (`impl:composition:naming-algorithm-change`), (`dec:testing:shared-features`).

**Requirement (Document package integrator)** · `req:composition:hash-guide-document` The admitted hash adapter owns `packages/document/src/adapters/hashing.rs`, its erased entry, session and inline controls; this guide adds no separate `hash_protocol.rs` module (`dec:adapters:hash-entry`), (`impl:adapters:hash-guide-files`). In `packages/document/Cargo.toml`, keep `hash-protocol = ["dep:pn-hash"]` and `naming = ["hash-protocol"]`, the lists pinned by `packages/interchange/tests/public.rs`, and add the explicit non-default `blake3 = ["hash-protocol", "pn-hash/blake3"]`. The admitted hash adapter change owns that manifest edit and gates its BLAKE3 record on `blake3`; a caller selecting supplied BLAKE3 naming enables both `naming` and `blake3`. That record first lands over the legacy `Blake3Hasher`; this change then rewires it to `Blake3Algorithm` and `Blake3State` and adds the test algorithm's trait implementations as (`alg:composition:hash-guide-bridge`) states, edits the document package integration writer applies in `src/adapters/hashing.rs` and `src/test_support/hash_admission.rs`. This change edits no hash call site in `packages/document/src/name.rs`, `src/publication.rs` or `src/publication/storage/stream_seal.rs`: legacy exports remain, while procedure and reference migration belongs to (`impl:composition:naming-procedure-change`) and the admitted hash adapter's own integration. The document package integration writer applies shared manifest and module-root edits without creating a second account or hash protocol (`dec:composition:naming-blake3-feature`), (`impl:adapters:production`), (`dec:composition:naming-migration`).

**Requirement (Repository and testing integrators)** · `req:composition:hash-guide-shared` The verification integrator retains the current `ci/check.sh` hash and document selections and adds the BLAKE3-selecting document unit-test commands of (`verif:composition:hash-guide-selections`) when the admitted adapter code exists; the accepted successor entry carries the same evidence selection. The `docs/testing.md` index integrator updates the existing `packages/hash/tests/protocol.rs` and `ordinary_vectors.rs` rows and records the adapter-owned inline unit tests in `packages/document/src/adapters/hashing.rs`, with the case IDs in (`tab:composition:hash-guide-cases`), in the implementation commit, not at guide publication. The status and root README integrator records this guide's acceptance and, later, code landing by distinct commit IDs and labels, and does not describe the guide as runnable code. With the code it changes the root README's `pn-hash` package row to the manifest's new description and records the risk-backed entry of (`cav:composition:hash-guide-backlog`) in the completion record or its linked backlog (`rule:testing:test-file-index`), (`rule:practice:completion-record`), (`gate:practice:commit-publication`).

**Requirement (Fixture maintainer)** · `req:composition:hash-guide-fixture` Preserve the existing independently sourced BLAKE3 expected bytes in `packages/hash/tests/ordinary_vectors.rs`. The non-32-byte test hasher's shared literal rows use ID `org.example.test.fnv1a64`, output length 8, and inputs/expected bytes empty/`cbf29ce484222325`, `a`/`af63dc4c8601ec8c`, and `foobar`/`85944171f73967e8`. Put those three `Vector` rows with `Expected::Bytes` in `testing/fixtures/src/names.rs` and export them through the accepted `names::vectors()` when the code lands; the fixture crate gains no module. The test implementation and its cost admission stay in `packages/document/src/test_support/hash_admission.rs` with the adapter owner, and only the literal rows enter the data-only fixture crate (`def:adapters:hash-guide-test-algorithm`), (`def:testing:shared-vector`), (`alg:testing:shared-fixtures`), (`rule:testing:independent-expectations`).

## Compatibility, conditions and examination · `sec:composition:hash-guide-examination`

**Argument (Compatibility and consumers)** · `arg:composition:hash-guide-compatibility` Existing `Hasher` and `StdHasher` users continue to receive their old 32-byte and `u64` projections. The new ID fixes ordinary unkeyed BLAKE3 and its first 32 bytes; changing mode, width or output convention requires a different ID. `pn-document` hash admission, document naming procedures and outside implementors consume the new traits. Inside the workspace, `pn-envelope` selects `pn-hash/blake3` and its declaration tests use `Blake3Hasher`, and `packages/interchange/tests/public.rs` asserts the document package's feature lists; both keep their present meaning because the legacy exports and those feature lists are retained. Public adapters must notify these callers of new imports, a consuming finish and explicit cost qualification before replacing a legacy route; a bare digest never acquires a procedure, flag or checked subject merely because its width matches (`inv:compatibility:each-library-identifier-keeps-one-meaning`), (`rule:practice:consumer-notice`), (`dec:composition:naming-migration`).

**Open Question (Provider joins)** · `open:composition:hash-guide-joins` The account capability, payload, borrowed `Stop`, shared receivers and recorder spellings are fixed by (`sec:execution:account-concrete-interface`) and rendered by (`sec:execution:allowance-guide-interface`) and (`sig:testing:shared-account`). The supplied non-32-byte algorithm and its literal vectors are fixed by (`def:adapters:hash-guide-test-algorithm`); the session contract is in (`sig:adapters:hash-guide-session`). The erased handle is rendered by (`sig:adapters:hash-guide-erased`) and consumed at (`sig:composition:hash-guide-admitted-handle`); the remaining naming evidence join is stated at (`open:composition:hash-guide-name-join`). Unresolved: each offered supplier's quote, allocation and close admission evidence. Settles with (`open:adapters:supplier-evidence`).

**Caveat (Further evidence)** · `cav:composition:hash-guide-backlog` Broad partition enumeration and sustained backend performance stress are deferred tests for the `pn-hash` independent algorithm change. The property at risk is partition independence of one digest under (`dec:composition:naming-hash-state`); the failure they could reveal is a partition-specific backend error or a throughput collapse. Present evidence is the four independently sourced vectors with whole, 1,024-byte, irregular and empty-write partitions, which bounds agreement to those lengths and partitions on the selected backend and says nothing of speed. They lie outside the focused floor because the protocol adds no partition logic of its own: the wrapper passes each slice unchanged to the backend. Their trigger is a backend revision, a partition disagreement or a performance claim; the hash package test owner then adds direct protocol tests over generated partitions against the same independent rows, or a measured performance study. Backend memory and input-domain qualification is a present acceptance condition at (`open:composition:hash-guide-backend`), not deferred testing (`def:testing:deferred-test`), (`cav:practice:mock-evidence`).

**Verification (Examination)** · `verif:composition:hash-guide-examination` Examine this guide under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`) against the Names and Adapters designs and the accepted provider guide revisions. Record its accepted commit and labels in the status entry separately from the later code commit, its selected tests and the whole-tree result. A change to the public traits or BLAKE3 meaning returns to the Names design owner and affected consumers; a document admission signature change returns to the Adapters and Accounting owners before a revised guide can claim a frozen join (`crit:practice:finished-set`), (`rule:practice:development-order`).
