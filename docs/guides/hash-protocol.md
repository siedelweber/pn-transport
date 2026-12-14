# Independent algorithm protocol · `guide:composition:hash-protocol`

## Identity and boundary · `sec:composition:hash-guide-boundary`

**Argument (Independent bytes)** · `arg:composition:hash-guide-boundary` This guide specifies the independent byte algorithm protocol in `pn-hash` and its admitted caller binding in `pn-document`. An algorithm consumes an exact byte sequence and returns one fixed-length digest under its identifier. Document reading, name kind, uniqueness and allowance selection belong to composition and admission. Implementation status is recorded separately from these declarations (`dec:composition:naming-owners`), (`rule:composition:minimal-hashing-contract`), (`inv:architecture:hashing-is-a-minimal-deterministic-byte-contract`), (`def:practice:document-stages`).

**Observation (Existing route)** · `obs:composition:hash-guide-source` The legacy `pn_hash::Hasher::finish(&self) -> [u8; 32]` permits repeated results, while `pn_document::NameRecipe` in `packages/document/src/name.rs` selects 32-byte infallible states. `pn_hash::Blake3Hasher`, `DefaultHasher` and `StdHasher<H>` serve that limited route. The public byte traits below have a consuming finish and algorithm-declared width (`obs:composition:naming-source`), (`dec:composition:naming-migration`).

## Interface contract · `sec:composition:hash-guide-interface`

**Signature (Public byte algorithm)** · `sig:composition:hash-guide-byte-algorithm` `pn_hash::{ByteAlgorithm, ByteHashState}` are public at the crate root with no feature gate. Neither trait has a lifetime or a `Send`, `Sync`, `Clone` or `Default` requirement; the only `Sized` bounds are the implicit ones on the associated types and the by-value receiver that consuming `finish` places on an implementing state. The implementation chooses its error and fixed digest storage; no library enum erases its failure. The following is the complete public signature, **frozen** by the owning design's listing (`listing:composition:naming-byte-protocol`) under (`sig:composition:naming-byte-protocol`), and is provided here for the document hash adapter, document naming and outside algorithm implementors.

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

**Signature (Supplied ordinary BLAKE3)** · `sig:composition:hash-guide-blake3` Under `blake3`, `pn_hash::Blake3Algorithm` is a public zero-sized selection with its unit constructor, and `pn_hash::Blake3State` is a public state with private backend storage and no direct constructor. The only state constructor for the new route is `<Blake3Algorithm as ByteAlgorithm>::start`. Its digest is `[u8; 32]`, its error is `core::convert::Infallible`, and `ByteAlgorithm::ID` is `"io.github.siedelweber.pntransport.blake332"`; `OUTPUT_LEN` is 32. The result is the first 32 bytes of ordinary unkeyed BLAKE3 output, regardless of write partitioning. The existing `Blake3Hasher` and `DefaultHasher` exports retain their explicitly limited legacy semantics; they are not aliases for the new state. The design fixes the identifier, function and width, and leaves the concrete feature exports and error mapping to this guide, so the Rust names and declarations below are **frozen** by this guide (`def:composition:naming-algorithm`), (`dec:composition:naming-migration`), (`impl:composition:naming-algorithm-change`).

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

**Signature (Consumed account surface)** · `sig:composition:hash-guide-account-core` `pn_cbor_serde::account` is available under `serde` or `value` and re-exports `Count`. The Accounting design fixes `Count`, `Allowance`, `Ceilings`, `begin`, `Context`, `Lane`, `Permit`, resource and atomic-workspace permits, closing leases, borrowed `Stop` and eleven `FailureClass` spellings, including `ActionEnded`; the account guide renders them. Every productive hash port takes `&Lane<'_>`: a serial root selects `LaneAccount::root` or `OwnedAccount::root_lane`, and nested or forked calls pass the selected lane. `Context` remains the serial substrate and setup and observation surface. A required failure retains the account-wide cause; a discardable physical failure follows the action-local classification and promotion conditions of (`dec:execution:account-started-failure`). The listing shows the consumed selected-lane methods. Unresolved: the action-local stop and account-only settlement capability for discardable hash work. Settles with (`open:execution:account-speculative-capability`). (`dec:execution:account-concrete-interface`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-shared-borrow`).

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
pub struct LaneAccount { /* private owned Context and root issuance state */ }
pub struct OwnedAccount { /* private fallible local shared owner; no public clone */ }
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
pub struct Lane<'a> { /* private account loan, lane identity and optional owned backing */ }
pub enum ReservationKind { Resident, Nonresident }
pub struct ReservationPermit<'a> { /* admitted request and close hold */ }
pub struct AtomicResource {
    pub kind: ReservationKind,
    pub capacity: Count,
    pub close: Counters,
    pub retained_result: bool,
}
pub struct AtomicPermit<'a> { /* call and roster hold */ }
pub struct AtomicWorkspace<'a> { /* backing state and close holds */ }
pub struct Stop<'a> { /* borrowed first cause */ }
pub enum FailureClass {
    Exhausted, Malformed, Nonconforming, Unsupported, EvidenceUnavailable,
    AdapterContractViolation, HostResourceFailure, Source, Storage, Cancelled, ActionEnded,
}
impl LaneAccount {
    pub fn new(context: Context) -> Self;
    pub fn root(&mut self) -> Option<Lane<'_>>;
}
impl OwnedAccount {
    pub fn root_lane(&mut self) -> Option<Lane<'_>>;
}
impl<'a> Lane<'a> {
    pub fn fail(&self, cause: OperationFailure) -> Stop<'a>;
    pub fn admit(&self, phase: &'static str, cost: PrimitiveCost) -> Result<Permit<'a>, Stop<'a>>;
    pub fn hold_close(&self, phase: &'static str, cost: Counters) -> Result<ClosingLease<'a>, Stop<'a>>;
    pub fn reserve_resource(&self, phase: &'static str, kind: ReservationKind, capacity: Count, cost: PrimitiveCost, close: Counters) -> Result<ReservationPermit<'a>, Stop<'a>>;
    pub fn admit_atomic(&self, phase: &'static str, call: PrimitiveCost, workspace: Vec<AtomicResource>) -> Result<AtomicPermit<'a>, Stop<'a>>;
}
impl<'a> Permit<'a> {
    pub fn start(self) -> Result<(), Stop<'a>>;
}
impl<'a> ClosingLease<'a> {
    pub fn enlarge(&mut self, cost: Counters) -> Result<(), Stop<'a>>;
    pub fn settle(&mut self, cost: PrimitiveCost) -> Result<(), Stop<'a>>;
    pub fn fail(&mut self, cause: OperationFailure) -> Stop<'a>;
    pub fn close(self) -> Result<(), Stop<'a>>;
    pub fn try_close(self) -> Result<(), Self>;
}
impl<'a> AtomicPermit<'a> {
    pub fn prepare(self) -> Result<AtomicWorkspace<'a>, Stop<'a>>;
}
impl Stop<'_> {
    pub fn class(&self) -> FailureClass;
}
```

**Signature (Consumed test recorder)** · `sig:composition:hash-guide-recorder` The `docs/testing.md` Interface contract fixes these spellings under `pn_cbor_serde::test_support` with feature `test-support`, using the Accounting design's recorder payload. `AccountProbe` shares safe recording storage with the account; its owned snapshot and event copy can fail after context close. Only `attach` takes `&mut Context`, as a setup receiver that stays exclusive during installation; productive hash calls borrow the selected `&Lane<'_>`. A probe creates no second balance, and a failed event copy is a `SetupFailure`, never an empty trace (`sig:testing:shared-account`), (`sig:execution:account-recorder-interface`), (`listing:execution:account-recorder-types`), (`dec:execution:account-shared-borrow`).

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

**Signature (Consumed admitted handle)** · `sig:composition:hash-guide-admitted-handle` The caller-side session belongs to public `pn_document::adapters::hashing`; (`sig:adapters:hash-guide-session`) fixes its start, logical write, consuming finish and close roles. Its immutable `AdmittedHashAlgorithm<'entry>` handle retains a validated declaration with identifier, width and cost admission, and the support table can hold different state, error and digest types. Every productive call takes the selected `&Lane<'_>`; a discardable judgment takes its declared child lane, with the concrete action-local binding unresolved at (`open:execution:account-speculative-capability`). `ByteAlgorithm` and `ByteHashState` supply typed calls behind the handle, while the adapter owns admission, full logical roster, result width and closing checkpoints. Under `hash-protocol`, a separate consumer crate constructs public `HashAdmission` carriers for its algorithm, invokes `admit_supplied` with its selected lane, then lends the validated handle to naming's public support constructor as one algorithm entry. The constructor checks declaration consistency and the admission trace without a built-in algorithm-list lookup or backend callbacks; an incomplete record returns `EvidenceUnavailable` before start. BLAKE3 uses `Blake3Algorithm` and `Blake3State` in its own record; its backend qualification remains separate (`dec:adapters:hash-entry`), (`sig:adapters:custom-hash`), (`sig:adapters:hash-guide-supplier`), (`dec:composition:naming-support`), (`dec:execution:account-shared-borrow`).

**Open Question (Document consumers)** · `open:composition:hash-guide-name-join` Document procedures consume the admitted erased handle from their `Support` table; the naming `CheckedSubject` reaches composition inside `NameMatched` with its acquisition occurrence. The result relationship and flag-directed `CompleteRetrieval` branches are fixed, so the hash protocol invents no competing checked-subject or candidate type (`dec:composition:naming-support`), (`dec:composition:naming-result-shape`), (`sig:composition:declared-names-declarations`), (`sig:composition:mechanisms-results`). Unresolved: concrete lifetime, cache and transfer evidence for complete subjects across naming and composition. Settles with (`open:composition:naming-integration`).

**Algorithm (Admitted support lookup)** · `alg:composition:hash-guide-support-trace` Naming's public fallible support constructor, `Support::prepare` of (`sig:composition:declared-names-declarations`), borrows immutable procedure declarations, admitted algorithm handles and profile entries with the selected lane. Preparation checks each sequence in declaration order and searches preceding entries for duplicate identifiers; resolution searches procedure, then its algorithm, then its required profile. Each search uses the common ordered linear lookup, with length-first exact-octet equality in admitted blocks of at most 1,024 positions. A physical index changes no candidate charge or serial refusal prefix. After the algorithm hit, the adapter checks the eight admission tags, selected semantic and cost identities, local `hash/start`, `hash/write`, `hash/finish`, `hash/quote`, `hash/close` keys in the required action order, and resource declarations without repeating the naming search. Preparation of each operation list checks allowed keys and strict unsigned-octet lexicographic order, proper prefixes first, without an edition comparison (`dec:composition:naming-support`), (`dec:composition:naming-logical-lookups`), (`dec:composition:naming-key-equality`), (`dec:execution:account-logical-lookup`), (`dec:adapters:admission-check`), (`alg:adapters:hash-guide-lookup-trace`).

## Behavior and implementation · `sec:composition:hash-guide-implementation`

**Algorithm (Crate root)** · `alg:composition:hash-guide-root` `packages/hash/src/lib.rs` holds the two byte traits, with `# Errors` documentation on their fallible public methods, and exports `Blake3Algorithm` and `Blake3State` only under `blake3`. `Hash`, `Hasher`, `Blake3Hasher`, `DefaultHasher` and `StdHasher` retain their limited legacy route. `pn-hash` has no dependency on `pn-document`, CBOR, the account, a procedure registry or naming; a bare build compiles an outside trait implementation without a backend (`dec:composition:naming-owners`), (`dec:composition:naming-migration`).

**Algorithm (Backend state)** · `alg:composition:hash-guide-backend` In `packages/hash/src/backend.rs`, `Blake3Algorithm::start` constructs a fresh ordinary `blake3::Hasher`; `Blake3State::write` passes the exact slice to `update`, and consuming `finish` calls `finalize`, copies its 32-byte result into the associated array and drops the backend. Give both exported types source documentation and `Debug` implementations, with the state formatter exposing no backend contents, to meet the crate's warnings. The backend's `Infallible` mapping has no error or allocation branch in the wrapper itself. An empty write still reaches `update` when called, so caller-side dispatch admission cannot be bypassed by short-circuiting the state method. A new demand constructs a fresh state rather than cloning or resetting an old one (`def:composition:naming-algorithm`), (`dec:composition:naming-hash-state`), (`alg:adapters:blake3-write`).

**Algorithm (Legacy standard adapter)** · `alg:composition:hash-guide-standard` `packages/hash/src/std_adapter.rs` remains bound to `Hasher` and projects the first eight bytes of its legacy 32-byte result to little-endian `u64`. `std::hash::Hasher` requires repeatable `finish(&self)`, so the consuming `ByteHashState::finish(self)` supplies no such result without a separate legacy state or admitted cache. The existing route keeps its limited meaning; `StdHasher` does not silently select an algorithm of another width (`dec:composition:naming-migration`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Algorithm (Caller join)** · `alg:composition:hash-guide-bridge` In `packages/document/src/adapters/hashing.rs`, an implementation `A: ByteAlgorithm` enters one immutable admitted record behind the erased handle. `A::ID` and `A::OUTPUT_LEN` supply semantic identity and width; `A::start`, state `write` and consuming state `finish` supply backend calls. The adapter owns naming-selected admission checks, quote, logical block boundaries, the whole resource roster, returned-width validation and closing checkpoints. Unknown support refuses before backend start; a curtailed write retains its paid prefix without a digest. A returned wrong width is `AdapterContractViolation`, not a naming `HashMismatch` (`alg:adapters:hash-guide-start`), (`alg:adapters:hash-guide-write`), (`alg:adapters:hash-guide-finish`). The BLAKE3 record is `BLAKE3_EDITION_ZERO: HashAdmission<pn_hash::Blake3State, [u8; 32], core::convert::Infallible>`, with `cost_edition` 0, `output_len` 32 and `HashCosts::Blake3EditionZero`; its calls use `Blake3Algorithm::start`, `Blake3State::write` and consuming `finish`, and its close drops state within the admitted finite release. The test algorithm implements both traits in `packages/document/src/test_support/hash_admission.rs`; its record uses those methods and its own error mapping. A consumer's typed record uses the same public carriers and fallible constructor under `hash-protocol`, without a BLAKE3 dependency or private trait implementation. Naming accepts its admitted handle in the borrowed algorithm sequence, so no additional bridge or algorithm table is introduced (`sig:composition:hash-guide-admitted-handle`), (`sig:adapters:hash-guide-supplier`), (`dec:adapters:hash-entry`), (`dec:adapters:hash-resources`), (`dec:transport:stable-identities`).

**Argument (Charge separation)** · `arg:composition:hash-guide-charge` BLAKE3 initialization admits 64 base W. Each requested logical write admits 64 dispatch W once and 8 W per octet in at-most-1,024-octet blocks; an explicit empty write admits dispatch once, while host fragments create no extra write. For exact admitted total `n`, finish admits `512 + 64 * ceil(log2(max(1, ceil(n / 1024))))` base W. Each primitive adds its common administration. The session reserves its 128-logical-byte wrapper, BLAKE3's 512-logical-byte state, `32 * (h + 1)` chaining-value array, `4 * w(n)` total counter, 128-logical-byte finish scratch and exactly `d` resident digest octets at the checkpoints of (`dec:adapters:hash-resources`). Growth requests full replacement capacities and copies prior logical entries through the common copy trace. Backend reads covered by the hash formula are not charged twice; independent acquisition, projection, transfer, quote, copy and close have their own admitted traces. An outside algorithm supplies its own selected cost identity and finite formula, never a width-derived estimate (`def:execution:account-blake3-formula`), (`alg:adapters:blake3-write`), (`alg:adapters:blake3-finish`), (`sig:adapters:custom-hash`), (`dec:execution:account-operation-traces`).

**Argument (Failure and lifetime)** · `arg:composition:hash-guide-failure` The document session retains its source, backend state, the `LaneIdentity` token of its starting lane and prepaid account-backed closing authority, while productive calls receive the selected `&Lane<'_>`. A refused quote calls no backend operation. Refusal of the next prescribed admission because it cannot fit a bounded allowance is exhaustion; exact use of its ceiling alone is not. After refusal, no new productive work or resolver call starts under the refusing account in any lane or operation sharing it; only closing actions admitted before refusal and the exhaustion statement remain under that account, while another account is unaffected. A started call retains its prescribed charge on returned failure; a synchronous call without a returned signal retains pending ownership without a fabricated digest. `ActionEnded` retains partial state and permits only reserved settlement. Explicit cancellation is checked at selected logical block boundaries, never per physical poll. The session prescribes serial start, ordered writes and finish; an enclosing parallel judgment must declare its fork and child role, and its discarded result still owes the prescribed account whether work is carried out, skipped or abandoned. A fixed digest may be handed to its owner before the enclosing accounting outcome and total are determined, without claiming completion. Transient releases follow reverse acquisition checkpoints, while retained digest obligations transfer to the receiving owner at join and close in reservation-occurrence order (`dec:transport:allowance-refusal-amendment`), (`rule:execution:no-calls-after-exhaustion`), (`dec:execution:account-capability-identity`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-retained-binding`), (`dec:adapters:operation-order`), (`dec:adapters:failure`), (`alg:adapters:closing`), (`dec:execution:account-closing-transitions`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

## Trace and focused evidence · `sec:composition:hash-guide-evidence`

**Table (Assertions and controls)** · `tab:composition:hash-guide-trace` The local checks establish the protocol and its call boundary; they do not prove backend resource qualification or collision resistance (`rule:composition:hash-test-vectors`), (`cav:practice:mock-evidence`).

|Region|Ground and argument|Assertion and activation|Valid neighbour and broken control|
|------|-------------------|------------------------|----------------------------------|
|`packages/hash/src/backend.rs`|(`def:composition:naming-algorithm`); one ordinary function under one ID|`ordinary_vectors.rs` compares all 32 result bytes under the hash options gate selection. The entry selects no pn-hash release test.|A published empty-input vector matches; changing one expected octet fails.|
|`packages/hash/tests/ordinary_vectors.rs` and `protocol.rs`|(`dec:composition:naming-hash-state`); partitions do not change bytes|The former compares whole, split, empty-write and fresh BLAKE3 states under `blake3`; the latter exercises ungated `outside_width`, so bare Clippy compiles an outside implementation and the options test executes it.|Equal complete input matches; an omitted final byte fails.|
|`packages/document/src/adapters/hashing.rs` with the admitted session|(`dec:composition:naming-hash-account`); a supplier must deliver its declared width, and the session checks it|The erased entry passes `A::OUTPUT_LEN` unchanged as the declared length; the session's ordinary width comparison after the consuming finish refuses a mismatch as `AdapterContractViolation` in every profile, with no published digest.|The admitted non-32-byte result succeeds through the entry; a record declaring length 9 is refused.|
|`packages/document/src/adapters/hashing.rs` with the admitted session|(`alg:execution:account-before-action`); backend work follows admission|The supplied test algorithm's recorder observes start and write calls; the unit tests, selected with `test-support` by the document gate and release selections of (`verif:composition:hash-guide-selections`), assert none at a refused start or block.|A funded block calls once; one-short work allowance calls zero times for the refused block.|

**Table (Path to case)** · `tab:composition:hash-guide-cases` Expected BLAKE3 bytes come from the already retained independent source in `packages/hash/tests/ordinary_vectors.rs`, whose recipe uses byte `i mod 251` at position `i` and the first 32 output bytes of the upstream ordinary-mode vectors at source revision `282d06646f0f47d90091e3413d0be2ba5bee3b1e` (`verif:composition:naming-algorithm-vectors`). The existing `dual_hash_traits` and `chunks_and_finish` in `protocol.rs`, `ordinary_authors_vectors` in `ordinary_vectors.rs` and both cases in `packages/hash/tests/std_adapter.rs` are retained unchanged as controls of the limited legacy route. The document cases are inline unit tests in the admitted adapter's `hashing.rs`, because its erased entry and session are crate-internal; the document gate and release selections of (`verif:composition:hash-guide-selections`) select them through `--lib` with `test-support`, which the present native batteries do not select (`impl:adapters:hash-guide-files`).

|Case and path|Exact input and expected identity|Support and assertion|Ownership or evidence limit|
|-------------|---------------------------------|---------------------|---------------------------|
|`ordinary_empty`, `packages/hash/tests/ordinary_vectors.rs`|Published length-0 row and its 32 expected bytes; no writes, then one empty write.|Direct `ByteAlgorithm` calls; both equal the row.|Fresh state per run; no account claim.|
|`ordinary_one`, same path|Published length-1 row; whole, 1,024-byte and 137-byte partitions, each one one-byte write, the 1,024-byte run followed by an empty write.|Direct state; compare all bytes.|A wrong expected byte is the broken control.|
|`ordinary_chunk_edges`, same path|Published length-2048 and length-2049 rows; whole, 1024-byte splits and irregular splits.|Direct state; compare each with its independent row.|Partition agreement alone is secondary to independent bytes.|
|`ordinary_block_edges`, same path|The required length-1024 and length-1025 inputs use byte `i mod 251` and the first 32 upstream ordinary-mode bytes `42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7` and `d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444`, respectively, at the pinned source revision.|Whole and 1,024-byte-partitioned writes compare against each independent literal.|These additional adapter boundary controls are required by (`verif:adapters:hash`); their tests are not yet present.|
|`outside_width`, `packages/hash/tests/protocol.rs` and the unit-test module of `packages/document/src/adapters/hashing.rs`|Test ID `org.example.test.fnv1a64`, output length 8: empty input → `cbf29ce484222325`, `a` → `af63dc4c8601ec8c`, `foobar` → `85944171f73967e8`. A neighbour record declares length 9 over the same calls.|`protocol.rs` contains a test-local implementation because `pn-hash` cannot depend on `pn-document`; the document support leaf implements the same algorithm for admitted controls. Both use the same fixture rows, so these are two implementations of one test algorithm. The document width check rejects the neighbour as `AdapterContractViolation`.|The present protocol test proves generic storage; the document admission control remains to be built (`def:adapters:hash-guide-test-algorithm`).|
|`refused_block`, the unit-test module of `packages/document/src/adapters/hashing.rs`|1,025-byte input with allowance one W short of the next admitted logical block.|Account probe and the test algorithm's call recorder, through the trait-built record of `outside_width`, which separates this case from the adapter's own direct-record block refusal; refused block has no backend call, no finish and no digest.|The paid prefix and close authority remain retained; the probe does not qualify an external backend.|

**Verification (Selections)** · `verif:composition:hash-guide-selections` `ci/check.sh` selects bare, BLAKE3 and standard-adapter hash Clippy cases and `test-hash-options` under `--profile gate`; that hash test selection executes the four built byte-protocol cases and the retained legacy controls, with no pn-hash release selection. The fixture rows and their test-local `outside_width` implementation are present; the document admitted-session controls remain requirements. For the document implementation, select `cargo clippy -p pn-document --all-targets --no-default-features --features hash-protocol --no-deps --offline --locked --profile gate -- -D warnings`, repeat with `--features naming` and with `--features blake3`, and run `cargo +nightly test -p pn-document --no-default-features --features hash-protocol,test-support --lib --offline --locked --profile gate` and its `--release` counterpart for the generic and supplied test algorithm. BLAKE3 admission additionally requires the corresponding `blake3,test-support` document gate and release batteries after its record and backend evidence exist. The verification integrator selects these cases where code and support are present; a selected control is evidence only for the test actually executed (`dec:composition:naming-blake3-feature`), (`verif:adapters:hash-guide-checks`), (`verif:composition:naming-entry`), (`rule:practice:documentation-verification`).

**Open Question (Backend evidence)** · `open:composition:hash-guide-backend` BLAKE3 1.8.8 is the observed selected backend, but its wrapper and lock alone do not prove allocation behavior, close cost or an unbounded aggregate-input domain. A hidden input maximum or unadmitted backend allocation requires a design decision, not a local fallback (`dec:adapters:blake3-evidence`), (`rule:execution:caller-allowance-and-fallback`). Unresolved: the supplied BLAKE3 backend's source, allocation, close and input-domain qualification. Settles with (`open:adapters:backend-qualification`) and (`open:execution:account-adapter-evidence`).

## Integration requests · `sec:composition:hash-guide-integration`

**Requirement (Hash package owner)** · `req:composition:hash-guide-package` `packages/hash/src/lib.rs` declares the two public byte traits and exports `Blake3Algorithm` and `Blake3State` under `#[cfg(feature = "blake3")]`, alongside the limited legacy `Hash`, `Hasher`, `Blake3Hasher`, `DefaultHasher` and `StdHasher` exports. Its trait rustdoc states that a failed write leaves a state unsuitable for a completed reading, consuming finish cannot be repeated, `OUTPUT_LEN` is digest width rather than input limit, and implementing the traits alone does not qualify naming admission. `packages/hash/Cargo.toml` describes “Independent byte hashing protocol and optional adapters”, keeps `default = []`, `blake3 = ["dep:blake3"]` and `std-adapter = []`, and adds no normal dependency; the shared fixture crate is a development dependency. `packages/hash/README.md` uses its ``def:hash:protocol`` paragraph to document the ID, ordinary mode, 32-byte BLAKE3 output, feature selection, bare outside implementation and distinct legacy route, with a pointer to the published input recipe and expected bytes in `tests/ordinary_vectors.rs`. The hash package owner maintains that manifest, README and both test files; the root manifest, lock, testing index and root README have their shared owners (`dec:composition:naming-owners`), (`impl:composition:naming-algorithm-change`), (`dec:testing:shared-features`), (`rule:testing:shared-file-owner`), (`verif:composition:naming-algorithm-vectors`).

**Requirement (Document package integrator)** · `req:composition:hash-guide-document` Public `pn_document::adapters::hashing` owns the public typed declaration carriers, fallible `admit_supplied`, private-field admitted handle, session, BLAKE3 record and inline controls, with no separate `hash_protocol.rs` module (`dec:adapters:hash-entry`), (`sig:adapters:custom-hash`), (`impl:adapters:hash-guide-files`). In `packages/document/Cargo.toml`, retain `hash-protocol = ["dep:pn-hash"]` and `naming = ["hash-protocol"]`, whose lists are asserted by `packages/interchange/tests/public.rs`, and declare non-default `blake3 = ["hash-protocol", "pn-hash/blake3"]`. Supplied BLAKE3 naming selects both `naming` and `blake3`; its record uses `Blake3Algorithm` and `Blake3State` under that gate. The supplied test algorithm implements both byte traits in `src/test_support/hash_admission.rs`. The hash call sites in `src/name.rs`, `src/publication.rs` and `src/publication/storage/stream_seal.rs` retain their legacy route until the naming procedure supplies the admitted session, without a second account or bridge (`alg:composition:hash-guide-bridge`), (`dec:composition:naming-blake3-feature`), (`dec:composition:naming-migration`), (`impl:composition:naming-procedure-change`).

**Requirement (Repository and testing integration)** · `req:composition:hash-guide-shared` `ci/check.sh` retains its present hash selections and adds the BLAKE3 document unit controls of (`verif:composition:hash-guide-selections`) with their implementation. The `docs/testing.md` index names `packages/hash/tests/protocol.rs`, `ordinary_vectors.rs` and the inline unit tests in `packages/document/src/adapters/hashing.rs` with the cases of (`tab:composition:hash-guide-cases`). The hash protocol controls use test-local algorithms in integration tests and shared fixture vectors under the hash gate selection; `pn-hash` exports no support module or `test-support` feature. Admitted call recording and the non-32-byte admission witness belong to `pn_document::test_support`. The status entry records guide and implementation evidence separately by label and commit. The root README's `pn-hash` description must match the package manifest; its present 32-byte description is narrower than the public generic protocol. The shared repository integrator owns that README correction and the completion record's risk-backed test (`dec:testing:design-hash-controls`), (`cav:composition:hash-guide-backlog`), (`rule:testing:test-file-index`), (`rule:practice:completion-record`).

**Requirement (Fixture maintainer)** · `req:composition:hash-guide-fixture` The non-32-byte test hasher's shared literal vectors use ID `org.example.test.fnv1a64`, output length 8, edition `[0, 0, 0]`, and input/expected byte pairs empty/`cbf29ce484222325`, `a`/`af63dc4c8601ec8c`, and `foobar`/`85944171f73967e8`. `testing/fixtures/src/names.rs` holds exactly the built row IDs `fnv1a64/empty`, `fnv1a64/a` and `fnv1a64/foobar` in that order, with respective grounds `empty input leaves the FNV-1a 64-bit offset basis unchanged`, `published FNV-1a 64-bit result for the one-byte input a` and `published FNV-1a 64-bit result for the six-byte input foobar`. Each row has `Expected::Bytes`; its present source string omits the draft revision, so the fixture maintainer records IETF `draft-eastlake-fnv-00`, Appendix: Test Vectors, in that source field. `names::vectors()` exports them without another fixture module. The fixture maintainer owns these data rows; the hash package owner owns `packages/hash/tests/ordinary_vectors.rs`, and the test implementation and cost admission belong to `packages/document/src/test_support/hash_admission.rs` (`def:adapters:hash-guide-test-algorithm`), (`def:testing:shared-vector`), (`alg:testing:shared-fixtures`), (`rule:testing:independent-expectations`), (`verif:composition:naming-entry`).

## Compatibility, conditions and examination · `sec:composition:hash-guide-examination`

**Argument (Compatibility and consumers)** · `arg:composition:hash-guide-compatibility` `Hasher` and `StdHasher` retain their 32-byte and `u64` legacy projections. The algorithm identifier `io.github.siedelweber.pntransport.blake332` denotes ordinary unkeyed BLAKE3 and its first 32 output bytes. From the stable release, changing that function, mode, width or output convention requires a different identifier (`dec:transport:stable-identities`). `pn-document` hash admission and document naming consume the byte traits; a bare digest acquires no procedure, uniqueness flag or checked subject merely because its width matches. The library-assigned admission edition is zero before stable, while a consumer-assigned edition remains in its assigned domain (`dec:adapters:edition-domains`), (`dec:composition:naming-migration`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Open Question (Provider joins)** · `open:composition:hash-guide-joins` The account capability, payload, borrowed `Stop`, shared receivers and recorder spellings are fixed by (`sec:execution:account-concrete-interface`) and rendered by (`sec:execution:allowance-guide-interface`) and (`sig:testing:shared-account`). The supplied non-32-byte algorithm and its literal vectors are fixed by (`def:adapters:hash-guide-test-algorithm`); the session contract is in (`sig:adapters:hash-guide-session`). The erased handle is rendered by (`sig:adapters:hash-guide-erased`) and consumed at (`sig:composition:hash-guide-admitted-handle`); the remaining naming evidence join is stated at (`open:composition:hash-guide-name-join`). Unresolved: each offered supplier's quote, allocation and close admission evidence. Settles with (`open:adapters:supplier-evidence`).

**Caveat (Further evidence)** · `cav:composition:hash-guide-backlog` Broad partition enumeration and sustained backend performance stress are deferred tests for the `pn-hash` independent algorithm change. The property at risk is partition independence of one digest under (`dec:composition:naming-hash-state`); the failure they could reveal is a partition-specific backend error or a throughput collapse. Present evidence is the four independently sourced vectors with whole, 1,024-byte, irregular and empty-write partitions, which bounds agreement to those lengths and partitions on the selected backend and says nothing of speed. They lie outside the focused floor because the protocol adds no partition logic of its own: the wrapper passes each slice unchanged to the backend. Their trigger is a backend revision, a partition disagreement or a performance claim; the hash package test owner then adds direct protocol tests over generated partitions against the same independent rows, or a measured performance study. Backend memory and input-domain qualification is a present acceptance condition at (`open:composition:hash-guide-backend`), not deferred testing (`def:testing:deferred-test`), (`cav:practice:mock-evidence`).

**Verification (Examination)** · `verif:composition:hash-guide-examination` Examine this guide under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`) against the Names and Adapters designs and the accepted provider guide revisions. Record its accepted commit and labels in the status entry separately from the later code commit, its selected tests and the whole-tree result. A change to the public traits or BLAKE3 meaning returns to the Names design owner and the guides that consume them; a document admission signature change returns to the Adapters and Accounting owners before a revised guide can claim a frozen join (`crit:practice:finished-set`), (`rule:practice:development-order`).
