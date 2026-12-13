# Shared testing support guide · `guide:testing:shared-support`

**Abstract (Buildable evidence support)** · `abst:testing:shared-support` This guide specifies the shared fixture and focused-verification change designed in (`spec:testing:shared-harness-design`) from the concept (`spec:testing:shared-harness-concept`). The crates and new targets below are requirements for code changes, not claims of existing behavior; implementation status belongs in (`tab:transport:implementation-gaps`). The change supplies literal data and narrowly selected witnesses, while semantic assertions remain with their package owners (`dec:testing:design-production`), (`rule:testing:rust-owned-evidence`).

## Boundary and behavior · `sec:testing:shared-boundary`

**Decision (Two development crates)** · `dec:testing:shared-crates` Introduce non-published `testing/fixtures` as `pn-transport-test-fixtures` and `testing/verification` as `pn-transport-verification`. The former holds static primitive records without product, execution, runtime or testkit imports. The latter holds descriptors and four integration targets, with no production facility imports; detached consumers compile actual public APIs. This direction keeps an independent oracle below the code it judges and an actual consumer at the advertised public boundary (`cav:testing:design-development-admission`), (`dec:testing:design-verification`), (`rule:testing:isolated-test-direction`).

**Argument (Preserve independent meaning)** · `arg:testing:shared-literals` Reusable RFC corpus rows enter the fixture array without changing their bytes, canonical classification or provenance. The source JSON remains the provenance record for each row's diagnostic and reason, while `Vector` carries its expected primitive result, source and reason; its `id` names the JSON row, so the correspondence is exact. Exact UTF-8 bytes preserve non-normalized spellings and refusal neighbours; a product-generated expectation would repeat the implementation's error. Contract editions remain attached to each row, and unresolved retrieval identifiers are not guessed (`def:testing:design-vector`), (`dec:testing:design-vectors`), (`rule:testing:independent-expectations`).

## Interface contract · `sec:testing:shared-interface`

**Definition (Fixture exports)** · `def:testing:shared-vector` The data crate must export the following types and functions with no feature gate as their independently fixed rows are introduced; the first coherent crate may expose the record types and `cbor::vectors()` before the other modules exist. No empty array represents a completed semantic roster. All referenced bytes and strings have static lifetime. `Expected::Refusal` names one independently fixed refusal, never a harness setup failure; whether its string is a product refusal identity or the refusal category of (`def:testing:vector-content`) is the condition in (`open:testing:shared-rfc-refusals`). A fixture function returns a borrowed static slice and neither allocates nor transfers ownership (`def:testing:design-vector`), (`dec:testing:design-vectors`).

```rust
// testing/fixtures/src/lib.rs; crate pn_transport_test_fixtures
pub struct Vector {
    pub id: &'static str,
    pub grounds: &'static [&'static str],
    pub source: &'static str,
    pub identifier: &'static str,
    pub edition: [u32; 3],
    pub input: &'static [u8],
    pub expected: Expected,
}
pub enum Expected {
    Bytes(&'static [u8]),
    Refusal(&'static str),
    Fields(&'static [Field]),
}
pub struct Field {
    pub name: &'static str,
    pub value: &'static [u8],
}
pub mod cbor { pub fn vectors() -> &'static [super::Vector]; }
pub mod text {
    pub fn cddl_cases() -> &'static [super::Vector];
    pub fn sdl_cases() -> &'static [super::Vector];
}
pub mod names { pub fn vectors() -> &'static [super::Vector]; }
pub mod graphql { pub fn cases() -> &'static [super::Vector]; }
```

**Definition (Scoped observation vocabulary)** · `def:testing:shared-events` Each participating package defines this vocabulary in its own `test_support` module under an explicit, non-default `test-support` feature. There is no cross-package `Event` dependency. `Site` selects an owner-local operation and point; the one-based `ordinal` counts that site within one scenario, with overflow rejected as setup failure. `Trace` owns preallocated event storage and `events` returns a fallibly copied owned snapshot (`dec:testing:design-recorder-storage`). Completing one action does not imply completing the operation (`def:testing:design-events`), (`cav:testing:design-observation`).

```rust
// Shape repeated at each owner: pn_cbor_serde::test_support and later owner modules.
pub struct Site {
    pub owner: &'static str,
    pub operation: &'static str,
    pub point: &'static str,
}
pub struct Event { pub site: Site, pub ordinal: u64, pub kind: EventKind }
pub enum EventKind {
    AdmissionRequested, Admitted, ActionStarted, ActionCompleted, ActionFailed,
    HoldCreated, HoldSettled, HoldReleased, RefusalLatched,
    Poll, Wake, Cancel, Close, Drop,
}
pub struct Trace { events: Vec<Event> }
impl Trace { pub fn events(&self) -> Result<Vec<Event>, SetupFailure>; }
```

**Definition (Setup and inspection)** · `def:testing:shared-inspection` Each owner-local `test_support` module provides the following diagnostic shape. The codec's static-reason `SetupFailure` and its kind reproduce (`listing:execution:account-recorder-types`); other owners use the same setup vocabulary without treating it as a product refusal. `Inspection` borrows no state after construction; its findings describe only predicates actually checked. `Coverage::Complete` means every declared predicate ran on the supported state, not that every library property was proved. The inspector borrows the owner state immutably after a coherent transition, and empty findings with incomplete coverage fail the evidence case (`def:testing:design-setup`), (`def:testing:design-inspection`), (`rule:testing:invariant-inspection`).

```rust
pub struct SetupFailure {
    pub kind: SetupFailureKind,
    pub site: Site,
    pub reason: &'static str,
}
pub enum SetupFailureKind {
    InvalidPlan, HookBusy, TraceUnavailable, HostResourceFailure, UnsupportedState,
}
pub struct Finding {
    pub invariant: &'static str,
    pub location: String,
    pub detail: String,
}
pub enum Coverage {
    Complete,
    NotInspected { reason: String },
    Unavailable { reason: String },
}
pub struct Inspection { pub findings: Vec<Finding>, pub coverage: Coverage }
```

**Caveat (Account implementation boundary)** · `cav:testing:shared-account-unresolved` The Accounting design fixes the account capability and recorder declarations in (`sig:execution:account-capability-interface`), (`listing:execution:account-capability-types`), (`sig:execution:account-recorder-interface`) and (`listing:execution:account-recorder-types`). The allowance guide's proposed spellings do not replace those declarations (`dec:execution:allowance-guide-contract-status`). Those declarations, and the recorder signatures in (`sig:testing:shared-account`) that use them, are frozen. The codec support code and its charge, host-failure and retained-close controls are built only after the account-owned implementation of `Context`, permits, leases, borrowed `Stop`, fallible owned observations and the safe recorder store exists in the codec; that is a build prerequisite, not an open interface. The independent fixture records need none of that code. A probe cannot create or reset a balance, a host failure cannot be relabelled as exhaustion, and a scope restores the prior hook on drop, including unwinding (`sig:testing:design-account`), (`def:testing:design-allocation-plan`).

**Signature (Account recorder)** · `sig:testing:shared-account` The codec owner extends its existing `test_support` module with the following design-fixed signatures and `Snapshot` payload. `AccountProbe` and the context share safe `Rc<RefCell<_>>` recorder storage with checked short borrows and preallocated event capacity; `snapshot` and `events` return fallible owned observations, including after context close, without lending into that store. `Snapshot.usage` carries the account's exact observations; `allowance: None` means defaults rather than unbounded, and the original selection remains visible after failure or close. Distinct `failure`, `close_failure` and `report_failure` fields retain the actual causes; `closed` does not certify settled holds. `AllocationPlan` implements `Default` with the same plan as `new`. An overlapping installation on the same hook returns `SetupFailureKind::HookBusy`, and `AllocationScope` restores the prior hook on drop, including unwinding (`sig:testing:design-account`), (`dec:testing:design-recorder-storage`), (`sig:execution:account-recorder-interface`), (`listing:execution:account-recorder-types`), (`sig:execution:account-capability-interface`), (`def:testing:design-allocation-plan`).

```rust
// packages/cbor-serde/src/test_support.rs; crate pn_cbor_serde, feature test-support
pub struct Snapshot {
    pub usage: crate::account::Usage,
    pub allowance: Option<crate::account::Allowance>,
    pub failure: Option<crate::account::OperationFailure>,
    pub close_failure: Option<crate::account::OperationFailure>,
    pub report_failure: Option<crate::account::OperationFailure>,
    pub closed: bool,
}
impl AccountProbe {
    pub fn attach(context: &mut crate::account::Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>;
    pub fn snapshot(&self) -> Result<Snapshot, SetupFailure>;
    pub fn events(&self) -> Result<Vec<Event>, SetupFailure>;
}
impl AllocationPlan {
    pub fn new() -> AllocationPlan;
    pub fn fail_at(&mut self, site: Site, ordinal: u64) -> Result<(), SetupFailure>;
    pub fn install(&self, probe: &mut AccountProbe) -> Result<AllocationScope<'_>, SetupFailure>;
}
```

**Caveat (Development dependency join unresolved)** · `cav:testing:shared-tools-unresolved` The tool identities and two unpublished development homes are admitted in (`fact:testing:admitted-tool-identities`) and (`dec:testing:admitted-development-homes`); neither crate's manifest or workspace membership exists yet. The fixture crate needs no external dependency and can join the root workspace first. Unresolved: the verification crate's exact JSON-reader and SHA-1 dependency versions, checksums and locked edges, plus actual selected feature closure. Settles with (`dec:testing:admitted-development-homes`) and (`alg:testing:admission-sync`) when its manifest is introduced. `serde_json` is already in the root lock, but no SHA-1 implementation is silently selected here. The `test-support` selections below are requirements, not a claim that the current root manifests select them (`cav:testing:design-development-admission`), (`dec:testing:design-tools`).

**Definition (Consumer descriptor)** · `def:testing:shared-consumer` The verification crate exports the following ordinary Rust API without a product dependency. `consumers()` contains only introduced, reviewed manifests; every path is repository-relative and includes a consumer-local lock. Adding an absent or unbuilt consumer is a setup failure, not a passing witness. Profiles name separate debug and release selections (`def:testing:design-consumer`).

```rust
// testing/verification/src/lib.rs; crate pn_transport_verification
pub enum Profile { Gate, Release }
pub struct Consumer {
    pub id: &'static str,
    pub manifest: &'static str,
    pub workspace_root: &'static str,
    pub features: &'static [&'static str],
    pub default_features: bool,
    pub profiles: &'static [Profile],
    pub absent_packages: &'static [&'static str],
}
pub fn consumers() -> &'static [Consumer];
```

**Decision (Derived traits)** · `dec:testing:shared-derives` Every public type in this interface implements `Debug`, because the workspace lint policy denies a missing Debug implementation (`rule:testing:lint-contract`), (`tab:testing:clippy`). `Vector`, `Expected`, `Field`, `Site`, `Event`, `EventKind`, `Profile`, `Consumer`, `SetupFailureKind` and the static-field `SetupFailure` also implement `Clone`, `Copy`, `PartialEq` and `Eq`; `Finding`, `Coverage` and `Inspection` implement `Clone`, `PartialEq` and `Eq`. The wide account `Snapshot` implements `PartialEq` and `Eq`, with fallible observation instead of an infallible `Clone`. `Trace`, `AccountProbe`, `AllocationPlan` and `AllocationScope` implement `Debug`; `AllocationPlan` implements `Default` identically to `new`. These requirements match the safe recorder contract rather than assuming an infallible copy of account payloads (`dec:testing:design-recorder-storage`), (`sig:execution:account-recorder-interface`), (`verif:testing:design-account-controls`).

**Decision (Exact support selection)** · `dec:testing:shared-features` Owner integration tests select `test-support` explicitly; no production feature forwards it. A support feature may forward a lower owner's support only through an existing dependency. The fixture crate is a development dependency of the target that uses its records, never a normal dependency of the exported support module. The first account/value controls select `pn-cbor-serde` with `--no-default-features --features serde,alloc,value,derive,test-support` in both gate and release; later text, hash, document, envelope, rules and execution selections use the exact owner commands in (`tab:testing:cargo-new`). An all-features build cannot replace the independent selections (`dec:testing:design-inspection`), (`expl:testing:support-compilation`).

**Table (Exact support commands)** · `tab:testing:shared-support-commands` These are required root-cwd selections when the named owner support exists; a row does not claim that its target is present in the input tree (`tab:testing:cargo-new`), (`dec:testing:shared-features`).

|Owner and profile|Exact command|
|-----------------|-------------|
|Codec, gate|`cargo +nightly test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --lib --tests --offline --locked --profile gate`|
|Codec, release|`cargo +nightly test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --lib --tests --offline --locked --release`|
|CDDL, gate|`cargo +nightly test -p pn-cddl-serde --features test-support --offline --locked --profile gate`|
|CDDL, release|`cargo +nightly test -p pn-cddl-serde --features test-support --offline --locked --release`|
|SDL, gate|`cargo +nightly test -p pn-sdl-serde --features test-support --offline --locked --profile gate`|
|SDL, release|`cargo +nightly test -p pn-sdl-serde --features test-support --offline --locked --release`|
|Hash, gate|`cargo +nightly test -p pn-hash --no-default-features --features blake3,std-adapter,test-support --offline --locked --profile gate`|
|Document, gate|`cargo +nightly test -p pn-document --features derive,naming,test-support --offline --locked --profile gate`|
|Document, release|`cargo +nightly test -p pn-document --features derive,naming,test-support --offline --locked --release`|
|Envelope, gate|`cargo +nightly test -p pn-envelope --no-default-features --features derive,naming,test-support --offline --locked --profile gate`|
|Envelope, release|`cargo +nightly test -p pn-envelope --no-default-features --features derive,naming,test-support --offline --locked --release`|
|Rules/records, gate|`cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --offline --locked --profile gate`|
|Rules/records, release|`cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --offline --locked --release`|
|Execution, gate|`cargo +nightly test -p pn-graphql-execution --features test-support --offline --locked --profile gate`|
|Execution, release|`cargo +nightly test -p pn-graphql-execution --features test-support --offline --locked --release`|

## Files and implementation recipe · `sec:testing:shared-recipe`

**Procedure (Literal crate)** · `alg:testing:shared-fixtures` Put the record declarations and introduced module exports in `testing/fixtures/src/lib.rs`; put independently checked static row arrays in `testing/fixtures/src/{cbor,text,names,graphql}.rs` as their semantic rows are fixed, with text submodules if the corpus needs separation. Retain `packages/interchange/tests/corpus/rfc8949-vectors.json` as the provenance record: its `hex` preserves input bytes, `diagnostic` and `reason` preserve those exact source fields, `valid_canonical` preserves the old classification, and `source` preserves the citation. `Vector.input`, `Vector.expected` and `Vector.source` carry the independently fixed executable expectation and citation without adding fields to the design-fixed record. Each RFC vector's `id` is `rfc8949/row-N`, where N is the row's zero-based index in that JSON array, in decimal without padding: this is the suite and case identity that `packages/interchange/tests/vectors.rs` already records for the row, so the identity is preserved rather than reassigned, and the retained JSON keeps the index stable. `identifier` is `rfc8949`, the same suite name, and `edition` is `[1, 0, 0]`, because a published RFC is not revised in place and a changed normative source would take a new identifier. `grounds` holds the row's `reason` string verbatim as its one element, and `source` holds the row's `source` string verbatim. A comment beside each literal in `testing/fixtures/src/cbor.rs` records the row's `hex` and `diagnostic`; review checks the one-to-one correspondence of `id`, bytes and source fields with the JSON row before accepting it. A canonical row carries `Expected::Bytes` equal to its `input`; a noncanonical row carries one independently fixed `Expected::Refusal` identity or a different canonical form. A noncanonical row enters the array only after the codec owner fixes that refusal from the row's reason and the codec's error contract; the rows whose reason says only that the bytes are not well-formed, at indexes 76 and 85 to 92, wait under (`open:testing:shared-rfc-refusals`); rows 91 and 92 also open with an indefinite-length head that their reasons do not name, so an `IndefiniteLength` expectation for them would come from the order of the codec's checks rather than from the reason. Do not select among today's accepted product error variants by observing the product. Keep the CDDL prelude's production inclusion at its own source path. A row is added only when its identifier, edition, source and expected primitive result have been independently fixed; a provisional retrieval identity stays outside the published array (`def:testing:design-vector`), (`dec:testing:design-vectors`), (`rule:testing:independent-expectations`).

**Open Question (Ambiguous RFC refusal identity)** · `open:testing:shared-rfc-refusals` The RFC's classification and the recorded reason may establish refusal without selecting one of two current product error variants. Proposed: keep that row in the retained provenance JSON but outside `cbor::vectors()` until its refusal is fixed independently, without deriving it from the tested implementation or accepting either variant. A test that moves its RFC checks to `cbor::vectors()` keeps checking each row still outside the array from the JSON, as it does today, until that row enters, so no row loses its evidence. Condition for the Testing design: does `Expected::Refusal` in (`def:testing:design-vector`) hold one product refusal identity, or the independently derived refusal category that (`def:testing:vector-content`) names, with each package-local adapter owning the mapping from its product failures to that category? If a category, which owner fixes the RFC corpus category names and the codec's mapping of a not-well-formed input that the decoder reports as either an ill-formed head or truncation? Until then the published fixture array is a reviewed subset, not a claim that the RFC migration is complete (`dec:testing:design-vectors`), (`rule:testing:independent-expectations`).

**Procedure (Verification crate)** · `alg:testing:shared-verification` Put the descriptor API and roster in `testing/verification/src/lib.rs` and the four target implementations in `testing/verification/tests/{feature_graphs,consumer_compilation,prohibited_token,fuzz_seeds}.rs`. The crate uses standard-library process capture and Cargo metadata for named selections; it does not duplicate Cargo resolution or add a general source/admission parser. The six detached consumer roots live under `testing/verification/consumers/{cddl-serde,sdl-serde,rules-records,input-derive,manual-execution,facade-execution}/`, each with its own manifest and lock, but only actual introduced consumers enter `consumers()` (`dec:testing:design-verification`), (`tab:testing:design-consumers`).

**Procedure (Actual graphs)** · `alg:testing:shared-graphs` For each selected descriptor and lower package test selection, run locked offline Cargo metadata with the descriptor's default/explicit features, target and profile context. Parse resolved package and dependency edges, including normal, development, build, target and forwarded-feature edges; reject malformed/missing metadata as setup failure. Assert only the descriptor's advertised `absent_packages` against the actual selected closure, and cite the consumer whose absence is promised. Do not infer independence from an all-features graph or a manifest text search (`dec:testing:design-verification`), (`expl:testing:feature-guard`).

**Procedure (Compilation witnesses)** · `alg:testing:shared-compilation` The `consumer_compilation` target runs explicitly named successful neighbours and rejecting type, lifetime, mutation and binding cases through captured Cargo subprocesses. Give each child a distinct temporary `CARGO_TARGET_DIR` outside the parent's lock, an explicit manifest, feature set and locked offline mode. For a rejecting case require a nonzero compiler result and the expected diagnostic category tied to the case; a missing tool, dependency, target or unrelated failure is setup failure. Successful neighbours must compile with the corresponding public selection. Keep source examples in their consumer's exclusive test leaves and the descriptors in the verification crate (`dec:testing:design-verification`), (`expl:testing:cargo-consumers`).

**Procedure (Tracked-byte guard)** · `alg:testing:shared-prohibited-token` The `prohibited_token` target runs from the repository root, invokes `git ls-files --cached -z`, and rejects a failed Git command, malformed NUL stream, unreadable tracked path or empty inventory. For each tracked regular file read its raw bytes; for a tracked symlink scan the symlink target bytes without following it. Search byte windows for the six-byte sequence `[0x3c, 0x63, 0x68, 0x61, 0x72, 0x3e]`, report every matching repository-relative path, and fail if any match occurs. Do not decode content, filter by extension, ignore documentation or inspect untracked files. Unit controls cover a clean byte string, a match in content with no line terminator, a binary match, a symlink target match and an unreadable-path/setup failure. This single literal scan supplies the successor documentation selection's tracked-token evidence; it does not decide which entry steps a change selects (`dec:testing:design-verification`), (`dec:testing:documentation-selection`), (`rule:practice:documentation-verification`).

**Procedure (Corpus preparation)** · `alg:testing:shared-fuzz-seeds` The `fuzz_seeds` target replaces `packages/interchange/fuzz/seed.sh` without changing its mapping. It waits until every `valid_canonical` row of the retained `packages/interchange/tests/corpus/rfc8949-vectors.json` has a reviewed `cbor::vectors()` correspondence; the fixture core's partial array cannot replace the script. For each such vector, whose `Expected::Bytes` equals its `input`, write its `input` bytes under both `packages/interchange/fuzz/corpus/decode_canonical/` and `packages/interchange/fuzz/corpus/accept_document/`, naming each file by the lowercase SHA-1 hex digest of those bytes; noncanonical rows do not seed either target. Copy each `packages/cddl-serde/tests/corpus/rfc8610-appendix-h/*.cddl` and `packages/cddl-serde/tests/corpus/rfc8610-appendix-d-prelude.cddl` verbatim, preserving its basename, under `packages/interchange/fuzz/corpus/cddl_parse/`. Before the script retires, the Rust preparation and the script must produce the same file names and bytes from the same tree, which shows that the moved rows reproduce the old canonical selection exactly. Fail on missing source, collision with different bytes, write failure or a read-back mismatch. This prepares inputs for separate commissioned campaigns; running it does not run a fuzz campaign or prove a fuzz target (`alg:testing:fuzz-commands`), (`dec:testing:design-verification`).

## Accounting, trace and cases · `sec:testing:shared-evidence`

**Argument (Owner-local accounting)** · `arg:testing:shared-accounting` Static fixture access and metadata inspection spend no product allowance. The codec owner's recorder observes real account admission and allocation at the boundary, with preallocated trace capacity and no authority to grant work. Allocation failure is injected after the real admission request; a latched refusal prevents later productive calls, while retained close uses the product's prepaid reservation. The design fixes the borrowed stop and fallible owned observation boundary and preserves distinct productive, close and report causes. Operation-specific primitive sequences and growth policy remain open, and account-dependent controls need the account-owned implementation; no shared fixture type substitutes for that account (`sig:execution:account-capability-interface`), (`sig:execution:account-recorder-interface`), (`open:execution:account-operation-sequences`), (`dec:execution:account-cleanup-reservation`), (`cav:testing:shared-account-unresolved`).

**Table (Required path controls)** · `tab:testing:shared-paths` These cases are code requirements; the code change records their exact row IDs, fault ordinals and resulting evidence rather than treating this table as a run log (`rule:testing:guide-contract`), (`verif:testing:design-account-controls`).

|Case and path|Input and oracle|Support and observed boundary|Valid neighbour and broken control|
|-------------|----------------|-----------------------------|----------------------------------|
|Literal corpus move, fixture records|Existing RFC row bytes, canonical classification, reason and source|`cbor::vectors()`; byte-for-byte comparison before and after the move|Canonical row and refusal row; deliberate changed expected byte fails.|
|Bounded account, codec call|516-W primitive example and exact/one-short allowance|`AccountProbe`, `Trace`; actual spent/held and latch|Exact allowance completes; one-short refuses without a later action.|
|Host allocation refusal, codec call|Same selected input and sufficient allowance|`AllocationPlan::fail_at` at owner `Site` and one-based ordinal|Uninjected allocation completes; injected host refusal retains prepaid close.|
|Complete inspection, owner state|Valid state and deliberately corrupted unit-only state|`Inspection::coverage`, findings and enforcing assertion|Valid state has complete empty findings; broken state reaches the named assertion.|
|Incomplete inspection, owner state|Unavailable inspection capacity|`Coverage::NotInspected` or `Unavailable`|A complete empty result can pass its declared predicates; incomplete empty result fails evidence.|
|Graph absence, detached consumer|Actual locked consumer manifest|`Consumer::absent_packages`, Cargo metadata|Advertised lower graph excludes forbidden package; deliberately selected upper graph does not masquerade as lower.|
|Public compile refusal, detached consumer|Named rejecting source and expected diagnostic category|Captured Cargo status, stderr and distinct child target|Valid neighbour compiles; broken case fails for its intended type/lifetime/binding reason.|
|Tracked-byte guard, repository root|Raw tracked bytes including Markdown and symlink targets|`prohibited_token`; exact six-byte sequence|Clean bytes pass; inserted sequence fails with path.|
|Fuzz seed preparation, fixture corpus|Independent seed bytes and names|`fuzz_seeds`; destination read-back|Exact copy passes; collision or changed byte fails.|

## Test-file index · `sec:testing:shared-index`

**Requirement (Index becomes true with code)** · `req:testing:shared-index` Each code change updates the index for the files and Cargo selections it makes real; the completed shared-support change populates the full index required by (`rule:testing:test-file-index`): every integration source, support file, inline unit-test module, doctest-bearing public module, benchmark mirror and fuzz target has a concrete path, owning package, grounds, support used, selected features/profile and disposition. The rows below specify new shared files and are requirements until those files and their Cargo selections exist. Existing files are retained in the completed index rather than silently displaced by this guide; deferred tests link to the completion/backlog record and do not invent a file (`rule:testing:test-file-index`), (`rule:practice:completion-record`).

|Required path|Owner and grounds|Support; selection|Disposition|
|-------------|-----------------|------------------|-----------|
|`testing/fixtures/src/lib.rs`|Fixture crate; static record contract (`def:testing:design-vector`)|No product imports; fixture check, Clippy and test in gate|Implemented by the fixture core.|
|`testing/fixtures/src/cbor.rs`, including its inline `tests` module|Fixture crate; RFC literal provenance (`alg:testing:shared-fixtures`)|`cbor::vectors()`; fixture check, Clippy and test in gate|Implemented by the fixture core as a reviewed subset; the nine refusal rows at indexes 76 and 85 to 92 remain only in the retained JSON.|
|`testing/fixtures/src/{text,names,graphql}.rs`|Fixture crate; future semantic rows (`def:testing:design-vector`)|No product imports; selected when independently fixed|Required with their semantic facilities; absent from the fixture core.|
|`testing/verification/src/lib.rs`|Verification crate; explicit consumer roster (`def:testing:design-consumer`)|No product imports; four focused targets|Focused changed-path evidence.|
|`testing/verification/tests/feature_graphs.rs`|Verification crate; selected graph absence (`dec:testing:design-verification`)|Locked offline Cargo metadata; gate|Focused changed-path evidence.|
|`testing/verification/tests/consumer_compilation.rs`|Verification crate; public compile neighbours/refusals (`dec:testing:design-verification`)|Detached consumers; gate|Focused changed-path evidence.|
|`testing/verification/tests/prohibited_token.rs`|Verification crate; literal tracked-byte guard (`dec:testing:design-verification`)|Git tracked paths; gate and proposed documentation selection|Retained required evidence.|
|`testing/verification/tests/fuzz_seeds.rs`|Verification crate; seed mapping (`alg:testing:fuzz-commands`)|Fixture bytes; gate, before commissioned fuzzing|Focused changed-path evidence.|
|`testing/verification/consumers/{cddl-serde,sdl-serde,rules-records,input-derive,manual-execution,facade-execution}/src/lib.rs`|Verification crate; public dependency boundaries (`tab:testing:design-consumers`)|Own manifest and lock; only introduced descriptors|Focused changed-path evidence.|

## Verification and integration · `sec:testing:shared-integration`

**Decision (Selections are requirements)** · `dec:testing:shared-selections` From the repository root, the code change must select `cargo +nightly test -p pn-transport-verification --test feature_graphs --offline --locked --profile gate`, the analogous `--test consumer_compilation`, `--test prohibited_token` and `--test fuzz_seeds` commands, plus the codec gate and release commands in (`dec:testing:shared-features`). Each command's exit and source identity must be recorded when run. The existing `ci/check.sh` remains the entry until a separately accepted cutover; no command here is claimed to have run. Cargo offline resolution requires the admitted root and detached locks and toolchain. Tests prove their selected paths and assertions, while review establishes provenance, graph intent and account ownership (`tab:testing:cargo-core`), (`tab:testing:cargo-new`), (`rule:practice:documentation-verification`).

**Caveat (Evidence limits)** · `cav:testing:shared-limits` A fake store proves only its supplied failure, a static vector proves only its byte comparison, a graph witness proves only its selected closure, and compiler refusal proves only the intended rejected source. Inspection cannot repair state; incomplete coverage is not success. Actual engine storage, public backing, memory-model evidence and migration remain with their semantic owners and their separate commands (`cav:practice:mock-evidence`), (`verif:testing:design-storage`), (`inv:evidence:findings-stay-specific-to-their-evidence`).

## Integration requests · `sec:testing:shared-requests`

**Procedure (Root and admission edits)** · `alg:testing:shared-root-request` The harness integrator adds each of `testing/fixtures` and `testing/verification` to root `[workspace].members` when its actual manifest lands, resolving `Cargo.lock` and updating the current entry's package inventories for that change, as (`alg:testing:shared-fixture-core`) states for the fixture crate; the admitted fixture root can land before the verification root. The root and ownership paths were admitted by (`dec:testing:admitted-development-homes`), including `.linter/owners.toml` partitions; the fixture adds no external dependency. Before the verification crate lands, its exact development edges to the fixture crate, a JSON reader for Cargo metadata output and a SHA-1 implementation for seed names require source, version, checksum and lock admission. No product crate depends normally on either development crate, and exact `test-support` forwarding is added only at the package manifest whose real support needs it. `docs/testing.md` is updated as each new file and selection becomes real; `CONTRIBUTING.md` and package READMEs link the guide only when their documentation owners update navigation (`cav:testing:design-development-admission`), (`dec:testing:design-files`), (`rule:testing:shared-file-owner`).

**Procedure (Independent fixture core)** · `alg:testing:shared-fixture-core` A coherent first fixture change introduces exactly `testing/fixtures/Cargo.toml`, `testing/fixtures/src/lib.rs`, `testing/fixtures/src/cbor.rs`, root `Cargo.toml`, root `Cargo.lock`, `.linter/owners.toml`, the current entry's package inventories in `ci/discipline.py` and `ci/testkit_guard.py`, and the corresponding actual-file index update in `docs/testing.md`. The fixture member makes the root owner crate-bearing, so the ownership map removes the package-to-root `may_cite` rows, whose reach becomes structural, and the root-to-package rows, which the root owner's dependency-free manifests do not admit; the row to the imported PEERNETWORK owner stays, and the whole-tree label check must accept the resulting declaration. The current entry rejects an unlisted workspace member, so the harness integrator edits both inventories with the member: `ci/discipline.py` adds `pn-transport-test-fixtures` to `PACKAGES` and, with manifest path `testing/fixtures/Cargo.toml`, to the synthetic member list of its reverse-dependency controls; `ci/testkit_guard.py` adds `"pn-transport-test-fixtures": {"default": "development-only"}` to `FEATURE_CLASSES`, and its root check accepts that member's manifest under the admitted `testing/fixtures/` path as well as under `packages/` (`alg:testing:design-cutover`), (`dec:testing:design-files`). The feature class alone refuses only an edge that requests the crate's `default` feature, so a normal or build edge with default features disabled would pass. The guard therefore also adds `pn-transport-test-fixtures` to the targets whose every non-development edge it refuses, beside `pn-testkit` and `cli-common`, so that any normal or build edge onto the fixture crate fails whatever its features and the crate stays outside every product dependency closure (`dec:testing:tools-development-partition`), (`dec:testing:admitted-development-homes`). Beside its existing probe, the guard runs a deliberate broken control on copies of the metadata. A normal edge and then a build edge from `pn-cbor-serde` onto the fixture crate, each with default features disabled and no requested features, must each fail with that edge refusal and no other, and a development edge of the same shape must be accepted (`alg:testing:assertion-witness`). The fixture manifest sets `[lints] workspace = true`, and `src/lib.rs` carries the members' `#![warn(missing_docs, missing_debug_implementations)]`. It exports the design-fixed record types and `cbor::vectors()` with only independently fixed literal rows; the other module exports and the complete RFC refusal/canonical roster wait for their semantic evidence. The retained RFC JSON is read for review but is not edited in this change. The crate has `publish = false`, an explicit empty default feature set and no product, execution, runtime or testkit dependency. From the repository root select `cargo +nightly check -p pn-transport-test-fixtures --all-targets --offline --locked --profile gate`, `cargo +nightly clippy -p pn-transport-test-fixtures --all-targets --offline --locked --profile gate -- -D warnings` and `cargo +nightly test -p pn-transport-test-fixtures --offline --locked --profile gate`; inspect the row-index/hex/`id` correspondence and source reason independently. Because root manifests and lock change, run the full current `ci/check.sh` through its isolated launcher as well as the changed-Markdown format, whole-tree label and diff whitespace checks. These selections establish compilation and actual fixture rows, not completion of account support, all fixture arrays or fuzz seed replacement (`dec:testing:admitted-development-homes`), (`alg:testing:shared-fixtures`), (`rule:practice:documentation-verification`), (`rule:testing:independent-expectations`).

**Procedure (Fixture edits)** · `alg:testing:shared-fixture-request` The fixture owner creates `testing/fixtures/Cargo.toml` with `name = "pn-transport-test-fixtures"`, `publish = false`, library root `src/lib.rs`, explicit empty default features and no product, runtime or testkit dependencies. It introduces only the static record/module roster whose literal rows have independently fixed meanings, starting with the core in (`alg:testing:shared-fixture-core`); semantic package owners supply reviewed expected results, including each RFC row's exact correspondence. The fixture owner integrates exports without calculating expectations from product code or filling absent facilities with placeholder arrays (`dec:testing:design-files`), (`dec:testing:design-vectors`), (`rule:testing:independent-expectations`).

**Procedure (Verification edits)** · `alg:testing:shared-verification-request` The verification owner creates `testing/verification/Cargo.toml` with `name = "pn-transport-verification"`, `publish = false`, library root `src/lib.rs`, four explicit `[[test]]` targets named `feature_graphs`, `consumer_compilation`, `prohibited_token` and `fuzz_seeds` at their corresponding `tests/*.rs` paths, no product dependency, and only the development edges admitted under (`alg:testing:shared-root-request`). It owns the target sources, shared descriptors, and each introduced detached consumer's `Cargo.toml`, `Cargo.lock` and `src/lib.rs`; semantic case leaves come from their package owners. The harness integrator joins the admitted lock; no unintroduced consumer is advertised as passing (`dec:testing:design-verification`), (`dec:testing:design-files`).

**Procedure (Package edits)** · `alg:testing:shared-package-request` The codec/account owner extends its existing `packages/cbor-serde/src/test_support.rs` recorder and package manifest rather than adding another allocator hook; it supplies `Site`, `Event`, `Trace`, `SetupFailure`, `Inspection`, `AccountProbe` and `AllocationPlan` against the built account capabilities and recorder payloads in (`sig:execution:account-capability-interface`) and (`sig:execution:account-recorder-interface`). The package's integration owner adds the fixture as a development dependency and selects `test-support` on the exact owned tests. The 516-W structural-event, one-short, host-allocation and retained-close controls need that account implementation; charge-exact controls beyond the 516-W structural event also need the sequences of (`open:execution:account-operation-sequences`); static fixture rows need neither. When `fuzz_seeds` reproduces the script's output, the interchange package owner removes `packages/interchange/fuzz/seed.sh` and replaces the seeding comment in `packages/interchange/fuzz/Cargo.toml` with the exact `cargo +nightly test -p pn-transport-verification --test fuzz_seeds --offline --locked --profile gate` command. Later package owners add local event and inspection adapters with their first real semantic use, and submit their concrete path/case/index rows to the harness integrator, which owns this guide and its index (`dec:testing:design-files`), (`sig:testing:design-account`), (`dec:testing:design-inspection`), (`rule:testing:shared-file-owner`).

## Compatibility, conditions and examination · `sec:testing:shared-closure`

**Argument (No public product change)** · `arg:testing:shared-compatibility` The two new crates are development-only and unpublished, and `test-support` remains non-default. Existing product bytes, error identity and allowance semantics are owned by their production guides. The corpus move preserves row provenance and old editions; new retrieval rows wait for allocated identifiers. A registry or publication act requires its own package and migration disposition, not a passing fixture target (`dec:testing:design-vectors`), (`sig:testing:design-migration`), (`rule:compatibility:one-meaning-per-identifier`).

**Open Question (Provider joins)** · `open:testing:shared-providers` The Accounting design fixes the capability and recorder declarations; the allowance guide's proposed spellings remain subordinate to those design signatures. The codec recorder is built after the account-owned implementation exists. Unresolved: the operation-specific primitive sequences, element layout and growth policy that charge-exact controls beyond the 516-W structural event need. Settles with (`open:execution:account-operation-sequences`). Unresolved: exact admission and lock joins for the verification crate's JSON and SHA-1 development edges and actual detached consumers. Settles with (`dec:testing:admitted-development-homes`) and (`alg:testing:admission-sync`). The fixture core does not wait on either join. A changed provider signature returns to its owner and affected consumers (`cav:testing:shared-account-unresolved`), (`cav:testing:shared-tools-unresolved`), (`crit:practice:finished-set`).

**Open Question (Semantic rows)** · `open:testing:shared-semantic-rows` The retrieval design owner must fix the edition-qualified identifier roster before its GraphQL fixture array is added. Each semantic package owner supplies precise vector IDs, assertion predicates, broken controls and index entries with its first real use; ambiguous RFC refusal rows follow (`open:testing:shared-rfc-refusals`). The execution/storage owner supplies actual manual and memory-model evidence before its storage claim, and the migration owner supplies the final public consumer and registry disposition; none is inferred from this guide's static data (`dec:testing:design-vectors`), (`dec:testing:design-guide`), (`verif:testing:design-storage`).

**Criterion (Separate examinations)** · `crit:testing:shared-examination` The guide's independent examination checks its contracts and arguments under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`); the status entry records that result by commit id and label. The later code examination checks actual sources, provider joins, selected gate/release commands, literal provenance, deliberate broken controls and the complete test-file index on its own tree. A guide record establishes no passing code result, and a code result is not a public release or migration notice (`rule:practice:completion-record`), (`crit:practice:finished-set`).
