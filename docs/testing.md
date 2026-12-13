# Shared testing support guide · `guide:testing:shared-support`

**Abstract (Buildable evidence support)** · `abst:testing:shared-support` This guide specifies the shared fixture and focused-verification change designed in (`spec:testing:shared-harness-design`) from the concept (`spec:testing:shared-harness-concept`). Its input tree is `c95f7dd2579b05448bfb14e762ffcb76b6168c0e`. The crates and new targets below are requirements for a later code change, not claims about that tree; implementation status belongs in (`tab:transport:implementation-gaps`). The change supplies literal data and narrowly selected witnesses, while semantic assertions remain with their package owners (`dec:testing:design-production`), (`rule:testing:rust-owned-evidence`).

## Boundary and behavior · `sec:testing:shared-boundary`

**Decision (Two development crates)** · `dec:testing:shared-crates` Introduce non-published `testing/fixtures` as `pn-transport-test-fixtures` and `testing/verification` as `pn-transport-verification`. The former holds static primitive records without product, execution, runtime or testkit imports. The latter holds descriptors and four integration targets, with no production facility imports; detached consumers compile actual public APIs. This direction keeps an independent oracle below the code it judges and an actual consumer at the advertised public boundary (`cav:testing:design-development-admission`), (`dec:testing:design-verification`), (`rule:testing:isolated-test-direction`).

**Argument (Preserve independent meaning)** · `arg:testing:shared-literals` Reusable RFC corpus rows move without changing their bytes, canonical classification or provenance. Exact UTF-8 bytes preserve non-normalized spellings and refusal neighbours; a product-generated expectation would repeat the implementation's error. Contract editions remain attached to each row, and unresolved retrieval identifiers are not guessed (`def:testing:design-vector`), (`dec:testing:design-vectors`), (`rule:testing:independent-expectations`).

## Interface contract · `sec:testing:shared-interface`

**Definition (Fixture exports)** · `def:testing:shared-vector` The data crate exports the following types and functions with no feature gate; all referenced bytes and strings have static lifetime. `Expected::Refusal` names a product refusal identity, not a harness setup failure. A fixture function returns a borrowed static slice and neither allocates nor transfers ownership (`def:testing:design-vector`).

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

**Definition (Setup and inspection)** · `def:testing:shared-inspection` Each owner-local `test_support` module provides the following diagnostic shape. `SetupFailure` is separate from product refusal, operational exhaustion and close failure. `Inspection` borrows no state after construction; its findings describe only predicates actually checked. `Coverage::Complete` means every declared predicate ran on the supported state, not that every library property was proved. The inspector borrows the owner state immutably after a coherent transition, and empty findings with incomplete coverage fail the evidence case (`def:testing:design-setup`), (`def:testing:design-inspection`), (`rule:testing:invariant-inspection`).

```rust
pub enum SetupFailure {
    InvalidPlan { site: Site, reason: String },
    HookBusy { site: Site, reason: String },
    TraceUnavailable { site: Site, reason: String },
    HostResourceFailure { site: Site, reason: String },
    UnsupportedState { site: Site, reason: String },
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

**Caveat (Account provider unresolved)** · `cav:testing:shared-account-unresolved` The consumed account contract belongs to `docs/guides/allowance-extents.md`, whose Interface contract is not present at this input revision. The account owner's `Count`, `Allowance`, `Context`, permit, lease, closing reservation and failure types must be copied at its accepted revision before account-dependent code is built. This guide does not invent their signatures. The recorder signatures fixed by the design are transcribed in (`sig:testing:shared-account`); only the account-owned types inside them, the `Snapshot` field types and failure ownership remain unresolved until the provider join. A probe cannot create or reset a balance, a host failure cannot be relabelled as exhaustion, and a scope restores the prior hook on drop, including unwinding (`sig:testing:design-account`), (`def:testing:design-allocation-plan`), (`sig:execution:account-selection-interface`).

**Signature (Account recorder)** · `sig:testing:shared-account` The codec owner extends its existing `test_support` module with the following design signatures. `AccountProbe` retains recording storage rather than a borrow of the context, and after context close reports the last recorded state as closed. `Snapshot` holds the schedule/default identity, original allowance selection, the five named spent/peak counters, held counters, current depth, logical live/peak capacities and the latched operational cause, typed by the account owner's `Count` and failure types. `AllocationPlan` also implements `Default` with the same plan as `new`. An overlapping installation on the same hook returns `SetupFailure::HookBusy`, and `AllocationScope` restores the prior hook on drop, including unwinding (`sig:testing:design-account`), (`def:testing:design-allocation-plan`).

```rust
// packages/cbor-serde/src/test_support.rs; crate pn_cbor_serde, feature test-support
impl AccountProbe {
    pub fn attach(context: &mut Context, event_capacity: usize) -> Result<AccountProbe, SetupFailure>;
    pub fn snapshot(&self) -> Result<Snapshot, SetupFailure>;
    pub fn events(&self) -> Result<Vec<Event>, SetupFailure>;
}
impl AllocationPlan {
    pub fn new() -> AllocationPlan;
    pub fn fail_at(&mut self, site: Site, ordinal: u64) -> Result<(), SetupFailure>;
    pub fn install(&self, probe: &mut AccountProbe) -> Result<AllocationScope<'_>, SetupFailure>;
}
```

**Caveat (Tool admission unresolved)** · `cav:testing:shared-tools-unresolved` The consumed development-crate/root admission and tool contract belongs to the admission portion of `docs/guides/testing-tools.md`, which provides no Rust interface. Exact admitted dependency revisions, feature closure, root partitions, checksum/configuration join and tool versions must come from that portion's landed admission record before the shared crates enter a code tree. That portion names the two crates, their paths and owners but admits no dependency for them: the verification crate also needs a JSON reader for Cargo metadata output (`serde_json` is already in the root lock) and an admitted SHA-1 implementation so that `fuzz_seeds` retains the existing corpus filename mapping, both requested in (`alg:testing:shared-root-request`); no dependency is silently selected here. The `test-support` selections below express the testing design; they are not an admission result or a claim that the current root manifests already select them (`cav:testing:design-development-admission`), (`dec:testing:design-tools`).

**Definition (Consumer descriptor)** · `def:testing:shared-consumer` The verification crate exports the following ordinary Rust API without a product dependency. `consumers()` contains only introduced, reviewed manifests; every path is repository-relative and includes a consumer-local lock. Adding an absent or unbuilt consumer is a setup failure, not a passing witness. Profiles name separate debug and release selections (`def:testing:design-consumer`).

**Decision (Derived traits)** · `dec:testing:shared-derives` Every public type in this interface derives `Debug`, because the workspace lint policy denies a missing Debug implementation (`rule:testing:lint-contract`), (`tab:testing:clippy`). `Vector`, `Expected`, `Field`, `Site`, `Event`, `EventKind`, `Profile` and `Consumer` hold only static references and plain values and also derive `Clone`, `Copy`, `PartialEq` and `Eq`; `SetupFailure`, `Finding`, `Coverage` and `Inspection` derive `Clone`, `PartialEq` and `Eq`. Equality lets a case compare traces and findings directly, as the account controls compare equal primitive traces (`verif:testing:design-account-controls`).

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

**Procedure (Literal crate)** · `alg:testing:shared-fixtures` Put the record declarations and module exports in `testing/fixtures/src/lib.rs`; put the independently checked static row arrays in `testing/fixtures/src/{cbor,text,names,graphql}.rs`, with text submodules if the corpus needs separation. When moving the RFC corpus from the interchange test home, preserve each row's bytes, diagnostic, canonical/refusal split, reason and source citation. The existing rows carry no identifier field, so give each moved row a stable `id` and record the row-to-`id` correspondence for review. A canonical row carries `Expected::Bytes` equal to its `input`, and a noncanonical row carries a refusal or a different canonical form. Keep the CDDL prelude's production inclusion at its own source path. A row is added only when its identifier, edition, source and expected primitive bytes have been independently fixed; a provisional retrieval identity stays outside the published array (`dec:testing:design-vectors`), (`rule:testing:independent-expectations`).

**Procedure (Verification crate)** · `alg:testing:shared-verification` Put the descriptor API and roster in `testing/verification/src/lib.rs` and the four target implementations in `testing/verification/tests/{feature_graphs,consumer_compilation,prohibited_token,fuzz_seeds}.rs`. The crate uses standard-library process capture and Cargo metadata for named selections; it does not duplicate Cargo resolution or add a general source/admission parser. The six detached consumer roots live under `testing/verification/consumers/{cddl-serde,sdl-serde,rules-records,input-derive,manual-execution,facade-execution}/`, each with its own manifest and lock, but only actual introduced consumers enter `consumers()` (`dec:testing:design-verification`), (`tab:testing:design-consumers`).

**Procedure (Actual graphs)** · `alg:testing:shared-graphs` For each selected descriptor and lower package test selection, run locked offline Cargo metadata with the descriptor's default/explicit features, target and profile context. Parse resolved package and dependency edges, including normal, development, build, target and forwarded-feature edges; reject malformed/missing metadata as setup failure. Assert only the descriptor's advertised `absent_packages` against the actual selected closure, and cite the consumer whose absence is promised. Do not infer independence from an all-features graph or a manifest text search (`dec:testing:design-verification`), (`expl:testing:feature-guard`).

**Procedure (Compilation witnesses)** · `alg:testing:shared-compilation` The `consumer_compilation` target runs explicitly named successful neighbours and rejecting type, lifetime, mutation and binding cases through captured Cargo subprocesses. Give each child a distinct temporary `CARGO_TARGET_DIR` outside the parent's lock, an explicit manifest, feature set and locked offline mode. For a rejecting case require a nonzero compiler result and the expected diagnostic category tied to the case; a missing tool, dependency, target or unrelated failure is setup failure. Successful neighbours must compile with the corresponding public selection. Keep source examples in their consumer's exclusive test leaves and the descriptors in the verification crate (`dec:testing:design-verification`), (`expl:testing:cargo-consumers`).

**Procedure (Tracked-byte guard)** · `alg:testing:shared-prohibited-token` The `prohibited_token` target runs from the repository root, invokes `git ls-files --cached -z`, and rejects a failed Git command, malformed NUL stream, unreadable tracked path or empty inventory. For each tracked regular file read its raw bytes; for a tracked symlink scan the symlink target bytes without following it. Search byte windows for the six-byte sequence `[0x3c, 0x63, 0x68, 0x61, 0x72, 0x3e]`, report every matching repository-relative path, and fail if any match occurs. Do not decode content, filter by extension, ignore documentation or inspect untracked files. Unit controls cover a clean byte string, a match in content with no line terminator, a binary match, a symlink target match and an unreadable-path/setup failure. This single literal scan supplies the successor documentation selection's tracked-token evidence; it does not decide which entry steps a change selects (`dec:testing:design-verification`), (`dec:testing:documentation-selection`), (`rule:practice:documentation-verification`).

**Procedure (Corpus preparation)** · `alg:testing:shared-fuzz-seeds` The `fuzz_seeds` target replaces `packages/interchange/fuzz/seed.sh` without changing its mapping. For every row of `cbor::vectors()` moved from a `valid_canonical` row of `packages/interchange/tests/corpus/rfc8949-vectors.json`, which carries `Expected::Bytes` equal to its `input`, write its `input` bytes under both `packages/interchange/fuzz/corpus/decode_canonical/` and `packages/interchange/fuzz/corpus/accept_document/`, naming each file by the lowercase SHA-1 hex digest of those bytes; noncanonical rows do not seed either target. Copy each `packages/cddl-serde/tests/corpus/rfc8610-appendix-h/*.cddl` and `packages/cddl-serde/tests/corpus/rfc8610-appendix-d-prelude.cddl` verbatim, preserving its basename, under `packages/interchange/fuzz/corpus/cddl_parse/`. Before the script retires, the Rust preparation and the script must produce the same file names and bytes from the same tree, which shows that the moved rows reproduce the old canonical selection exactly. Fail on missing source, collision with different bytes, write failure or a read-back mismatch. This prepares inputs for separate commissioned campaigns; running it does not run a fuzz campaign or prove a fuzz target (`alg:testing:fuzz-commands`), (`dec:testing:design-verification`).

## Accounting, trace and cases · `sec:testing:shared-evidence`

**Argument (Owner-local accounting)** · `arg:testing:shared-accounting` Static fixture access and metadata inspection spend no product allowance. The codec owner's recorder observes real account admission and allocation at the boundary, with preallocated trace capacity and no authority to grant work. Allocation failure is injected after the real admission request; a latched refusal prevents later productive calls, while retained close uses the product's prepaid reservation. The complete account primitive sequence and ownership on failure await the accepted allowance guide; no shared fixture type substitutes for that account (`alg:testing:allowance-witness`), (`dec:execution:account-cleanup-reservation`), (`cav:testing:shared-account-unresolved`).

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

**Requirement (Index becomes true with code)** · `req:testing:shared-index` The code change populates, and its review checks against the tree, the full index required by (`rule:testing:test-file-index`): every integration source, support file, inline unit-test module, doctest-bearing public module, benchmark mirror and fuzz target has a concrete path, owning package, grounds, support used, selected features/profile and disposition. The rows below specify new shared files and are requirements until those files and their Cargo selections exist. Existing files are retained in the completed index rather than silently displaced by this guide; deferred tests link to the completion/backlog record and do not invent a file (`rule:testing:test-file-index`), (`rule:practice:completion-record`).

|Required path|Owner and grounds|Support; selection|Disposition|
|-------------|-----------------|------------------|-----------|
|`testing/fixtures/src/lib.rs` and `src/{cbor,text,names,graphql}.rs`|Fixture crate; literal provenance (`def:testing:design-vector`)|No product imports; selected by direct development users|Focused changed-path evidence.|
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

**Procedure (Root and admission edits)** · `alg:testing:shared-root-request` The harness integrator adds `testing/fixtures` and `testing/verification` to root `[workspace].members`, adds only admitted workspace dependencies and resolves `Cargo.lock` once for the combined manifest tree. Before the verification crate lands, it asks the dependency-admission record owner to admit, and then joins, that crate's development edges: the fixture crate, a JSON reader for Cargo metadata output and a SHA-1 implementation for seed names. It records ownership of both crate paths in `.linter/owners.toml` and the associated root-file admission/configuration/lock join before adding the crates. It keeps both crates unpublished, makes no product crate depend normally on either, and adds exact `test-support` feature forwarding only at the package manifest whose real support needs it. `docs/testing.md` receives the completed index when code makes each row true; `CONTRIBUTING.md` and relevant package READMEs link the guide only when their documentation owners update navigation (`cav:testing:design-development-admission`), (`dec:testing:design-files`), (`rule:testing:shared-file-owner`).

**Procedure (Fixture edits)** · `alg:testing:shared-fixture-request` The fixture owner creates `testing/fixtures/Cargo.toml` with `name = "pn-transport-test-fixtures"`, `publish = false`, library root `src/lib.rs` and no product, runtime or testkit dependencies; it creates the static record/module roster described in (`alg:testing:shared-fixtures`). Semantic package owners supply independently reviewed literal rows and expected results, including the RFC corpus migration; the fixture owner integrates exports without calculating expectations from product code (`dec:testing:design-files`), (`rule:testing:independent-expectations`).

**Procedure (Verification edits)** · `alg:testing:shared-verification-request` The verification owner creates `testing/verification/Cargo.toml` with `name = "pn-transport-verification"`, `publish = false`, library root `src/lib.rs`, four explicit `[[test]]` targets named `feature_graphs`, `consumer_compilation`, `prohibited_token` and `fuzz_seeds` at their corresponding `tests/*.rs` paths, no product dependency, and only the development edges admitted under (`alg:testing:shared-root-request`). It owns the target sources, shared descriptors, and each introduced detached consumer's `Cargo.toml`, `Cargo.lock` and `src/lib.rs`; semantic case leaves come from their package owners. The harness integrator joins the admitted lock; no unintroduced consumer is advertised as passing (`dec:testing:design-verification`), (`dec:testing:design-files`).

**Procedure (Package edits)** · `alg:testing:shared-package-request` The codec/account owner extends its existing `packages/cbor-serde/src/test_support.rs` recorder and package manifest rather than adding another allocator hook; it supplies the first exact `Site`, `Event`, `Trace`, `SetupFailure`, `Inspection`, `AccountProbe` and `AllocationPlan` implementation after the allowance contract is accepted. The package's integration owner adds the fixture as a development dependency and selects `test-support` on the exact owned tests. When `fuzz_seeds` reproduces the script's output, the interchange package owner removes `packages/interchange/fuzz/seed.sh` and replaces the seeding comment in `packages/interchange/fuzz/Cargo.toml` with the exact `cargo +nightly test -p pn-transport-verification --test fuzz_seeds --offline --locked --profile gate` command. Later package owners add local event and inspection adapters with their first real semantic use, and submit their concrete path/case/index rows to the harness integrator, which owns this guide and its index (`dec:testing:design-files`), (`sig:testing:design-account`), (`dec:testing:design-inspection`), (`rule:testing:shared-file-owner`).

## Compatibility, conditions and examination · `sec:testing:shared-closure`

**Argument (No public product change)** · `arg:testing:shared-compatibility` The two new crates are development-only and unpublished, and `test-support` remains non-default. Existing product bytes, error identity and allowance semantics are owned by their production guides. The corpus move preserves row provenance and old editions; new retrieval rows wait for allocated identifiers. A registry or publication act requires its own package and migration disposition, not a passing fixture target (`dec:testing:design-vectors`), (`sig:testing:design-migration`), (`rule:compatibility:one-meaning-per-identifier`).

**Open Question (Provider joins)** · `open:testing:shared-providers` The allowance/account design owner must settle the accepted `docs/guides/allowance-extents.md` Interface contract and exact account types, transfers and failure ownership before account-dependent implementation. The tool-admission owner and the harness integrator must land the admission portion of `docs/guides/testing-tools.md`, with qualified tool versions, development-crate/root admission and the verification crate's development edges, before shared manifest landing. The fixture/verification owners then join their declarations and selected commands to those exact revisions; a changed provider signature returns to its owner and affected consumers (`cav:testing:shared-account-unresolved`), (`cav:testing:shared-tools-unresolved`), (`crit:practice:finished-set`).

**Open Question (Semantic rows)** · `open:testing:shared-semantic-rows` The retrieval design owner must fix the edition-qualified identifier roster before its GraphQL fixture array is added. Each semantic package owner supplies precise vector IDs, assertion predicates, broken controls and index entries with its first real use. The execution/storage owner supplies actual manual and memory-model evidence before its storage claim, and the migration owner supplies the final public consumer and registry disposition; none is inferred from this guide's static data (`dec:testing:design-vectors`), (`dec:testing:design-guide`), (`verif:testing:design-storage`).

**Criterion (Separate examinations)** · `crit:testing:shared-examination` The guide's independent examination checks its contracts and arguments under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`); the status entry records that result by commit id and label. The later code examination checks actual sources, provider joins, selected gate/release commands, literal provenance, deliberate broken controls and the complete test-file index on its own tree. A guide record establishes no passing code result, and a code result is not a public release or migration notice (`rule:practice:completion-record`), (`crit:practice:finished-set`).
