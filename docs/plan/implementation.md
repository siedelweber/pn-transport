# Existing implementation · `guide:practice:existing-implementation-inventory`

**Fact (Implementation evidence basis)** · `fact:practice:implementation-evidence-basis` Unless a fact names its own reading revision, this inventory reads commit `6f0ec70c8337f23ccbbc23ad97266a1b16a8b6bb`. Paths establish declarations or retained source, not a passing build or conformance. Existing implementation evidence remains limited to the predicates it actually checks; retained extraction, canonical-envelope and parser accounts apply only within their stated scopes, and contrary implementation behavior is a gap against the target contract (`[CONCEPT-dec:transport:basis-precedence]`), (`[RECORDS-dec:practice:moved-crates]`).

**Fact (Existing account exhaustion carrier)** · `fact:practice:existing-account-exhaustion-carrier` At commit `fdcd1855c5a2c9f296606cff0e6820a4700e9389`, packages/cbor-serde/src/account.rs defines the existing account and its exhaustion carrier, `Exhaustion`, carried by `OperationFailure::Exhausted`. This establishes existing account material; it does not establish the question-level account of (`[DESIGN-spec:execution:question-account-design]`), or qualification against it or against (`[DESIGN-spec:operation:complete-operations]`).

**Fact (Retained testing material)** · `fact:practice:retained-testing-material` testing/fixtures/src/lib.rs defines the primitive Vector carrier, with case material in testing/fixtures/src/cbor.rs and names.rs. These are existing reuse candidates under (`[DESIGN-dec:testing:literal-fixtures]`), not proof of qualified facility fixtures. An existing account recorder exposing events does not establish compatibility with the question protocol; no recorder is qualified by this inventory, and the required observation boundary remains (`[DESIGN-def:testing:control-observation]`), (`[DESIGN-open:testing:facility-support-bindings]`).

**Table (Retained package testing material)** · `tab:practice:retained-package-testing` At commit `514281d881e45e77cda4b63051ee19e593005055`, the retained package test inventory below identifies source material, not passing results or qualification against the target designs; target precedence remains (`[CONCEPT-dec:transport:basis-precedence]`). The reuse observations and work are recorded in (`fact:practice:support-interface-work`).

|Owner|Tests and support present|
|-----|-------------------------|
|`pn-cbor-serde`|`tests/{codec,completion,profiles,ref_word,shapes,validation}.rs`; encode/decode budget tests and value-budget tests; `src/test_support.rs` behind `test-support`|
|`pn-cddl-serde`|`tests/schema_values.rs`; lexer, parser, printer, comments, resolver, schema and publication unit tests; RFC grammar/prelude/examples corpus|
|`pn-document`|`tests/{native,declarations}.rs`, native-reference hex; unit evidence in binding, evidence, evaluation, regexp/oracle, names, rows, publication, storage and stream sealing|
|`pn-document-derive`|Inline codec, document and envelope expansion tests; generated contracts exercised in consuming packages and compile-fail documentation|
|`pn-envelope`|`tests/{inclusion,declarations,declarations_release}.rs`; registry, cases, labels, versions, acceptance, theory, reader and declaration-evidence unit tests; property regression data|
|`pn-hash`|`tests/{protocol,std_adapter,ordinary_vectors}.rs`; supplied backend tests|
|`pn-interchange`|`tests/{benchmark_correctness,companion,deterministic_encoding,documents,integration,labels,prefix,properties,public,registry,restraint,satisfaction,theories,transport,vectors,versions}.rs`; `tests/support/{mod,benchmark_workloads,transport_workloads}.rs`; benches `foundation` and `workload-transport`|
|`pn-graphql-cbor`|`tests/bounds.rs`; lexical, graph and expansion unit tests; detached `tests/reexport-consumer` with manifest and lock|
|Fuzz and documentation|`packages/interchange/fuzz` has `decode_canonical`, `cddl_parse`, `accept_document`, a lock and seed script; package rustdoc examples are selected separately|

**Fact (Existing parser helper)** · `fact:practice:existing-parser-helper` packages/graphql-cbor/src/lib.rs contains the bounded helper and re-exports async_graphql_parser, packages/graphql-cbor/Cargo.toml declares that dependency, and packages/graphql-cbor/tests/reexport-consumer holds the re-export consumer. This establishes existing parser material, not the designed Rules or accounting interface; the public-surface qualification gap remains (`fact:practice:public-support-qualification-work`). At commit `7b58ad6828086655068455bd5ec2da45cf29f306`, the GraphQL CBOR manifest selects the upstream parser for this bounded helper, and GraphQL CBOR exports upstream parser types (`sig:graphql:parser-api`); that selection does not establish the owned serving interface or the facility-owned public vocabulary (`[DESIGN-dec:compatibility:public-owner-exports]`), (`[DESIGN-cav:compatibility:public-excluded-exports]`). The existing bounded helper keeps local limits and a one-operation route; its counters and refusals do not establish full Rules entry dispositions (`[DESIGN-cav:graphql:rules-admission-scope]`).

**Table (Declared workspace packages)** · `tab:practice:declared-workspace-packages` Cargo.toml declares the following nine workspace members. Each row's manifest supplies its package name; optional dependencies and feature selections do not by themselves establish an available or tested interface. At commit `7b58ad6828086655068455bd5ec2da45cf29f306`, the eight product members are the eight package rows below; SDL Serde, owned execution and GraphQL generation have no workspace members. The lower packages exist, while the SDL, execution and generation homes of (`[DESIGN-dec:compatibility:public-homes]`) remain new homes; allocated public names do not establish implementation readiness.

|Manifest|Declared package|
|--------|----------------|
|packages/cbor-serde/Cargo.toml|pn-cbor-serde|
|packages/cddl-serde/Cargo.toml|pn-cddl-serde|
|packages/document/Cargo.toml|pn-document|
|packages/document-derive/Cargo.toml|pn-document-derive|
|packages/envelope/Cargo.toml|pn-envelope|
|packages/interchange/Cargo.toml|pn-interchange|
|packages/hash/Cargo.toml|pn-hash|
|packages/graphql-cbor/Cargo.toml|pn-graphql-cbor|
|testing/fixtures/Cargo.toml|pn-transport-test-fixtures|

**Table (Package homes)** · `tab:practice:package-homes` These are source-home and ownership duties, not an inventory of implemented packages.

|Home|Duty|
|----|----|
|testing/verification/|Keep the verification package under PNTRANSPORT as a development member.|
|testing/fixtures/|Keep the fixture development crate under PNTRANSPORT.|
|packages/operation-account/|Give the operation-account package its own code-home partition.|
|packages/sdl-serde/|Place the SDL package here.|
|packages/graphql-execution/|Place the execution package here.|
|packages/graphql-derive/|Place the GraphQL derive package here.|
|Repository testing records|Keep records under adr/ with RECORDS and plan records under docs/plan/ with PLAN.|

**Fact (Declared dependency sources)** · `fact:practice:declared-dependency-sources` Cargo.toml declares registry dependencies including async-graphql-parser =7.2.1, blake3 1.8.8 and serde_core 1.0.229, with their feature requests; regexml is pinned to Git revision 3f9fe69c2d6364087409caac7aacee6d56b17f92 and pn-common support to 887b5d9d01ed853dc193c90a5214309453603b68. These are manifest requirements, not a report of all resolved versions or fresh dependency admission; Cargo.lock and the retained admission records have their separate evidence scopes (`[RECORDS-tab:extraction:direct-registry]`), (`[RECORDS-fact:extraction:registry-admission]`). The public-boundary account at commit `7b58ad6828086655068455bd5ec2da45cf29f306` identifies the retained regular-expression fork governed by (`[RECORDS-rule:vendor:regexml]`) and the engine bumpalo fork whose witness is specified by (`[DESIGN-verif:execution:engine-allocator-ownership]`) as the dependencies awaiting registry publication names in (`open:compatibility:public-fork-packages`); this identifies the dependencies, not publication readiness. At commit `3a6a15c313f40528137bb2c0e882f9eb44b8d2a1`, docs/design/transport-engine-storage.md recorded upstream object `482e18d57f386fe3e0ecabc08ee448b561a14239` as the integration branch base, with no later upstream commit merged or rebased. It recorded upstream `1c58f6a3dd319a2e41d1a7a0a07c5f0580f26b73` as replacing the arena box with the standard box and `ad77b9d5f97d3a8cd89eba31cf0761b7a6d94b8f` as removing typed allocation methods. Its recorded evidence reads: A bumpalo audit covers `482e18d57f386fe3e0ecabc08ee448b561a14239` (3.21.0), and a separate static comparison applied its findings to the v3.20.4 release object `9b301879f9c53ea2403d474187668fc1a46f3a1c`: it found the emplacement and raw-checkpoint defects absent there, and the allocation-limit regression, the nightly-only allocator integration and the arena-box pinning defect present. The same source recorded fixed-frame witness evidence against `4532eb990f3945c18e582718a7e1559366e5b85b`, without established identity to integration tree `c207d07`, and named Rust 1.100 as a target rather than a compiler result. These are retained reports, not a new source audit or execution result (`[DESIGN-verif:execution:engine-allocator-ownership]`), (`[DESIGN-cav:execution:engine-lifetime-evidence]`). No exact correction object for the named allocation-limit fix is supplied by that account; its semantics and source correspondence remain unestablished here. The allocator selected to satisfy (`[DESIGN-req:execution:engine-allocator-ownership]`) is that engine bumpalo fork: the `ArenaParent<'run, T>` and `ArenaParent::leak` of (`[DESIGN-def:execution:engine-arena-parent]`) are its `bumpalo::boxed::Box<'run, T>` and `Box::leak`, and the design's `Arena` and `ExclusiveArena<'run>` are its `Bump` arena and `ExclusiveBump<'run>` handle. At commit `19c6b5c50b83b3eebbefb8760c031c78844ffdb8`, packages/hash/Cargo.toml selects the optional blake3 dependency inherited from Cargo.toml, and packages/hash/src/backend.rs constructs `blake3::Hasher::new()` for the supplied BLAKE3 implementation of (`[CONCEPT-def:transport:blake3-specification]`); these paths identify the selected implementation, not evidence of conformance.

**Fact (Common testing support use)** · `fact:practice:common-testing-use` At commit `514281d881e45e77cda4b63051ee19e593005055`, Cargo.toml pins pn-testkit and cli-common to pn-common revision `887b5d9d01ed853dc193c90a5214309453603b68`; the CBOR, document and interchange manifests declare pn-testkit as development support, and CBOR declares cli-common with observation-test-hook. packages/interchange/tests/vectors.rs uses `pn_testkit::Case` and `run`; packages/cbor-serde/tests/validation.rs uses the observation hook. The source inspection recorded in adr/016-testing-policy-transition.md at this commit reports that the admitted provider supplies named case/implementation runs with durations, Seeded, FaultPlan, a property configuration helper and metadata-rooted runtime paths, with observation-test-hook enabling pn-environment-context/test-support. pn-common's source is not part of this repository, so those provider-interface observations are retained reports, not a fresh provider inspection. No transport semantics, controlled futures, storage qualification or assertion oracle is supplied by this inventory (`[RECORDS-fact:extraction:common-admission]`), (`[PRACTICE-rule:practice:transport-support-placement]`). The source account at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27` attributes its all-dependency-kind exclusion of consumer dependencies and build/test inputs to pn-common's "One-way support boundary"; that attribution is a retained report, not a newly read provider contract. Reported Case, run, Seeded and FaultPlan availability remains bounded by this inventory's existing provenance.

**Fact (Testing reference inventory)** · `fact:practice:testing-reference-inventory` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/016-testing-policy-transition.md records the following outside-example inspection: The outside example is [github.com/da2ce7/torrust-index, packages/mudlark, branch 20261203_mudlark_2_0, commit e1616f93](https://github.com/da2ce7/torrust-index/tree/e1616f93/packages/mudlark). Its `docs/testing.md`, `src/testing/`, `tests/support/`, `src/invariants.rs`, integration targets and testing-related ADRs are examples of structure, not pn-transport authority. No code or prose from that AGPL-licensed project is proposed for incorporation (`[CONCEPT-dec:transport:basis-precedence]`), (`[PRACTICE-cav:practice:citation-and-adoption]`). This is retained inspection provenance, not a fresh inspection or incorporation of outside code, prose or policy.

**Fact (Reported property configuration)** · `fact:practice:reported-property-configuration` At commit `514281d881e45e77cda4b63051ee19e593005055`, adr/016-testing-policy-transition.md records this observation: "`pn-testkit::property_config` preserves proptest's environment-reading default and replaces persistence; its documentation expects the gate to supply replay settings. The current cleared entry does not supply that complete property configuration, and retained property sites also bypass this helper." This preserves the record's observation, not a conclusion that the admitted helper still has or no longer has that gap. pn-common's source is not part of this repository. packages/cbor-serde/tests/validation.rs constructs a local TestRunner with `RngSeed::Fixed(731)` and `..Config::default()`, then generates 4096 cases; this path bypasses the common helper and does not by itself establish complete replay configuration (`[PRACTICE-rule:practice:replay-fixture-arrangements]`).

**Fact (Interchange manifest relations)** · `fact:practice:interchange-manifest-relations` At commit `7b58ad6828086655068455bd5ec2da45cf29f306`, packages/interchange/Cargo.toml declares dependencies on CBOR, document and envelope and has no feature table; root Cargo.toml supplies workspace membership. These are manifest facts, not interface readiness; source partitions remain recorded in (`[RECORDS-dec:practice:code-home]`), separately from the public homes of (`[DESIGN-dec:compatibility:public-homes]`).

**Fact (Existing exports awaiting qualification)** · `fact:practice:existing-public-exports` The public-boundary account at commit `7b58ad6828086655068455bd5ec2da45cf29f306` reports facade root exports `TransportMessage`, `ResponseView`, `write_transport_response`, `CanonicalUsage`, `EncodingUsage`, `TransportLimits` and `TransportUsage`, and Rust ordering, equality, copying, hashing and debug-formatting traits on pn-cbor-serde's `Value` that no facility has qualified. These are the existing exports excluded from or conditional on qualification for the designed surface (`[DESIGN-cav:compatibility:public-excluded-exports]`), (`[DESIGN-cav:compatibility:public-plain-operation-scope]`); this inventory supplies no additional qualification evidence.

**Fact (Reported engine ledger witness)** · `fact:practice:engine-ledger-witness-inventory` The storage account at commit `7b58ad6828086655068455bd5ec2da45cf29f306` selects global pinned futures and arena boxes of the bumpalo fork based on upstream object `482e18d57f386fe3e0ecabc08ee448b561a14239`, with default private lending and opt-in engine-unsafe-free dropless storage (`[DESIGN-dec:execution:engine-parent-lending]`), (`[DESIGN-dec:execution:engine-dropless-parents]`). It reports `engine-ledger-witness` at commit `dfe5d6e0a9099695e5362593bb360e9ca173133d`, built against bumpalo commit `fc0704817d415b2ae2735a3d76bd8aa67e920546`, using the fork's safe erasure functions and supplying scoped ledger evidence, not completion of the manual production gate. Its handwritten `ParentFamily` has `type Of<'run>` and `fn shorten<'long: 'short, 'short>(&'short Self::Of<'long>) -> &'short Self::Of<'short>` with identity body `parent`; the account reports that covariant types compile and an invariant family fails at that body, while generated registration and a generic adapter are not shown. Fixed-frame borrows and forgotten-owner Miri cases do not establish dynamic parent installation, whole-session migration, settlement transfer or iterative dependent destruction. These are the reported witnesses and limits of (`[DESIGN-cav:execution:engine-lifetime-evidence]`), not new test results.

**Fact (Existing regexp evaluator seam)** · `fact:practice:existing-regexp-evaluator-seam` At commit `7b58ad6828086655068455bd5ec2da45cf29f306`, the adapter account describes the CDDL regexp service as using the evaluator's existing regex seam. That construction remains described by (`dec:xchg:regexp-engine`); the service's XSD membership meaning and qualification remain (`[DESIGN-dec:adapters:xsd-membership]`), (`[DESIGN-dec:adapters:closed-pattern]`). No source admission or historical examination is counted as service qualification here.

**Fact (Hand-specified retrieval carriers)** · `fact:practice:hand-specified-retrieval-carriers` At commit `7b58ad6828086655068455bd5ec2da45cf29f306`, the retrieval design describes the common tail and SDL as hand-specified; its generated digest fixtures require independent checking. This records the stated construction, not completed fixture qualification (`[DESIGN-dec:graphql:retrieval-carrier-publication]`).

**Table (Reported node parser mappings)** · `tab:practice:reported-node-parser-mappings` The parser account at commit `7b58ad6828086655068455bd5ec2da45cf29f306` reports the following node call-boundary mappings for (`tab:graphql:refusals`). They are consumer integration descriptions, not library message classes or newly checked behavior; the consumer amendment remains its own policy.

|Library cause|Current consumer mapping|
|-------------|------------------------|
|LexicalSyntax, ParserSyntax|Malformed, null ceiling|
|ParserDepth, DefaultDocument|Unsupported, null ceiling|
|Limit(SourceBytes, Tokens, SourceNesting, SelectionDepth, RootSelections, Fields, Aliases, FragmentWork)|Unsupported with the corresponding declared ceiling key|
|OperationSelection, MissingFragment, FragmentCycle, GraphWalkLimit|Invalid, null ceiling|
|Allocation|ResourceLimit, null ceiling|

**Fact (Declared verification arrangements)** · `fact:practice:declared-verification-arrangements` Cargo.toml excludes packages/interchange/fuzz from the workspace, declares shared Rust and Clippy lint settings, and defines release-debug and gate profiles; the gate profile enables debug assertions and overflow checks. These are configuration facts, not evidence that any profile ran. ci/check.sh is the repository check script; its invocation and operative standing remain with CONTRIBUTING.md and (`[RECORDS-cav:testing:adoption-scope]`). No test result or package conformance is claimed here.

**Fact (Reported lint conversion inventory)** · `fact:practice:reported-lint-conversion-inventory` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/016-testing-policy-transition.md records 35 retained allow sites, including emitted macro attributes, for conversion to justified expectations or removal of unnecessary suppressions. This is the inventory reported by that record at that commit, not a new source-site census or evidence that conversion or lint qualification has run (`[PRACTICE-rule:practice:lint-contract]`).

**Explanation (Historical discipline controls)** · `expl:testing:discipline-controls` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/016-testing-policy-transition.md records the checker self-controls in (`tab:testing:discipline-controls`) as an inventory for retirement with that checker, not future product cases. The roster identifies historical control subjects, not a fresh run or a result under replacement predicates. Retirement remains conditional on (`[RECORDS-cav:testing:adoption-scope]`); the small token witness and replacement responsibilities stand in (`expl:testing:discipline`), (`tab:testing:discipline`).

**Table (Historical discipline-control inventory)** · `tab:testing:discipline-controls` This is the case inventory reported in adr/016-testing-policy-transition.md at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`; it claims no execution or retirement (`expl:testing:discipline-controls`).

|Family|Existing cases|
|------|--------------|
|Sources/configuration|Consumer Git; SSH source spelling; reverse target normal/dev/build; other regex revision; external path; patch; replace; source replacement; paths override; external literal include; uncontrolled output; symlink escape.|
|Locks/codec graph|Admitted and unknown registry; admitted fuzz lock, changed source/checksum; admitted GraphQL graph, injected upstream CBOR feature and independent CBOR crate.|
|Reverse edges|Foreign direct/transitive/development/build edges to local members.|
|Facade positive copies|Baseline, comments, whitespace, inline workspace inheritance and unconditional extern alloc.|
|Facade layout negatives|Library name; manifest/metadata binaries; manifest/metadata Rust floor; explicit instead of inherited edition.|
|Dependency negatives|Extra/optional/aliased edge; package field; optional metadata; forbidden dev/target-member dependency; features; defaults.|
|Value negatives|Non-exhaustive before/after derive or above docs; added/deleted variant; changed payload; conditional enum/variant.|
|Std negatives|Added feature; direct/conditional/nested no_std; conditional extern alloc.|

**Fact (Held launcher controls)** · `fact:testing:launcher-controls` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/016-testing-policy-transition.md carries the following material, held for the guide or outstanding construction work without adopting its proposals or asserting execution: "The existing settings controls cover ten Cargo-home refusals; four toolchain-directory refusals; missing/non-executable cases for six tools; five symlink refusals; four rustup-home refusals; and four linter refusals. Their cases include empty/relative/missing/unsearchable/unwritable paths, containment relative to the filesystem root, home, ancestors, checkout and output, unbound absolute targets, relative escape, excessive hops and final resolved escape. All retire with the options. They do not prove compiler behavior or actual successful isolation; the estate owns qualification of its replacement environment (`tab:testing:launcher`), (`[CONCEPT-cav:testing:mock-evidence]`)." Its retirement and invocation instructions remain conditional on (`[RECORDS-cav:testing:adoption-scope]`).

**Fact (Interchange codec evidence basis)** · `fact:practice:interchange-codec-evidence-basis` The following scoped codec-carriage account and bounded-transport observation are read from adr/010-interchange-design.md at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`. Their built-subset and conformance-gap statements report that revision, not a new inspection or execution. The cited concept/design contracts retain authority over guarantees, and (`[RECORDS-dec:extraction:invariant-adoption]`) retains the amendment's implementation-scoped adoption. Moving the account changes no obligation or evidence identity.

**Amendment (Codec carriage)** · `amend:xchg:codec-carriage` Faithful codec handling uses shared grammar and bounds machinery without changing producer order or shape or declaring strict membership from a successful transport decode. Named embedded documents retain their bytes and own forms. The current general serde route and attribute are built subsets; dynamic order, richer admitted values and all-work accounting still need conformance work (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:cbor:native-value-distinctions]`), (`[DESIGN-rule:composition:named-child-carriage]`), (`[RECORDS-dec:extraction:invariant-adoption]`).

**Verification (Bounded transport reader)** · `verif:xchg:bounded-transport` The existing strict/transport controls witness grammar-policy selection and charging at the decoder's reservation and work sites. They do not establish faithful response order, rich scalar admission or a bound on all library work; text-key sorting and uncounted observation remain gaps. Embedded-byte controls prove only their stated retained-byte property (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:cbor:native-value-distinctions]`), (`[DESIGN-rule:graphql:collected-response-order]`), (`[DESIGN-rule:execution:counted-library-work]`).

**Fact (Interchange dependency provenance)** · `fact:practice:interchange-dependency-provenance` The dependency inventory and documentation observations below are read from adr/010-interchange-design.md at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`. They retain their historical selection and inspection scope, not fresh admission, provider inspection or execution evidence. A reported built subset does not admit a wider consumer or build-host closure (`[RECORDS-dec:xchg:refused-dependencies]`).

**Table (Dependencies)** · `tab:xchg:dependencies` The original version figures record the selection reviewed on 2026-08-20; later rows retain their admitting evidence. The designed package responsibilities and new build-host edges are (`dec:xchg:crate-layout`), whose consumer selections require dated review under (`[PEERNETWORK-rule:decomposition:stable-dependencies]`) and fresh entry evidence. No recorded version or workspace presence admits the new derive execution.

|Crate|Version|Kind|Role|
|-----|-------|----|----|
|thiserror|2.0.20|runtime|the derive behind owned error enums of (`sig:xchg:error-taxonomy`); pure slice errors use handwritten implementations|
|regexml|0.2.2|runtime|the XSD-flavor engine of (`dec:xchg:regexp-engine`), behind the seam of (`dec:xchg:regexp-seam`) and nowhere else|
|serde_core|1.0.229, caret requirement|runtime, built CBOR serde feature|General/canonical event protocol; no defaults or requested features. The derived-shape mapping of (`sig:xchg:cbor-serde-api`) extends the built subset; serde and serde_derive for private wire forms require their separate consumer/build-host admission.|
|blake3|1.8.8, caret 1.x requirement|optional runtime, built pn-hash/blake3|Ordinary default implementation of the independent mirror, selected by each consumer for its own recipe; pn-document/naming selects the protocol only, with no keyed/derive-key use or duplicate backend. Existing reviewed defaults-disabled std request retained.|
|proptest|1.11.0|dev|the property obligations of (`tab:xchg:metatheorem-tests`)|
|cargo-fuzz, libfuzzer-sys, arbitrary|audit phase|dev|the fuzz targets of (`preview:xchg:fuzz-plan`), present in the detached nightly fuzz crate|

**Fact (Reported dependency observations)** · `fact:practice:interchange-dependency-observations` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/010-interchange-design.md reports the following documentation observations and implementation selections, quoted with its dashes rendered as hyphens and its former guard-requirement citation replaced by the target duties that carry it: "*thiserror.* Mandated rather than chosen: the repository's error discipline names it, and (`[RECORDS-req:xchg:workspace-discipline]`) carries the rule into this crate. The argument for it as a dependency is that it is a derive macro over `std::error::Error` with no runtime component and no presence in the public API - its own documentation states that it is "deliberately absent from public APIs, allowing seamless switching between handwritten and derived implementations without breaking changes" (docs.rs, 2026-08-20), so adopting it costs the crate's consumers nothing and abandoning it later would cost them nothing either (`[RECORDS-just:xchg:dependency-argument]`). *regexml.* R11 (`[RECORDS-tab:xchg:functional]`) establishes the need for an XSD-native engine for theory-supplied patterns. That it is this engine is justified by the standard the operator names - it implements the XSD flavor natively through `Regex::xsd`, which is what removes the translator a mainstream engine would need in front of it (`dec:xchg:regexp-engine`). It is a pure-Rust port of Saxon's engine tested against W3C's own `qt3tests`, its public surface reaching the crate only through the three methods of (`dec:xchg:regexp-seam`), and its price is the runtime characterization of (`[DESIGN-rule:execution:counted-library-work]`), (`[CONCEPT-inv:execution:exhaustion-cannot-masquerade-as-completion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`), (`[RECORDS-just:xchg:dependency-argument]`). *proptest.* The concept makes the metatheorems executable obligations (`[RECORDS-conv:xchg:metatheorems-as-tests]`), and every one of them is a universally quantified statement over generated structures - which is what a property-testing framework is for, and what a table of hand-written vectors cannot express. proptest over quickcheck for two documented reasons rather than by preference. First, shrinking: proptest describes itself as "Hypothesis-like property-based testing and shrinking" and derives shrinkers from the `Strategy` that generated a value, where quickcheck requires a hand-written `Arbitrary::shrink` per type - and a failing `Value` counterexample is worthless unshrunk, since the interesting ones are deep. Second, recursion: `Value` is a recursive type, and `Strategy::prop_recursive(depth, desired_size, expected_branch_size, recurse)` is the documented tool for "generate a recursive structure with `self` items as leaves" (docs.rs, 2026-08-20), with `proptest::collection` supplying the `vec` and `btree_map` strategies the `Array`, `Map`, and `Content` generators need. Both facts were read off the crate's own documentation rather than recalled (`[RECORDS-just:xchg:dependency-argument]`). The original selection refused four candidates. The built private bridge admitted serde_core alone. The designed derived profile of (`amend:xchg:document-structs`) additionally requires explicit admission of serde/serde_derive and the shared first-party macro's build-host closure; it does not admit a second CBOR crate or replace the complete Value model. The independent serde value model and the other three candidates remain refused. The private bridge has been retired; the evaluator lives in pn-document over the extracted notation leaves. Repository conventions live in pn-envelope, whose extraction admits neither derive nor profile closures. Public profiles, omission, references, allocation drivers and the codec attribute are built beside that private subset; the one-case structural and envelope procedural private-wire forms are built; broader forms remain designed. The original zero-runtime-dependency target described its original selection. The built pn-cbor-serde slice core has no dependency; serde selects serde_core and the codec attribute uses its separately admitted build-host code, while the explicit value compatibility feature retains its reviewed allocation, observation and error dependencies. pn-cddl-serde has its independent syntax/error closure and no CBOR edge. pn-document owns evaluation and regex execution; pn-envelope now contains the built repository conventions. The one-case map document derive and one-case key-zero/key-one/key-two envelope derive executions, without rows, are admitted by the consumer; broader forms and naming admissions remain owed. The hash protocol has no default dependency and its optional backend is selected above it under (`[RECORDS-fact:hash:features]`). Moving source does not admit these new consumer closures (`[RECORDS-dec:xchg:refused-dependencies]`)." These statements retain that source revision and its inspection dates; they are not new observations, grants or admissions (`fact:practice:interchange-dependency-provenance`).

**Fact (Interchange entry provenance)** · `fact:practice:interchange-entry-provenance` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/010-interchange-design.md records independent-review admission of the amended implementation entry and of the historical sequencing exception (`[RECORDS-amend:xchg:implementation-entry-admission]`), (`[RECORDS-amend:xchg:sequence-entry-admission]`). It records the original authoring history as unavailable in the tree and on the implementation machine. The implementation admission uses the retained corpus, source-counted Appendix A coverage, locked dependency review, adoption decisions and source-joined executable support; sequencing admission is review-based and claims no original authoring order or invented executable witness. These are recorded admissions at that source revision, not new reviews, runs or support for a later revision.

**Listing (Implementation Groups)** · `listing:xchg:implementation-groups` The recorded four-part decomposition implements (`[RECORDS-dec:xchg:slice-sequencing]`).

1. the CBOR core - `value`, `encode`, `decode`, with the RFC 8949 vectors and the unique-names property: a self-contained deliverable that depends on nothing else in the crate;
2. the envelope - `label`, `version`, `envelope`, with the bounded-determination property, at which point the crate is already useful to a consumer that only routes;
3. the description language - `cddl/` and `regexp`, the largest group by far;
4. registry and acceptance, with the remaining four metatheorem properties.

**Explanation (Implementation Groups, Context 2)** · `expl:xchg:slice-sequencing-context-2` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, adr/010-interchange-design.md records the following original construction arrangement, subject to (`[RECORDS-amend:xchg:adopted-artifact-entry]`): the implementation-group boundaries are the commit boundaries, since each group formerly left `bash ci/gate.sh` green and none of them lands half-built. The CBOR and envelope groups may be worked in parallel with the description-language group, which touches no file they touch - a claim the module map (`model:xchg:module-map`) makes checkable rather than hopeful, and the pre-drawn split lines of (`rem:xchg:split-lines`) are why it holds: the description language knows the `Value` type and nothing else about the core (`[RECORDS-dec:xchg:slice-sequencing]`).

**Fact (Consumer alias selection basis)** · `fact:practice:consumer-alias-selection-basis` The following Peer Network alias example is read from adr/010-interchange-design.md at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`. It records that consumer selection and its imported authority at that revision, not a universal transport selection, a new allocation or evidence of a current consumer execution. The stamp mechanism remains (`rule:xchg:stamp-relation`); the example retains the distinction between exact alias selection and the separate release-pair body-schema relation.

**Example (Peer Network alias selection)** · `ex:xchg:peer-network-alias` Under (`rule:xchg:stamp-relation`), peer-network-rs selects exact alias 0.0.0 for nominal major 1 under (`[PEERNETWORK-rule:xchg:pre-v1-selection]`); its final release pair has the separate body-schema relation of (`[PEERNETWORK-inv:interchange:initial-release-patch]`).

**Fact (Regexp characterization basis)** · `fact:practice:regexp-characterization-basis` At commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, packages/document/src/evaluation/regexp.rs records an unbounded anchored match of `(a+)+b` against thirty characters taking 761 seconds on 2026-08-21, with unanchored early exits previously masking the cost at microseconds. The current backtracking regexml seam uses OPS_BUDGET and deterministic pathological-corpus refusals; its recorded exposure is through deliberately acquired theories. These are bounded implementation observations, not a whole-library question-account bound, proof of benign cost or authenticity, or a new execution. Compilation and matching remain subject to (`[DESIGN-rule:execution:counted-library-work]`); exhaustion remains distinct from completed membership under (`[CONCEPT-inv:execution:exhaustion-cannot-masquerade-as-completion]`) and (`[DESIGN-rule:execution:distinct-exhaustion-error]`).

**Fact (Interchange implementation contract basis)** · `fact:practice:interchange-implementation-contract-basis` The following layout, data-language, envelope, theory, regexp, acceptance, error and sealed-document statements, including the complete sealed-document subsection, together with the dependency, test, rejected-alternative and artifact-evidence statements below are read from adr/010-interchange-design.md at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`. They retain their scoped implementation predicates, adoption and evidence limits; code listings describe the restricted interfaces, not the complete target library. Their original observations and inspection dates remain bounded to their stated sources. Relocation supplies no new execution, conformance finding or broader invariant adoption (`[RECORDS-dec:extraction:invariant-adoption]`). The canonical-only, fixed-width and host-policy assumptions describe the restricted implementation, not the complete target faithful values, self-describing names, runtime contracts or GraphQL rules and execution design.

## Crate layout · `sec:xchg:layout`

**Decision (Home and layout)** · `dec:xchg:crate-layout` The existing package homes implement parts of the foundation but do not prescribe a package for each concept. Their dependency direction must follow the transport ownership order; the fixed-width hash and reference APIs and the parser re-exports remain documented implementation gaps until replaced (`[DESIGN-rule:composition:minimal-hashing-contract]`), (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`), (`[DESIGN-rule:compatibility:directional-separately-useful-facilities]`).

**Model (Module map)** · `model:xchg:module-map`

**Explanation (Module Map, Context 1)** · `expl:xchg:module-map-context-1` The module map describes the existing implementation. It is not a second ownership contract: reference/name formats belong to documents and composition, hashing remains independent, and GraphQL rules precede execution. Changes to implementation placement preserve that direction without adding a parallel encoder or evaluator (`[DESIGN-rule:compatibility:directional-separately-useful-facilities]`).

**Remark (Split lines)** · `rem:xchg:split-lines` The designed extraction follows (`[RECORDS-dec:decomposition:foundation-edges]`): independent CBOR and CDDL notation libraries meet first in pn-document, which owns evaluation whole. Existing evaluation imports Value, canonical views and pattern execution, so a CDDL-owned generic walk is not retained beside a document binding. Existing fragment/inclusion/companion wrappers import ContentKey and NamespaceLabel and belong to pn-envelope; neutral syntax comparison and transformations belong to pn-cddl-serde. pn-interchange remains a facade, not a reverse dependency or second owner. The extraction, same-type facade and one-case declaration and publication routes are built; broader selection and naming remain designed.

## The data language · `sec:xchg:data-language`

**Signature (Value model)** · `sig:xchg:value-model` The public native value boundary carries every contract-admitted distinction, including byte strings, tags, big integers and exact decimals, and supports faithful dynamic shape and order. A checked deterministic representation is a separately declared use of those values. The existing exhaustive canonical Value type is a compatibility implementation, not proof of this full boundary (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:cbor:native-value-distinctions]`), (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`).

**Listing (Value Model Display 1)** · `listing:xchg:value-model-display-1` The Rust block gives the closed Value variants and wrappers under (`sig:xchg:value-model`).

```rust
/// A structure of the data language.
///
/// Every inhabitant has exactly one name ([`Value::to_canonical_bytes`]),
/// and byte equality of names decides equality of structures.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    /// Major type 0: an integer in `[0, 2^64)`.
    Unsigned(u64),
    /// Major type 1: an integer in `[-2^64, -1]`.
    Negative(Negative),
    /// Major type 2.
    Bytes(Bytes),
    /// Major type 3, valid UTF-8 by construction.
    Text(Text),
    /// Major type 4.
    Array(Array),
    /// Major type 5, canonically ordered and duplicate-free by construction.
    Map(Map),
    /// Major type 6.
    Tag(Tag),
    /// Major type 7, simple values `false` and `true`.
    Bool(bool),
    /// Major type 7, simple value `null`.
    Null,
    /// Major type 7, every other simple value — restrained.
    Simple(Simple),
    /// Major type 7, floating point — restrained.
    Float(Float),
}

impl Value {
    /// Build an integer, choosing major type 0 or 1 by sign.
    pub fn integer(v: i128) -> Result<Value, ValueError>;
    /// The value's canonical name. Total.
    pub fn to_canonical_bytes(&self) -> Vec<u8>;
    /// Append the canonical name to `out`. Total.
    pub fn write_canonical(&self, out: &mut Vec<u8>);
    /// The length of the canonical name, without producing it.
    pub fn canonical_len(&self) -> usize;
    /// Decode one canonical name; trailing bytes are an error.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Value, DecodeError>;
    /// Decode one canonical name from the head, returning the bytes consumed.
    pub fn from_canonical_prefix(bytes: &[u8]) -> Result<(Value, usize), DecodeError>;
}
```

**Explanation (Value Model, Context 1)** · `expl:xchg:value-model-context-1` The four newtypes exist exactly where an invariant lives, and nowhere else - `Array` is a plain sequence with no invariant of its own beyond its elements, and carries a newtype only for the teardown duty of (`impl:xchg:iterative-teardown`), (`sig:xchg:value-model`).

**Listing (Value Model Context 1 Display 1)** · `listing:xchg:value-model-context-1-display-1` The Rust block gives the Value wrapper layout under (`expl:xchg:value-model-context-1`).

```rust
/// A major-type-1 integer, held as its encoded argument `n`, denoting `-1 - n`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Negative(u64);
impl Negative {
    pub const fn from_argument(n: u64) -> Negative;
    pub fn from_i128(v: i128) -> Result<Negative, ValueError>;
    pub const fn argument(self) -> u64;
    pub const fn get(self) -> i128;
}

/// A byte string.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Bytes(Box<[u8]>);
impl Bytes { pub fn as_slice(&self) -> &[u8]; pub fn into_vec(self) -> Vec<u8>; }
impl From<Vec<u8>> for Bytes {}
impl AsRef<[u8]> for Bytes {}

/// A text string, valid UTF-8 by construction.
#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Text(String);
impl Clone for Text { fn clone(&self) -> Self; }
impl Text { pub fn as_str(&self) -> &str; pub fn into_string(self) -> String; }
impl From<String> for Text {}
impl TryFrom<Vec<u8>> for Text { type Error = ValueError; }

/// A sequence.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Array(Vec<Value>);
impl Array {
    pub fn new(items: impl IntoIterator<Item = Value>) -> Array;
    pub fn as_slice(&self) -> &[Value];
    pub fn into_vec(self) -> Vec<Value>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
impl FromIterator<Value> for Array {}

/// A map whose entries stand in the bytewise-lexicographic order of their
/// encoded keys, keys pairwise distinct.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Map(Vec<(Value, Value)>);
impl Map {
    /// Sort into canonical order and refuse duplicate keys.
    pub fn new(entries: impl IntoIterator<Item = (Value, Value)>) -> Result<Map, ValueError>;
    pub fn get(&self, key: &Value) -> Option<&Value>;
    pub fn iter(&self) -> impl Iterator<Item = (&Value, &Value)> + '_;
    pub fn into_entries(self) -> Vec<(Value, Value)>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

/// A tagged item — restrained.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Tag { number: u64, item: Box<Value> }
impl Tag {
    pub fn new(number: u64, item: Value) -> Tag;
    pub const fn number(&self) -> u64;
    pub fn item(&self) -> &Value;
    pub fn into_item(self) -> Value;
}

/// A simple value other than `false`, `true`, and `null` — restrained.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Simple(u8);
impl Simple {
    pub const UNDEFINED: Simple = Simple(23);
    /// Refuses 20, 21, and 22, which have their own variants, and refuses
    /// 24 through 31, which no well-formed encoding produces.
    pub fn new(value: u8) -> Result<Simple, ValueError>;
    pub const fn get(self) -> u8;
}
```

**Decision (`Value` is exhaustive)** · `dec:xchg:value-exhaustive`

**Explanation (Value Exhaustive, Context 1)** · `expl:xchg:value-exhaustive-context-1` `Value` carries no `#[non_exhaustive]`. Its eleven variants are the closed set CBOR's major types define, and a consumer's `match` over the value model is meant to handle them completely - where the attribute would force a wildcard arm on every downstream match (verified against the Rust Reference, 2026-08-20), paid against a future variant the format makes unlikely. The attribute stays on every error enum and every verdict enum (`sig:xchg:error-taxonomy`), where new variants genuinely are expected (`dec:xchg:value-exhaustive`).

**Listing (Float Bits Display 1)** · `listing:xchg:float-bits-display-1` The Rust block gives the canonical float-bits interface under (`[DESIGN-rule:cbor:width-within-type]`), (`[DESIGN-rule:cbor:nan-admission]`), (`[DESIGN-rule:cbor:negative-zero]`).

```rust
/// A floating-point value in the canonical form §4.2 fixes for it — restrained.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Float { width: FloatWidth, bits: u64 }

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FloatWidth { Half, Single, Double }

impl Float {
    pub const CANONICAL_NAN: Float;
    /// Reduces to the shortest form preserving the value.
    pub fn from_f64(v: f64) -> Result<Float, ValueError>;
    pub fn to_f64(self) -> f64;
    pub const fn width(self) -> FloatWidth;
}
```

**Explanation (Float Bits, Context 1)** · `expl:xchg:float-bits-context-1` The former universal equality and canonical-bit account is retired. The existing Float equality argument applies only to the restricted canonical type and does not establish faithful NaN preservation (`[DESIGN-rule:cbor:width-within-type]`), (`[DESIGN-rule:cbor:nan-admission]`), (`[DESIGN-rule:cbor:negative-zero]`).

**Explanation (NaN Policy, Context 1)** · `expl:xchg:nan-policy-context-1` The built-in deterministic profile admits only 0xf97e00 as NaN and rejects other NaN spellings. Faithful values preserve NaNs as written. Integer and floating-point values remain distinct, and negative zero has its own shortest spelling; a restricted canonical Float constructor does not implement the faithful promise (`[DESIGN-rule:cbor:nan-admission]`).

**Invariant (Canonical by construction)** · `inv:xchg:canonical-by-construction` Within a checked deterministic representation, every admitted value satisfies the declared profile, including schema-directed numeric type and bignum-content constraints. The existing generic Value constructors and tag walk do not establish all of those constraints; their limited constructor evidence must not be presented as complete profile membership (`[DESIGN-rule:cbor:tags-and-typed-big-integers]`), (`[DESIGN-rule:cbor:writer-and-reader-duties]`), (`[RECORDS-dec:extraction:invariant-adoption]`).

**Explanation (Canonical By Construction, Context 1)** · `expl:xchg:canonical-by-construction-context-1` The existing declared route checks a finite generated contract and uses debug correspondence evidence. This is scoped implementation evidence, not the runtime acceptance contract for externally supplied CDDL documents or a proof that every dynamic value satisfies the transport profile (`[DESIGN-rule:cbor:cddl-structural-checking]`), (`[DESIGN-rule:cbor:runtime-descriptions]`), (`[DESIGN-rule:documents:contract-head-directives]`).

**Proposition (Canonical order is major-type order)** · `prop:xchg:canonical-order`

**Explanation (Canonical Order, Context 1)** · `expl:xchg:canonical-order-context-1` `Ord` on `Value` is defined to be the bytewise-lexicographic order of canonical names, and is implemented directly rather than derived. The reason it can be implemented directly, without encoding, is that the byte order decomposes: each major type occupies its own thirty-two-byte block of initial bytes, the argument classes 24 through 27 sit at `0x18` through `0x1b` inside that block, and within one class the arguments are big-endian of equal length - the same three facts the demonstration of (`[RECORDS-metathm:interchange:bounded-determination]`) uses for unsigned integers, applied to every major type. So the comparator is: major type first, then argument class, then argument, then payload, recursing into elements and entries. Major type 1 compares by its argument `n`, which is why `Negative` holds `n` and not the value it denotes. The implementation is not trusted on the strength of this paragraph: it is the subject of a property obligation in (`tab:xchg:metatheorem-tests`), asserting that `a.cmp(b)` and `a.to_canonical_bytes().cmp(&b.to_canonical_bytes())` agree on generated pairs (`prop:xchg:canonical-order`).

**Signature (Encoding and decoding)** · `sig:xchg:codec` The shared byte machinery supports explicitly chosen representation contracts; faithful handling is the library default and deterministic handling enforces its declared profile. Existing canonical Value methods and budgeted writers are restricted implementation surfaces. Their total return types and reservation evidence do not prove all rich-value/profile constraints or all-work accounting (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:cbor:native-value-distinctions]`), (`[DESIGN-rule:cbor:tags-and-typed-big-integers]`), (`[DESIGN-rule:cbor:writer-and-reader-duties]`), (`[DESIGN-rule:execution:counted-library-work]`).

**Explanation (Codec, Context 1)** · `expl:xchg:codec-context-1` A strict reader checks the original received bytes against the declared profile and rejects nonconforming heads, key order, duplicates, numeric widths and bignum contents without rewriting. The current implementation checks heads, keys and floats but lacks the required bignum-content validation; source-derived counterexamples remain implementation findings until corrected (`[DESIGN-rule:cbor:writer-and-reader-duties]`).

**Decision (Text strings are valid UTF-8)** · `dec:xchg:utf8-policy` The decoder refuses a major-type-3 item whose payload is not valid UTF-8, with `DecodeError::InvalidUtf8` located at the offending byte. `Text` holding `Box<str>` is what lets `NamespaceLabel` be a string type at all (`sig:xchg:label-api`), and admitting invalid UTF-8 would put a second text representation in the value model beside it, with the encoder having to choose between them. The caveat rides with the decision rather than waiting to be discovered: RFC 8949 makes UTF-8 validity a validity question and not a well-formedness one, and §4.2 says nothing about it, so this is the one place the crate is deliberately stricter than the letter of the document the data language is defined against.

**Implementation remark (Iterative teardown)** · `impl:xchg:iterative-teardown`

**Explanation (Iterative Teardown, Context 1)** · `expl:xchg:iterative-teardown-context-1` `Value` is a recursive type, so the compiler's derived drop glue recurses to the nesting depth of the value, and a deeply nested value produced by a hostile input would overflow the stack while being freed - after decoding succeeded, in code that never asked to touch it. The remedy is an iterative teardown: `Drop` implemented on `Array`, `Map`, and `Tag` - every variant that owns a `Value` - dismantling with an explicit worklist rather than by recursion, with `into_vec`, `into_entries`, and `into_item` as the escape hatches `Drop` otherwise closes. `Value` itself implements no `Drop`, so destructuring it in a pattern stays legal. Every walk over a value is iterative for the same reason - the decoder, `Drop`, `Ord` (`prop:xchg:canonical-order`), and, since the audit closed the hazard the remark once named, `Clone`, `PartialEq`, and `Hash` (explicit-stack post-order rebuild for the clone, worklists for the comparisons): a recursive walk would reopen the overflow on hostile depth that the iterative discipline exists to close (`[DESIGN-rule:execution:caller-allowance-and-fallback]`), (`[DESIGN-rule:execution:counted-library-work]`), (`[DESIGN-rule:execution:no-calls-after-exhaustion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`). The evaluator's descent into a value and the CDDL parser's recursion are bounded by explicit depth limits rather than made iterative, each returning a verdict or a located error instead of overflowing (`impl:xchg:iterative-teardown`).

**Invariant (Complete value copy)** · `inv:xchg:value-copy` A completed iterative Value copy preserves the source value as one complete result. This is the copy property of (`impl:xchg:iterative-teardown`). This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Explanation (Nesting Policy, Context 1)** · `expl:xchg:nesting-policy-context-1` Input size and measured memory amplification can inform implementation accounting but do not replace the declared allowance. Report the scope of any reservation-site evidence and the uncounted work it leaves; do not claim a whole-library bound from a codec-only counter (`[DESIGN-rule:execution:counted-library-work]`).

## The envelope · `sec:xchg:envelope`

**Signature (Namespace labels)** · `sig:xchg:label-api`

**Listing (Label API Display 1)** · `listing:xchg:label-api-display-1` The Rust block gives the namespace-label interface under (`sig:xchg:label-api`).

```rust
/// A namespace label: two or more dot-separated atoms over `a`–`z` and `0`–`9`,
/// hyphens interior only, at most 255 bytes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamespaceLabel(Box<str>);

impl NamespaceLabel {
    pub fn parse(s: &str) -> Result<NamespaceLabel, LabelError>;
    pub fn as_str(&self) -> &str;
    /// The atoms, left to right: the descent of the rooted tree.
    pub fn atoms(&self) -> impl Iterator<Item = &str> + '_;
    /// The label with its last atom removed, when two or more remain.
    pub fn parent(&self) -> Option<NamespaceLabel>;
    /// Whether authority over `self` confers authority over `other`.
    pub fn is_prefix_of(&self, other: &NamespaceLabel) -> bool;
}
impl FromStr for NamespaceLabel { type Err = LabelError; }
impl fmt::Display for NamespaceLabel {}
impl AsRef<str> for NamespaceLabel {}
impl TryFrom<&str> for NamespaceLabel { type Error = LabelError; }
```

**Explanation (Label API, Context 1)** · `expl:xchg:label-api-context-1` `parse` delegates to one const-evaluable hand-written byte scanner over the ABNF of (`[RECORDS-gram:interchange:label-grammar]`), with no regular-expression engine anywhere near it; its runtime adapter retains the offending scalar and character position in `LabelError`. The XSD engine requirement is R11 in (`[RECORDS-tab:xchg:functional]`). The fixed label and CDDL grammars are scanned directly, keeping regular-expression matching confined to `.regexp`. The grammar is normative for shape and the ABNF is what is implemented; the length bound of 255 bytes comes from that Grammar's own sentence, not from the schema's `.size`. `is_prefix_of` is atom-wise, not byte-wise: `com.exa` is not a prefix of `com.example`, and the accessor exists because the Grammar makes the tree's prefix authority a real relation rather than a metaphor (`sig:xchg:label-api`).

**Convention (Two recognizers, one language)** · `conv:xchg:two-recognizers` The crate recognizes namespace labels twice by two independent routes, and this is deliberate rather than redundant. `NamespaceLabel::parse` implements the ABNF. The base theory (`[RECORDS-schema:interchange:global]`) recognizes the same shape through `namespace-form`, a `.regexp` pattern evaluated by the seam of (`sec:xchg:regexp`), and that route runs whenever the base theory is applied to a document. The conventions themselves say which governs — "the `.regexp` operationalizes the shape fixed by the ABNF ..., which is normative for shape where the two could be read to differ" — so the ABNF scanner is the authority and the pattern is the operationalization. The two agreeing is a checkable fact, and (`verif:xchg:label-pattern-crosscheck`) checks it.

**Signature (Versions and coordinates)** · `sig:xchg:version-api`

**Listing (Version API Display 1)** · `listing:xchg:version-api-display-1` The Rust block gives the version and coordinate interfaces under (`sig:xchg:version-api`).

```rust
/// A version triple, ordered lexicographically by major, then minor, then patch.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version { major: u64, minor: u64, patch: u64 }

impl Version {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Version;
    pub const fn major(self) -> u64;
    pub const fn minor(self) -> u64;
    pub const fn patch(self) -> u64;
    pub fn to_value(self) -> Value;
    pub fn from_value(v: &Value) -> Result<Version, EnvelopeError>;
}

/// An assignable coordinate: a label, a major, a minor. Patch does not occur.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coordinate { label: NamespaceLabel, major: u64, minor: u64 }

impl Coordinate {
    pub fn new(label: NamespaceLabel, major: u64, minor: u64) -> Coordinate;
    pub fn label(&self) -> &NamespaceLabel;
    pub const fn major(&self) -> u64;
    pub const fn minor(&self) -> u64;
}
```

**Explanation (Version API, Context 1)** · `expl:xchg:version-api-context-1` The field declaration order of `Version` is load-bearing: Rust's derived `Ord` compares struct fields in declaration order, so major-then-minor-then-patch *is* the lexicographic order (`[RECORDS-def:interchange:versions]`) fixes, and no hand-written comparator is needed. That `Coordinate` has no patch field is the API-level form of (`[RECORDS-inv:interchange:patch-identity]`): patch is not part of any coordinate, so there is no place in the registry's key for it to be mistakenly consulted (`sig:xchg:version-api`).

**Signature (Documents and content)** · `sig:xchg:document-api`

**Listing (Document API Display 1)** · `listing:xchg:document-api-display-1` The Rust block gives the document construction interface under (`sig:xchg:document-api`).

```rust
/// A content key: an unsigned integer strictly greater than 1.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentKey(u64);
impl ContentKey {
    pub fn new(key: u64) -> Result<ContentKey, EnvelopeError>;
    pub const fn get(self) -> u64;
}

/// The content of a document: its restriction to the keys above 1.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Content(BTreeMap<u64, Value>);
impl Content {
    pub fn new() -> Content;
    pub fn insert(&mut self, key: ContentKey, value: Value) -> Option<Value>;
    pub fn get(&self, key: u64) -> Option<&Value>;
    pub fn keys(&self) -> impl Iterator<Item = u64> + '_;
    pub fn iter(&self) -> impl Iterator<Item = (u64, &Value)> + '_;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

/// The envelope: the namespace label at key 0 and the version at key 1.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Envelope { label: NamespaceLabel, version: Version }
impl Envelope {
    pub fn new(label: NamespaceLabel, version: Version) -> Envelope;
    pub fn label(&self) -> &NamespaceLabel;
    pub const fn version(&self) -> Version;
    pub fn peek(prefix: &[u8]) -> Result<(Envelope, usize), EnvelopeError>;
}

/// A document of the data language.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Document { envelope: Envelope, content: Content }
impl Document {
    /// Total: every argument is already validated.
    pub fn new(envelope: Envelope, content: Content) -> Document;
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Document, EnvelopeError>;
    pub fn to_canonical_bytes(&self) -> Vec<u8>;
    pub fn envelope(&self) -> &Envelope;
    pub fn content(&self) -> &Content;
    pub fn to_value(&self) -> Value;
    pub fn try_from_value(v: &Value) -> Result<Document, EnvelopeError>;
}
```

**Explanation (Document API, Context 1)** · `expl:xchg:document-api-context-1` `Content` is `BTreeMap<u64, Value>` and not a `Map`, for a reason the conventions supply: content keys are unsigned integers, and bytewise-lexicographic order on the canonical names of unsigned integers coincides with numeric order — proved in the demonstration of (`[RECORDS-metathm:interchange:bounded-determination]`) — so `BTreeMap`'s iteration order already *is* canonical map order, and the encoder can walk it straight out. That `Content` is keyed by `ContentKey` on the way in and by `u64` on the way out is deliberate: the invariant is enforced where values enter, and lookups by a literal are ergonomic (`sig:xchg:document-api`).

**Explanation (Document API, Context 2)** · `expl:xchg:document-api-context-2` `Document::new` is total, which is the envelope's share of (`[RECORDS-req:xchg:determinism]`): a document assembled through the API is in the data language by the types of its parts, with no assembly-time check to forget. The prose definition of a document — a map, unsigned-integer keys throughout, key 0 a namespace label, key 1 a version (`[RECORDS-lang:interchange:data-language]`) — is exactly the shape of the struct, so the struct is the definition and `try_from_value` is the only place the definition is checked (`sig:xchg:document-api`).

**Explanation (Document API, Context 3)** · `expl:xchg:document-api-context-3` `to_value` materializes the map view that satisfaction consumes. The cost is one allocation per check; avoiding it means teaching the evaluator to walk a `Document` directly, which is a deferred optimization, not a version-1 concern (`sig:xchg:document-api`).

**Bound (The 296-byte prefix)** · `bound:xchg:prefix-bound`

**Listing (Prefix Bound Display 1)** · `listing:xchg:prefix-bound-display-1` The Rust block gives the bounded envelope-prefix interface under (`bound:xchg:prefix-bound`).

```rust
/// The greatest number of bytes `Envelope::peek` reads.
pub const MAX_ENVELOPE_PREFIX: usize = 296;
```

**Explanation (Prefix Bound, Context 1)** · `expl:xchg:prefix-bound-context-1` The constant is the bound (`[RECORDS-metathm:interchange:bounded-determination]`) derives — a map head of at most 9, key 0 at 1, a label at 2 + 255, key 1 at 1, and a version of a 1-byte array head plus three uint heads of at most 9 — and the crate makes it an API guarantee rather than an incidental property. `Envelope::peek` reads the map head, key 0 and its label, key 1 and its version, and stops, returning the bytes consumed; the return value is what the obligation in (`tab:xchg:metatheorem-tests`) asserts against the constant. `peek` validates preferred serialization on every head it reads and requires the first two keys to be 0 and 1 in that order, which is what makes its answer agree with a full decode's whenever a full decode succeeds. A prefix too short to carry the envelope is `EnvelopeError::Truncated { needed_at_least }`, not a rejection (`bound:xchg:prefix-bound`).

**Caveat (Prefix dispatch certifies no membership)** · `cav:xchg:prefix-caveat`

**Explanation (Prefix Caveat, Context 1)** · `expl:xchg:prefix-caveat-context-1` `Envelope::peek` and `dispatch_prefix` (`sig:xchg:verdict-api`) answer which instrument governs a document; they do not answer whether the bytes are a document. A byte sequence with a well-formed envelope and a non-canonical tail is not in the data language at all, and the crate's verdict on it is a `DecodeError` reached through `Document::from_canonical_bytes` — never a `Verdict`. The prefix path exists because the conventions single out this exact coexistence — "nothing beyond the envelope need be examined before the document's governing instrument is known" — and it is the routing decision that is early, never the acceptance. Every rustdoc paragraph on the prefix path says so (`cav:xchg:prefix-caveat`).

## Theories and the description language · `sec:xchg:theories`

**Decision (Full parse, documented evaluation)** · `dec:xchg:cddl-coverage` The parser implements the CDDL grammar of RFC 8610 entire, as the ABNF of that document's Appendix B gives it; the evaluator implements a documented subset of the control-operator vocabulary, and a theory using anything outside it is refused rather than approximated.

**Explanation (CDDL Coverage, Context 1)** · `expl:xchg:cddl-coverage-context-1` The asymmetry is forced by the conventions, read closely. The description language is "CDDL (RFC 8610) entire", narrowing the operator vocabulary "nowhere" (`[RECORDS-lang:interchange:description-language]`), and the assignable fragment is "structural, not lexical" — it constrains the top-level map rule and nothing below a content key, where "the type at a content key is any type of the description language, control operators of the registry included" (`[RECORDS-gram:interchange:assignable-fragment]`). So fragment membership is a question about the whole parsed theory, and the key-by-key identity comparison of (`[RECORDS-inv:interchange:minor-inclusion]`) compares "the expression together with every rule it references" — neither is answerable over a theory the crate could not parse. Parsing must therefore be complete (`dec:xchg:cddl-coverage`).

**Explanation (CDDL Coverage, Context 2)** · `expl:xchg:cddl-coverage-context-2` Evaluation need not be, and the conventions say so in the same Grammar: "Whether a host processes a given theory's CDDL is the host's policy, not the fragment's: a reader that will not process an assigned theory holds neither it nor anything above it in that major — refusal truncates, preserving downward-closed holding". A gap in the evaluator is thus a first-class, specified outcome and not a shortcut, provided it surfaces as refusal at acquisition and never as a silent pass. Which operators the version-1 evaluator covers is (`dec:xchg:evaluable-subset`), (`dec:xchg:cddl-coverage`).

**Decision (The evaluable subset)** · `dec:xchg:evaluable-subset` The present evaluator supports .size, .regexp, .gt, .ge, .lt, .le, .eq, .ne, .default and .bits, and refuses .cbor, .cborseq, .within and .and. This is an implementation limitation, not the full contract-checking requirement; required library forms need supported structural checking and explicit unsupported outcomes (`[DESIGN-rule:cbor:cddl-structural-checking]`), (`[DESIGN-rule:cbor:runtime-descriptions]`).

**Invariant (Prepared control vocabulary)** · `inv:xchg:prepared-controls` Every control operation reached through a successfully prepared evaluation instrument belongs to the admitted evaluable subset; unsupported controls are refused during preparation, before membership is evaluated. This is the prepared-instrument property of (`dec:xchg:evaluable-subset`) and (`judg:xchg:satisfaction-total`). This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Signature (Theory surface)** · `sig:xchg:theory-api`

**Listing (Theory API Display 1)** · `listing:xchg:theory-api-display-1` The Rust block gives the parsed-theory interface under (`sig:xchg:theory-api`).

```rust
/// An assigned theory: a sentence of the assignable fragment, parsed,
/// resolved, and evaluable. Immutable.
#[derive(Clone, Debug)]
pub struct Theory { /* private */ }

impl Theory {
    /// Parse, check fragment membership, resolve every reference, compile
    /// every `.regexp` pattern, and verify every control operator is one
    /// this crate evaluates. Every failure mode is a `TheoryError`.
    pub fn parse(source: &str) -> Result<Theory, TheoryError>;
    /// The source as given, byte for byte.
    pub fn source(&self) -> &str;
    /// The label pinned at key 0.
    pub fn label(&self) -> &NamespaceLabel;
    /// The major and minor pinned at key 1; patch is free.
    pub fn coordinate(&self) -> (u64, u64);
    /// The content keys the theory enumerates, in ascending key order.
    pub fn slots(&self) -> impl Iterator<Item = KeySlot<'_>> + '_;
    pub fn slot(&self, key: u64) -> Option<KeySlot<'_>>;
    /// The open companion. Derived, total, and of a different type.
    pub fn open_companion(&self) -> OpenTheory;
    /// Which positions of this theory reach a restrained value, and how.
    pub fn restraint(&self) -> RestraintReport;
    /// Normalized CDDL, for diagnostics and for structural comparison.
    pub fn to_cddl(&self) -> String;
}

/// One enumerated content key of an assigned theory.
#[derive(Copy, Clone, Debug)]
pub struct KeySlot<'a> { /* private */ }
impl<'a> KeySlot<'a> {
    pub fn key(&self) -> ContentKey;
    pub fn required(&self) -> bool;
    pub fn type_source(&self) -> &'a str;
}

/// The open companion of an assigned theory: the minor position freed to
/// `uint`, the closure replaced by the base theory's wildcard, nothing else
/// moved. Derived, never assigned — no registry accepts this type.
#[derive(Clone, Debug)]
pub struct OpenTheory { /* private */ }
impl OpenTheory {
    pub fn floor(&self) -> (u64, u64);
    pub fn label(&self) -> &NamespaceLabel;
    pub fn to_cddl(&self) -> String;
}

/// The base theory, satisfied by every document before any assignment is
/// consulted. Constitutionally prior: reached without dispatch.
pub fn global() -> &'static BaseTheory;

#[derive(Debug)]
pub struct BaseTheory { /* private */ }
```

**Explanation (Theory API, Context 1)** · `expl:xchg:theory-api-context-1` That `OpenTheory` is a type distinct from `Theory`, and that `Registry::acquire` takes a `Theory`, is how the crate enforces "Open(S) is derived, never assigned — it enters no registry" (`[RECORDS-def:interchange:open-companion]`). The clause is not a runtime check that could be forgotten; it is a signature that does not typecheck (`sig:xchg:theory-api`).

**Decision (The CDDL printers are public)** · `dec:xchg:public-printer`

**Explanation (Public Printer, Context 1)** · `expl:xchg:public-printer-context-1` `Theory::to_cddl` and `OpenTheory::to_cddl` are public. They exist internally for diagnostics and for the companion comparison of (`alg:xchg:companion`), and a diagnostic that cannot show the theory a document failed against is a poor diagnostic; a consumer telling a reader which instrument governed wants the same text. The cost is a committed output, and the rustdoc bounds it: what these print is normalized CDDL rather than the source, and its exact shape is not stable across versions, so a consumer diffing it against a stored string relies on something the crate does not promise. `Theory::source` is what that consumer wants instead, and it returns the source byte for byte (`dec:xchg:public-printer`).

**Judgment (Satisfaction, total after acquisition)** · `judg:xchg:satisfaction-total`

**Listing (Satisfaction Total Display 1)** · `listing:xchg:satisfaction-total-display-1` The Rust block gives the satisfaction verdict interface under (`judg:xchg:satisfaction-total`).

```rust
/// The outcome of `d ⊨ S`. Structural only: it inspects the shape and values
/// of `d` against `S` and nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Satisfaction { Holds, Fails(Vec<Mismatch>) }

impl Satisfaction { pub fn holds(&self) -> bool; }

/// One way a document failed a theory, located by content key where the
/// failure has one.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Mismatch { /* private */ }
impl Mismatch {
    pub fn key(&self) -> Option<ContentKey>;
    pub fn at(&self) -> &str;
    pub fn expected(&self) -> &str;
    pub fn found(&self) -> &str;
    pub fn kind(&self) -> MismatchKind;
}

/// Which kind of failure a `Mismatch` reports.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MismatchKind {
    /// A value outside its type, a required key absent, a key not enumerated.
    Unsatisfied,
    /// A `.regexp` match ran out of the seam's operation budget.
    BudgetExhausted { budget: usize },
}

pub fn satisfies(d: &Document, s: &Theory) -> Satisfaction;
pub fn satisfies_open(d: &Document, s: &OpenTheory) -> Satisfaction;
pub fn satisfies_global(d: &Document) -> Satisfaction;
```

**Explanation (Satisfaction Total, Context 2)** · `expl:xchg:satisfaction-total-context-2` The fragment fixes this evaluation detail. In general CDDL, matching a map against a group carrying both explicit entries and a wildcard is a search; here the assignable fragment pins every content key to a literal unsigned integer, so each map entry has at most one explicit entry it can match and the remainder falls to the wildcard — matching is deterministic, and the fragment's structural restriction is what buys it. The precise matching rules to implement are RFC 8610 Appendix C together with the cut semantics of its §3.5.4, verified against that document at implementation rather than inferred here (`judg:xchg:satisfaction-total`).

**Algorithm (Assignable-fragment membership)** · `alg:xchg:fragment-check` Run over the parsed and resolved theory, refusing with a located `TheoryError` at the first failure. The clauses are exactly the fragment's own (`[RECORDS-gram:interchange:assignable-fragment]`) together with the extension conditions of (`[RECORDS-sig:interchange:theory-assignment]`):

**Listing (Fragment Membership Checks)** · `listing:xchg:fragment-check-clauses` The following six checks state the fragment membership algorithm (`alg:xchg:fragment-check`):

1. Exactly one top-level map rule is the theory's root.
2. Key 0 is present, pinned to a text-string literal, and that literal parses as a namespace label by `NamespaceLabel::parse`.
3. Key 1 is present, pinned to a three-element array whose first two elements are literal unsigned integers and whose third is `uint` — the patch position free, and free in that exact shape.
4. Every remaining entry has a literal unsigned-integer key strictly greater than 1, with optionality marked or not; keys are pairwise distinct.
5. The map is closed: no wildcard, no `* key => value` entry, no unwrapped group extending it.
6. The type at each content key is any type of the description language, and is not constrained further.

**Explanation (Fragment Check, Context 2)** · `expl:xchg:fragment-check-context-2` Clause 6 is the one that must be written down as a *non*-check: the fragment restricts the constructor vocabulary nowhere, so a membership checker that rejects an exotic type at a content key is wrong, not strict. The evaluator may refuse such a theory (`dec:xchg:cddl-coverage`), and that refusal is a different verdict at a different place, reported as `TheoryError::Unevaluable` and never as `TheoryError::NotInFragment` (`alg:xchg:fragment-check`).

**Algorithm (Minor inclusion, key by key)** · `alg:xchg:inclusion-check`

**Listing (Inclusion Check Display 1)** · `listing:xchg:inclusion-check-display-1` The Rust block gives the minor-inclusion check interface under (`alg:xchg:inclusion-check`).

```rust
/// The outcome of the additive-minor check between two assigned theories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inclusion { Holds, Violated(Vec<InclusionBreach>) }

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InclusionBreach {
    /// A content key of the earlier theory is absent from the later one.
    KeyDropped { key: ContentKey },
    /// A shared key's type is not identical.
    TypeChanged { key: ContentKey, earlier: String, later: String },
    /// A shared key's requiredness is not identical.
    RequirednessChanged { key: ContentKey, earlier: bool, later: bool },
    /// A key new at the later minor is not optional.
    NewKeyRequired { key: ContentKey },
}

/// Check that `later` extends `earlier` additively. Both must be assigned
/// theories of the same label and major, with `earlier`'s minor the lesser.
pub fn check_inclusion(earlier: &Theory, later: &Theory) -> Result<Inclusion, TheoryError>;
```

**Explanation (Inclusion Check, Context 1)** · `expl:xchg:inclusion-check-context-1` The check is exactly the invariant's (`[RECORDS-inv:interchange:minor-inclusion]`): every content key of the earlier theory appears in the later one with its type and its requiredness verbatim, and every key new at the later minor is optional. `Inclusion::Violated` is a verdict, not an error; the `Result` wrapper carries only the mismatched-coordinate case, where the two theories are not comparable at all (`alg:xchg:inclusion-check`).

**Explanation (Inclusion Check, Context 2)** · `expl:xchg:inclusion-check-context-2` Two design facts, one of them a flag. The first: the registry checks only against the greatest held theory below the acquired minor, not against every lower one, and this is sound because "verbatim" composes — a key carried verbatim from *m* to *m′* and verbatim from *m′* to *m″* is carried verbatim from *m* to *m″*, and a key optional when new stays optional wherever it later appears, which is what (`[RECORDS-metathm:interchange:conservativity]`) records. The transitivity is a property obligation, not an assertion (`tab:xchg:metatheorem-tests`), (`alg:xchg:inclusion-check`).

**Explanation (Inclusion Check, Context 3)** · `expl:xchg:inclusion-check-context-3` The second is an ambiguity in the conventions, ruled rather than papered over: "identity of type — the expression together with every rule it references" admits a literal reading and a reading about the type rather than its spelling. The reading is fixed by (`dec:xchg:type-identity`), and the checker cannot be written without it (`alg:xchg:inclusion-check`).

**Decision (Identity of type is literal)** · `dec:xchg:type-identity` The comparison is over expression trees, with rule references matched by name and same-named rules required to be identical. A theory writing `2 => colour` where its predecessor wrote `2 => color`, with identical definitions standing behind both names, is therefore no additive minor: a pure rule rename between minors is a major boundary (`[RECORDS-law:interchange:major-boundary]`).

**Explanation (Type Identity, Context 1)** · `expl:xchg:type-identity-context-1` It is what the sentence says; it is cheap and obviously decidable, where comparison up to renaming is a bisimulation over two rule graphs; and its failure mode is the conservative one — it calls a rename major, and major "permits breakage; it does not invite it" (`[RECORDS-warn:interchange:lower-bound]`), where the looser reading risks admitting as a minor something the invariant meant to exclude. The cost is real and belongs in the rustdoc of `check_inclusion` rather than only here: an owner who renames a rule between minors is told to bump major, which is stricter than the invariant's intent, and the rustdoc says so in those words rather than leaving the owner to infer it from a failure (`dec:xchg:type-identity`).

**Algorithm (Open-companion derivation)** · `alg:xchg:companion`

**Explanation (Companion, Context 1)** · `expl:xchg:companion-context-1` `Theory::open_companion` is a pure, total rewrite of the parsed theory with two relaxations and a cut: the second element of the array pinned at key 1 becomes `uint`, the base theory's wildcard `* (uint .gt 1) => any` is added to the map, and each enumerated content key gains a cut `^`, so a present-but-mistyped known key fails rather than falling through to the wildcard — the content keys otherwise staying exactly as they stand, with their types and their requiredness (`[RECORDS-def:interchange:open-companion]`). Because the derivation is a rewrite of an already-parsed tree, "nothing else moves" is checkable by comparison rather than by inspection: the obligation in (`tab:xchg:test-sizing`) re-prints both theories and asserts that the companion's printed form differs from the assigned theory's in exactly those places — the freed minor, the added wildcard, and one cut marker on each enumerated key, and nothing else. The companion is derived once per acquisition and memoized on the major line for the current ceiling, which keeps `dispatch` allocation-free; the memo is not the registry R, which is a map from coordinates to assigned theories and into which no companion is ever placed (`alg:xchg:companion`).

**Explanation (Companion, Context 2)** · `expl:xchg:companion-context-2` Each enumerated key gains a cut for a reason the evaluator's tests surfaced: without one, S's non-cut `=>` lets an *optional* key whose value fails the enumerated type fall through to the companion's wildcard under RFC 8610 §3.5.4 — `? 2 => tstr` under Open(S) would admit an integer at key 2 — where a required key already binds, a required entry that finds no member failing its group outright. The definition (`[RECORDS-def:interchange:open-companion]`) binds optional keys' types too, so the cut is part of the derivation and tolerant validation holds a present known key to its type at every tolerance. Forward compatibility is untouched: a cut on a key a conforming document has and conforms to changes nothing for that document, and rejects only the mistyped key that forward compatibility never promised to accept (`alg:xchg:companion`).

**Signature (Restraint report)** · `sig:xchg:restraint-api`

**Listing (Restraint API Display 1)** · `listing:xchg:restraint-api-display-1` The Rust block gives the restraint report interface under (`sig:xchg:restraint-api`).

```rust
/// A kind of value the restraint invariant governs: the three the
/// conventions name, and no fourth.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Restrained { Float, Tag, Simple }

/// Where an assigned theory reaches a floating-point value, a tag, or a
/// simple value other than `false`, `true`, and `null`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RestraintReport { /* private */ }

impl RestraintReport {
    pub fn is_restrained(&self) -> bool;
    pub fn provisions(&self) -> impl Iterator<Item = &Provision> + '_;
    pub fn implicit_reaches(&self) -> impl Iterator<Item = &ImplicitReach> + '_;
}

/// An explicit provision: a position naming a restrained kind, and whether
/// it fixes the canonical form of what it admits.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Provision { /* private */ }
impl Provision {
    pub fn key(&self) -> ContentKey;
    pub fn kind(&self) -> Restrained;
    pub fn named(&self) -> &str;
    pub fn fixes_canonical_form(&self) -> bool;
}

/// A position admitting a restrained value without naming it — through
/// `any`, through an unrestricted major-type reference, or through a
/// prelude type that reaches one.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImplicitReach { /* private */ }
impl ImplicitReach {
    pub fn key(&self) -> ContentKey;
    pub fn kind(&self) -> Restrained;
    pub fn path(&self) -> impl Iterator<Item = &str> + '_;
}
```

**Explanation (Restraint API, Context 1)** · `expl:xchg:restraint-api-context-1` The report is where (`[RECORDS-inv:interchange:restraint]`) becomes machine-visible: the invariant governs what an *assigned theory* admits, not what the data language contains, so the enforcement point is a theory and not a `Value`. The type system carries the invariant's other half — every restrained kind is reachable in `Value` only through a variant that names it, `Float`, `Tag`, or `Simple`, with `Simple::new` refusing the three trivially admitted values so that they cannot arrive by that door — which makes "restrained" a visible property of a match arm rather than a fact to remember. A theory with a non-empty `implicit_reaches` is refused at acquisition (`dec:xchg:restraint-enforcement`); the report is computed either way (`sig:xchg:restraint-api`).

**Decision (Restraint is enforced at acquisition)** · `dec:xchg:restraint-enforcement`

**Explanation (Restraint Enforcement, Context 1)** · `expl:xchg:restraint-enforcement-context-1` `Registry::acquire` refuses a theory whose `RestraintReport` carries any implicit reach, with `AcquireError::ImplicitReach` carrying the findings. Acquisition is the one place the invariant (`[RECORDS-inv:interchange:restraint]`) has a checkable subject — an assigned theory, whole and resolved — and refusing there keeps a position that admits a float through `any` out of the held state entirely, rather than discovering it document by document (`dec:xchg:restraint-enforcement`).

**Explanation (Restraint Enforcement, Context 2)** · `expl:xchg:restraint-enforcement-context-2` A reader consuming a registry it does not own builds it through `Registry::lenient` (`sig:xchg:registry-api`), which computes the same report and admits: such a reader did not write the theories and cannot fix them, and refusing there would leave it unable to route documents it is obliged to route. For it the invariant sits where allocation and meaning preservation already sit, with the owner (`[PEERNETWORK-cav:interchange:governance-obligations]`), (`dec:xchg:restraint-enforcement`).

**Explanation (Restraint Enforcement, Context 3)** · `expl:xchg:restraint-enforcement-context-3` Enforcement at satisfaction time — failing a float that arrives at a key typed `any` — is refused outright, and this is the load-bearing half of the decision: it would change L(S) relative to plain CDDL and so contradict the conventions' own "CDDL entire" (`[RECORDS-lang:interchange:description-language]`), making the crate's satisfaction judgment a different relation from the one the conventions define (`dec:xchg:restraint-enforcement`).

**Explanation (Restraint Enforcement, Context 4)** · `expl:xchg:restraint-enforcement-context-4` One question rides along unruled, and the implementer raises it rather than answering it in passing: what "fixes the canonical form of what it admits" requires of an explicit provision. §4.2.2 makes the choices concrete — whether tags are required or forbidden, how negative zero and subnormals are handled, whether integral-valued floats may be written as integers — and `Provision` carries the flag whichever way it is settled (`dec:xchg:restraint-enforcement`).

## The `.regexp` seam · `sec:xchg:regexp`

**Decision (One module names the engine)** · `dec:xchg:regexp-seam`

**Explanation (Regexp Seam, Context 1)** · `expl:xchg:regexp-seam-context-1` `src/regexp.rs` is the only module in the crate that names the regular-expression library. Confining the dependency to this module makes an engine replacement a one-file change; the engine choice discharges R11 (`[RECORDS-tab:xchg:functional]`) through (`dec:xchg:regexp-engine`). Its whole surface is crate-internal: (`dec:xchg:regexp-seam`).

**Listing (Regexp Seam Context 1 Display 1)** · `listing:xchg:regexp-seam-context-1-display-1` The Rust block gives the bounded regular-expression seam under (`expl:xchg:regexp-seam-context-1`).

```rust
/// A compiled XSD regular expression, as `.regexp` means it.
pub(crate) struct XsdPattern { /* private */ }

impl XsdPattern {
    /// Compile a pattern under XML Schema rules. The pattern is compiled
    /// here and executed nowhere, so a pattern this crate cannot use is
    /// refused at `Theory::parse` rather than at match time.
    pub(crate) fn compile(pattern: &str) -> Result<XsdPattern, RegexpError>;

    /// Whether the pattern matches the whole of `text`, within the seam's
    /// deterministic operation budget. XSD regular expressions are
    /// implicitly anchored at head and tail, so there is no partial-match
    /// method here and never will be; exhaustion of the budget is
    /// `RegexpError::BudgetExhausted`, a refusal and never an answer.
    pub(crate) fn is_match(&self, text: &str) -> Result<bool, RegexpError>;

    /// The pattern as given, for diagnostics.
    pub(crate) fn source(&self) -> &str;
}
```

**Explanation (Regexp Seam, Context 2)** · `expl:xchg:regexp-seam-context-2` Three methods and nothing wider is what confines the exception. Two properties are required of whatever stands behind them, and they are requirements on the seam rather than descriptions of one crate: the engine compiles a pattern without executing it, and it implements the XSD flavor itself, so that this crate holds a wrapper and never a translator. What follows from the second is that `is_match` has no partial-match sibling and no anchoring parameter — whole-string matching is not something the seam does to the engine's answer (`conv:xchg:regexp-anchoring`), (`dec:xchg:regexp-seam`).

**Decision (The engine is regexml)** · `dec:xchg:regexp-engine` The engine is `regexml` 0.2.2 (verified on crates.io 2026-08-20), a pure-Rust port of the regular-expression engine of Saxon, entered through its `Regex::xsd(pattern)` constructor — and never through `Regex::xpath`, whose XPath `fn:matches` semantics are a substring search and would accept subjects `.regexp` rejects, silently and by construction. The seam's `compile` is that constructor and nothing else.

**Explanation (Regexp Engine, Context 1)** · `expl:xchg:regexp-engine-context-1` `.regexp` is defined against the XSD flavor, and this engine implements that flavor natively, under the XML Schema 1.1 Appendix G rules, tested against W3C's own `qt3tests`. Whole-string matching, `^` and `$` as ordinary characters, character-class subtraction, and the multi-character escapes `\i`, `\I`, `\c`, and `\C` are the engine's own semantics rather than this crate's rewrites. So the crate carries no translation layer and carves out no XSD subset: a pattern arriving inside a published theory is compiled as the standard defines it, or refused, with nothing between the two. Conformance is standard-conformance from the first commit rather than a subset that grows when a published theory demands it (`dec:xchg:regexp-engine`).

**Explanation (Regexp Engine, Context 3)** · `expl:xchg:regexp-engine-context-3` Measured against the shipped engine (0.2.2, verified in code 2026-08-21), two of this decision's premises needed repair, and both are repaired by the fork the crate depends on — the upstream exposure filed as Paligo/regexml#15 and the exact fork revision admitted under (`[RECORDS-rule:vendor:regexml]`) and maintained under (`[RECORDS-rule:vendor:regexml-maintenance]`). First, anchoring: the engine's published matcher is a substring search even in XSD mode, the anchored whole-string matcher existing inside it unexported; no in-dialect rewrite can supply anchoring (XSD has no anchor characters to write) and the span check stays refused (`ansatz:xchg:span-checked-regex`), so the fork exposes the internal anchored matcher as `is_full_match`. Second, the runtime: under correct anchored matching the exponential shapes are real — `(a+)+b` against thirty characters measured 761 seconds, where the unanchored search's early exits had masked it at microseconds — so the guard's pre-authorized remedy stands as the fork's second patch: a deterministic operation-count budget threaded through the one choke point every backtracking step crosses (empirically ×16 operations per four subject characters on the exponential shape — the counter sees the blowup where it happens). The budget counts operations and never time, so a verdict is machine-independent; the seam calls `is_full_match_bounded` with a calibrated constant (measured: the conventions' own pattern costs 253 operations to accept a 56-character label, 1017 to reject one; the constant leaves two orders of magnitude of headroom and refuses the exponential shapes in milliseconds), and exhaustion surfaces as its own refusal — `RegexpError::BudgetExhausted`, which the evaluator renders as a located mismatch, never as a silent answer. Two lesser qualifications, recorded: compilation runs one probe match against the empty string, so "compiles without executing" holds only up to that probe; and the engine's conformance suite is the XPath superset's, its own source noting the XSD mode is less tested — one more reason the guard requirement and the crosscheck property exist (`dec:xchg:regexp-engine`).

**Amendment (Counted repetition in the fork)** · `amend:xchg:nullable-counted-repetition` This amends the fork disposition of (`dec:xchg:regexp-engine`): the selected fork retains the count-preserving endpoint search in addition to the anchored matcher and operation budget already filed as Paligo/regexml#15. Discarding nullable counts admitted words above the upper bound, and truncating duplicate endpoints lost valid suffixes; retaining every consuming derivation repaired membership but made duplicate alternatives exponential. Every XSD repetition now searches states consisting of a subject position and iteration count, including repetitions previously dispatched to fixed-length or unambiguous walkers. A state is expanded once, no transition exceeds the maximum, and the unbounded count limit is the subject length plus one. For a nullable operand, empty iterations pad the minimum and only consuming transitions are explored; otherwise the declared minimum is retained. The state space per invocation is bounded by (remaining subject length plus one) times (count bound plus one); operand evaluations and pulls still pass through the operation counter. This removes exponential duplicate derivations without asserting a linear bound for arbitrary operand evaluation or replacing an exhausted budget with a negative answer. The engine pins `(a|a|a|a|a|aa)+c` on several unary lengths through unbudgeted APIs and a 10000-operation ceiling, as well as exact, ranged, unbounded and empty-padded counts. It retains the nullable-prefix and duplicate-suffix membership witnesses, the constructor's empty-string probe and replacement refusal. The endpoint iterator yields distinct endpoints in descending position order. XSD specifies no preference among valid matches at one position, so upstream's greedy-first preference is not promised: `(a|ab|){1,2}.` replaces `abc` with `X` rather than the public fork's `XX`, and tokenize and analyze report the corresponding single match. Captured spans inside repetitions may come from an explored path rather than the reported derivation. Repository consumers use bounded membership and do not read captures. XPath retains its public fork traversal and known incorrect answers for nullable counts and repeated non-empty endpoints. The correction keeps MPL-2.0 notices and adds no translator or unsupported-pattern refusal at the interchange seam; it was offered upstream as helping-kaiser/regexml#1. A test-only Thompson automaton independently checks hand-derived language facts and bounded exhaustive subjects; that evidence covers its checked subset, not all XSD syntax. Budget tests distinguish semantic membership from whether a particular operation allowance completes the search, since the endpoint search can complete cases that formerly exhausted it. Routing every XSD repetition through the counted search also has a measured cost trade: `(a*)*b` on thirty `a` characters rises from 225 to 26450 operand operations, moving from completion within 1000 to refusal there and completion as false within 100000. The guard claim records this split (`DOCMODEL::claim:regexp:the-budget-bounds-every-walk`). The declared theory and corpus predicates remain unchanged.

**Report (XSD divergences)** · `rep:xchg:xsd-divergences` RFC 8610 §3.8.3 defines `.regexp` against the XSD flavor — verified against the RFC on 2026-08-20: "a text string given as a target needs to match the XML Schema Definition (XSD) regular expression given as a value in the control type", chosen over PCRE because "there is no normative reference for PCREs that could be used in the present document". XSD regular expressions differ from the Perl-descended dialect every mainstream engine implements, in ways that are not stylistic. The verification duty is to record dialect differences explicitly so that a consumer can assess conformance.

**Explanation (XSD Divergences, Context 1)** · `expl:xchg:xsd-divergences-context-1` *Anchoring.* XSD implicitly anchors at head and tail — the W3C text states that unlike Perl and the standard Unix utilities, "the regular expression language defined here implicitly anchors all regular expressions at the head and tail, as the most common use of regular expressions in pattern is to match entire literals." Mainstream engines search unanchored by default (`rep:xchg:xsd-divergences`).

**Explanation (XSD Divergences, Context 2)** · `expl:xchg:xsd-divergences-context-2` *`^` and `$`.* Because anchoring is implicit, XSD does not make `^` and `$` metacharacters at all: outside a character class they are ordinary characters matching themselves. In the Perl-descended dialect they are anchors. A pattern containing a literal dollar sign therefore means two different things in the two dialects (`rep:xchg:xsd-divergences`).

**Explanation (XSD Divergences, Context 3)** · `expl:xchg:xsd-divergences-context-3` *Character-class subtraction.* XSD has `[a-z-[aeiou]]`; the Perl-descended dialect has no such construct and would read it as a class containing a `[` (`rep:xchg:xsd-divergences`).

**Explanation (XSD Divergences, Context 4)** · `expl:xchg:xsd-divergences-context-4` *Multi-character escapes.* XSD defines `\i`, `\I`, `\c`, and `\C` for the XML name-start and name characters. No mainstream engine has them, and one meeting them reads four ordinary escapes or refuses (`rep:xchg:xsd-divergences`).

**Explanation (XSD Divergences, Context 5)** · `expl:xchg:xsd-divergences-context-5` *Absent constructs.* XSD has no backreferences, no lookaround, and no lazy quantifiers. The first two are alignments rather than gaps against an engine that also lacks them. The third is a divergence in the dangerous direction: `a*?` is not a lazy quantifier in XSD, so an engine that reads it as one accepts a pattern XSD would reject and matches a different language (`rep:xchg:xsd-divergences`).

**Explanation (XSD Divergences, Context 6)** · `expl:xchg:xsd-divergences-context-6` These divergences are the argument for an XSD-native engine (`dec:xchg:regexp-engine`): each is a place where a Perl-descended engine reads a valid XSD pattern as a different language, and the last runs in the dangerous direction, accepting what XSD rejects. The four claims are verified verbatim against the W3C primary text — XSD 1.0 Appendix F and XSD 1.1 Appendix G both — on 2026-08-20, the absence of lazy quantifiers resting on the closed grammar productions rather than on a prohibition sentence, which is the evidence the specification offers. This report keeps the conformance evidence beside the code it constrains, so a change to the engine or its adapter can be checked against the same documented semantic divergences; R11 (`[RECORDS-tab:xchg:functional]`) supplies the matching requirement (`rep:xchg:xsd-divergences`).

**Convention (Whole-string matching is the engine's, never a span check)** · `conv:xchg:regexp-anchoring` XSD anchors implicitly at head and tail, and that is the engine's own semantics under `Regex::xsd`: no pattern is rewritten on the way in, and the seam has no anchoring code to get wrong. What must never be introduced is the alternative — running an engine unanchored, finding a match, and comparing its span against the subject's length. The span check is wrong, and the reason is recorded here so that no later reader reaches for it: leftmost-first engines return the first alternative that matches at the leftmost position, so the pattern `a|ab` against the subject `ab` yields a match of span 0 to 1, and a span check rejects a subject that XSD accepts through the second alternative.

**Verification (The conventions' own pattern)** · `verif:xchg:label-pattern-crosscheck` The conventions ship exactly one `.regexp` pattern, `namespace-form` in the base theory (`[RECORDS-schema:interchange:global]`), and it is the crate's standing cross-check. It uses only character classes, `?`, `*`, `+`, an escaped dot, and grouping — every one of which means the same thing in both dialects, so the crate's own base theory reads identically whatever engine stands behind the seam. The obligation: for generated strings over the label alphabet together with the dot and a selection of near-miss characters, `NamespaceLabel::parse` succeeds exactly when the base theory's `namespace-form` matches. This verifies agreement between the two recognizers concretely, "for the patterns the corpus's schemas actually use", on the only pattern the corpus's schemas currently contain — and it will discharge it for the next pattern too, because the check is written over the theory rather than over a hard-coded string.

## Registry and acceptance · `sec:xchg:acceptance`

**Signature (Registry)** · `sig:xchg:registry-api`

**Listing (Registry API Display 1)** · `listing:xchg:registry-api-display-1` The Rust block gives the registry acquisition interface under (`sig:xchg:registry-api`).

```rust
/// A reader's registry state: assigned coordinates with their immutable
/// theory objects, holding downward-closed within each major.
#[derive(Clone, Debug, Default)]
pub struct Registry { /* private */ }

impl Registry {
    pub fn new() -> Registry;

    /// A registry that admits a theory reaching a restrained value
    /// implicitly, rather than refusing it, for a reader consuming a
    /// registry it does not own. Every other refusal stands.
    pub fn lenient() -> Registry;

    /// Take a published theory into the held state. Refuses out-of-order
    /// acquisition, a theory whose pins disagree with the coordinate, a
    /// theory not extending the base theory, a re-acquisition that would
    /// change an already-held theory object, a minor-inclusion breach
    /// against the greatest held theory below, and — outside a lenient
    /// registry — an implicit reach to a restrained value.
    pub fn acquire(&mut self, coord: Coordinate, theory: Theory) -> Result<(), AcquireError>;

    /// Acquire an ordered sequence, one coordinate at a time, stopping at
    /// the first refusal and reporting it. Coordinates taken before the
    /// refusal stay held. A convenience over `acquire` with no semantics of
    /// its own.
    pub fn acquire_all(
        &mut self,
        theories: impl IntoIterator<Item = (Coordinate, Theory)>,
    ) -> Result<(), AcquireError>;

    /// Decline a major from a minor upward. Refusal truncates: nothing at or
    /// above `from_minor` is held thereafter, and the ceiling falls.
    pub fn refuse(&mut self, label: &NamespaceLabel, major: u64, from_minor: u64);

    /// The greatest minor held of this major, if any is held.
    pub fn ceiling(&self, label: &NamespaceLabel, major: u64) -> Option<u64>;
    pub fn holds(&self, coord: &Coordinate) -> bool;
    pub fn holds_major(&self, label: &NamespaceLabel, major: u64) -> bool;
    pub fn theory(&self, coord: &Coordinate) -> Option<&Theory>;
    pub fn minors(&self, label: &NamespaceLabel, major: u64) -> impl Iterator<Item = u64> + '_;

    /// The greatest held coordinate of this label: what an emitter targets.
    pub fn target(&self, label: &NamespaceLabel) -> Option<Coordinate>;

    /// The least held minor of this major whose theory this content
    /// satisfies: what an emitter stamps.
    pub fn stamp(&self, label: &NamespaceLabel, major: u64, content: &Content) -> Option<u64>;
}
```

**Explanation (Registry API, Context 1)** · `expl:xchg:registry-api-context-1` `refuse` is the API form of the host-policy clause (`[RECORDS-gram:interchange:assignable-fragment]`): a reader that will not process an assigned theory holds neither it nor anything above it, and truncation is what preserves downward-closed holding. The natural caller is a consumer whose `Theory::parse` returned `TheoryError::Unevaluable`, and the rustdoc says so (`sig:xchg:registry-api`).

**Explanation (Registry API, Context 2)** · `expl:xchg:registry-api-context-2` Absence below the ceiling is knowledge and not ignorance (`[RECORDS-def:interchange:acceptance]`), so the representation must not conflate the two: a major line is a strictly increasing vector of held minors, complete for that major below its ceiling, and `holds` is a binary search over it. A minor missing below the ceiling was never assigned. Gaps are possible and permanent, because assignment proceeds in increasing minor order and "a gap below an assigned minor is never filled" (`[RECORDS-sig:interchange:theory-assignment]`), (`sig:xchg:registry-api`).

**Decision (Acquisition takes a sequence)** · `dec:xchg:registry-loading`

**Explanation (Registry Loading, Context 1)** · `expl:xchg:registry-loading-context-1` `Registry::acquire_all` takes an ordered sequence of coordinate-and-theory pairs and acquires them one at a time, stopping at the first refusal and reporting it — the loop every real consumer would otherwise write, carrying no semantics `acquire` does not already have. It is expressly not a file format, a manifest, or a fetch: how a consumer comes by published theory material is governance, and governance is outside this crate (`[RECORDS-conv:xchg:out-of-scope]`), (`dec:xchg:registry-loading`).

**Decision (The registry owns its theories)** · `dec:xchg:theory-sharing`

**Explanation (Theory Sharing, Context 1)** · `expl:xchg:theory-sharing-context-1` `Registry` owns its `Theory` objects and hands out `&Theory`; a consumer wanting a registry on another thread clones the registry. No known consumer (`[RECORDS-sig:xchg:consumers]`) shares one across threads, and the move to `Arc<Theory>` — which permanence makes the natural shape whenever one does (`[RECORDS-inv:interchange:permanence]`) — preserves the source interface of every accessor that returns `&Theory`, so it is recorded future work rather than a version-1 cost. This observation creates no promise to retain that API across pre-1.0 releases (`[PEERNETWORK-rule:compatibility:pre-one]`), (`dec:xchg:theory-sharing`).

**Explanation (Theory Sharing, Context 2)** · `expl:xchg:theory-sharing-context-2` In the designed document route of (`rule:xchg:document-schema`), each repository schema value is constructed once by its one named provider through the checked builder for debug evidence or generated publication and is held for that process; release declared reads use the generated contract without constructing the schema value, and provider failure is answered by the debug assertion or generating tool under (`[PEERNETWORK-rule:foundation:compiled-definitions]`); the patches of one minor build on one shared comment-free shape, documents and schema sets borrow the provider's value, not copies, and pn-cddl-serde holds no process-wide state. The assignment registry remains pn-envelope's: sharing syntax neither admits an assignment nor changes the built registry behavior described above. Runtime acquisition of external CDDL retains its bounded text reader; repository schema definitions are Rust values and their published CDDL is generated output. This sharing route is designed and unbuilt (`dec:xchg:theory-sharing`).

**Algorithm (Stamping)** · `alg:xchg:stamping`

**Explanation (Stamping, Context 1)** · `expl:xchg:stamping-context-1` `Registry::stamp` returns the least held minor of the major whose theory the content satisfies, where satisfaction is tested against the content class **L₂** rather than the whole document — the notion (`[RECORDS-ntn:interchange:ground-terms]`) exists for exactly this, since the whole document's key 1 pins the very minor being sought. The set of satisfying minors is upward closed, because L₂(R(ℓ, M, m)) ⊆ L₂(R(ℓ, M, m′)) for m < m′ (`[RECORDS-inv:interchange:minor-inclusion]`), so the least element is found by binary search over the held minors rather than by a linear scan. The optimization rests on an invariant rather than on an assumption, and the obligation in (`tab:xchg:metatheorem-tests`) checks the binary search against a linear scan over generated registry states, which is the cheap way to notice if it ever stops resting on it (`alg:xchg:stamping`).

**Signature (Dispatch and verdict)** · `sig:xchg:verdict-api` Acceptance is two acts, because the conventions make it two: choosing the governing instrument from the envelope and the held state, and applying it.

**Listing (Verdict API Display 1)** · `listing:xchg:verdict-api-display-1` The Rust block gives the acceptance verdict interface under (`sig:xchg:verdict-api`).

```rust
/// The instrument governing a document, chosen from its envelope and the
/// held state alone.
#[derive(Debug)]
pub enum Instrument<'r> {
    /// The stamp is held: the strict verdict is `d ⊨ R(ℓ, M, m)`.
    Strict { minor: u64, theory: &'r Theory },
    /// The stamp outruns the ceiling: the tolerant verdict is
    /// `d ⊨ Open(R(ℓ, M, m₁))`.
    Tolerant { floor: u64, companion: &'r OpenTheory },
    /// No instrument: the document is rejected whole.
    Refused(RejectionCause),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RejectionCause {
    /// No minor of this major is held.
    UnheldMajor,
    /// The stamp lies at or below the ceiling and was never assigned:
    /// a checkably false claim.
    UnassignedStamp { ceiling: u64 },
}

/// Choose the governing instrument.
pub fn dispatch<'r>(reg: &'r Registry, env: &Envelope) -> Instrument<'r>;

/// Choose the governing instrument from at most `MAX_ENVELOPE_PREFIX` bytes.
/// Certifies nothing about data-language membership.
pub fn dispatch_prefix<'r>(reg: &'r Registry, prefix: &[u8])
    -> Result<Instrument<'r>, EnvelopeError>;

/// The disposition of a document at a reader.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Verdict {
    AcceptedStrictly { minor: u64 },
    AcceptedTolerantly { floor: u64 },
    Rejected(Rejection),
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rejection {
    UnheldMajor { major: u64 },
    UnassignedStamp { minor: u64, ceiling: u64 },
    Unsatisfied { under: Under, mismatches: Vec<Mismatch> },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Under { Strict { minor: u64 }, Tolerant { floor: u64 } }

impl Verdict { pub fn is_accepted(&self) -> bool; }

/// The verdict on a document at a reader's state.
pub fn accept(reg: &Registry, d: &Document) -> Verdict;
```

**Explanation (Verdict API, Context 1)** · `expl:xchg:verdict-api-context-1` `accept` takes a `&Document` and not bytes, which is the type system carrying (`[DESIGN-rule:cbor:writer-and-reader-duties]`): a `Document` exists only downstream of a successful decode, so there is no signature through which non-canonical bytes reach a verdict at all. The two-act split gives the bounded-prefix property a home of its own: `dispatch_prefix` is R10's "decidable from the bounded envelope prefix" made into a callable thing rather than a fact about the implementation, and the obligation in (`tab:xchg:metatheorem-tests`) asserts that it agrees with `dispatch` on the full envelope (`sig:xchg:verdict-api`).

**Decision (`dispatch_prefix` is public)** · `dec:xchg:prefix-public`

**Explanation (Prefix Public, Context 1)** · `expl:xchg:prefix-public-context-1` `dispatch_prefix` is part of the public surface. It is R10's bounded-envelope clause made callable, and the metatheorem behind it exists to be relied on in transit: a property whose subject is crate-private is testable but not usable, and a consumer routing a document before reading its tail is exactly the consumer the clause was written for. It is also the one API through which a routing answer can be mistaken for an acceptance, so its rustdoc carries the caveat (`cav:xchg:prefix-caveat`) in full rather than pointing at it (`dec:xchg:prefix-public`).

**Convention (Rejection is a verdict)** · `conv:xchg:rejection-is-a-verdict`

**Explanation (Rejection Is A Verdict, Context 1)** · `expl:xchg:rejection-is-a-verdict-context-1` `accept` returns a `Verdict` and never an `Err`. A rejected document is not an error condition: it is an answer, and the conventions treat it as one — "rejection for an unheld major is a fact about the state, not about the document" (`[RECORDS-def:interchange:acceptance]`), and a state that grows turns rejections into acceptances (`[RECORDS-metathm:interchange:acceptance-monotonicity]`). An API that returned `Err` for a rejection would invite the `?` operator to discard the distinction between "this reader does not hold that major yet" and "these bytes are not a document", which are the two most different answers the crate gives. The same convention governs `Satisfaction` and `Inclusion`: each is an enum with a negative arm carrying located detail, never a `Result` (`crit:xchg:error-or-verdict`), (`conv:xchg:rejection-is-a-verdict`).

## Errors · `sec:xchg:errors`

**Criterion (Error against verdict)** · `crit:xchg:error-or-verdict` One test decides which surface a failure belongs to. If the input is not the kind of thing the operation takes, it is an **error** and travels in `Err`. If the input is exactly the kind of thing the operation takes and the answer is negative, it is a **verdict** and travels as a value.

**Explanation (Error Or Verdict, Context 1)** · `expl:xchg:error-or-verdict-context-1` Errors, therefore: bytes that are not a name of the data language; a string that is not a namespace label; a value that is not a document; CDDL that does not parse, does not lie in the assignable fragment, or the crate cannot evaluate; a registry mutation that would break downward-closed holding or permanence; a prefix too short to carry an envelope; a construction violating a `Value` invariant. Verdicts, therefore: `Verdict::Rejected`, `Satisfaction::Fails`, `Inclusion::Violated`, and the findings of a `RestraintReport` (`crit:xchg:error-or-verdict`).

**Signature (Error taxonomy)** · `sig:xchg:error-taxonomy` The original error surface was seven leaf enums and one aggregate over the six a consumer meets directly — `RegexpError` arrives inside `TheoryError` — in `error.rs`, derived with `thiserror`. Under (`dec:xchg:crate-layout`) DecodeError belongs to the slice core, ValueError to the explicit CBOR value surface, CDDL syntax causes to pn-cddl-serde, evaluation and pattern causes to pn-document, and assignment/acceptance mapping to pn-envelope. The facade preserves the current public vocabulary and precedence, including structured nested causes; it does not discard a lower cause to keep a signature. Pure slice errors use nonallocating handwritten implementations. The relocation status is stated below. Each is `#[non_exhaustive]`, so a later variant is not a breaking change; each implements `std::error::Error` and is `Send + Sync + 'static`, which is what makes them usable as trait objects and what the API guidelines call the most useful signature (verified against the Rust API Guidelines, C-GOOD-ERR, 2026-08-20); each `Display` message is lowercase and unpunctuated, per the same guideline. CBOR and syntax errors are relocated; ResolutionError maps field-for-field to the envelope's TheoryError, which interchange re-exports. Evaluation and pattern errors live in pn-document; assignment and acceptance errors live in pn-envelope. The facade retains their variants, nested causes and payloads.

**Listing (Error Taxonomy Display 1)** · `listing:xchg:error-taxonomy-display-1` The Rust block gives the public error variants under (`sig:xchg:error-taxonomy`).

```rust
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ValueError {
    #[error("duplicate map key at entry {index}")]
    DuplicateMapKey { index: usize },
    #[error("byte string is not valid UTF-8 at byte {offset}")]
    InvalidUtf8 { offset: usize },
    #[error("integer {value} lies outside the CBOR integer range")]
    IntegerOutOfRange { value: i128 },
    #[error("simple value {value} is not constructible here")]
    ReservedSimpleValue { value: u8 },
    #[error("floating-point value is not in the admitted canonical form")]
    NonCanonicalFloat,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DecodeError {
    #[error("input ends inside an item at byte {offset}")]
    Truncated { offset: usize },
    #[error("{count} bytes remain after the item at byte {offset}")]
    TrailingBytes { offset: usize, count: usize },
    #[error("head at byte {offset} is not the shortest form for its argument")]
    NonPreferredHead { offset: usize },
    #[error("indefinite-length item at byte {offset}")]
    IndefiniteLength { offset: usize },
    #[error("map keys out of canonical order at byte {offset}")]
    UnsortedMapKeys { offset: usize },
    #[error("duplicate map key at byte {offset}")]
    DuplicateMapKey { offset: usize },
    #[error("floating-point value at byte {offset} is not in shortest form")]
    NonShortestFloat { offset: usize },
    #[error("ill-formed head at byte {offset}")]
    IllFormed { offset: usize },
    #[error("text string at byte {offset} is not valid UTF-8")]
    InvalidUtf8 { offset: usize },
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LabelError {
    #[error("namespace label needs at least two atoms")]
    TooFewAtoms,
    #[error("empty atom at character {position}")]
    EmptyAtom { position: usize },
    #[error("character {found:?} at position {position} is outside the label alphabet")]
    BadCharacter { position: usize, found: char },
    #[error("atom at position {position} begins or ends with a hyphen")]
    HyphenAtEdge { position: usize },
    #[error("namespace label is {length} bytes, over the limit of 255")]
    TooLong { length: usize },
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EnvelopeError {
    #[error("prefix of {given} bytes is too short to carry an envelope")]
    Truncated { given: usize, needed_at_least: usize },
    #[error("document is not a map")]
    NotAMap,
    #[error("key {key} is not an unsigned integer")]
    NonIntegerKey { key: String },
    #[error("key {key} is missing")]
    MissingKey { key: u64 },
    #[error("key 0 does not hold a namespace label")]
    BadLabel(#[source] LabelError),
    #[error("key 0 does not hold a text string")]
    BadLabelType,
    #[error("key 1 does not hold a version triple")]
    BadVersion,
    #[error("content key {key} is not greater than 1")]
    ReservedContentKey { key: u64 },
    #[error("envelope prefix is not canonically encoded at byte {offset}")]
    NonCanonicalPrefix { offset: usize },
    #[error("bytes are not a name of the data language")]
    NotCanonical(#[source] DecodeError),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TheoryError {
    #[error("CDDL syntax error at line {line}, column {column}: {detail}")]
    Syntax { line: u32, column: u32, detail: String },
    #[error("unresolved rule reference {name:?} at line {line}")]
    UnresolvedRule { name: String, line: u32 },
    #[error("theory is not in the assignable fragment: {detail}")]
    NotInFragment { detail: String },
    #[error("theory uses {operator}, which this implementation does not evaluate")]
    Unevaluable { operator: String },
    #[error("`.regexp` pattern is not usable")]
    Regexp(#[from] RegexpError),
    #[error("theories differ in label or major and are not comparable")]
    Incomparable,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RegexpError {
    #[error("pattern is not a well-formed XSD regular expression: {detail}")]
    Malformed { detail: String },
    #[error("engine refused the pattern: {detail}")]
    EngineRefused { detail: String },
    #[error("pattern match exhausted the {budget}-operation budget")]
    BudgetExhausted { budget: usize },
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AcquireError {
    #[error("minor {minor} is not above the ceiling {ceiling}")]
    OutOfOrder { minor: u64, ceiling: u64 },
    #[error("theory pins {found}, not the acquired coordinate")]
    PinMismatch { found: String },
    #[error("coordinate is already held under a different theory")]
    Immutable,
    #[error("theory does not extend the base theory: {detail}")]
    NotExtendingBase { detail: String },
    #[error("minor inclusion fails against minor {against}")]
    InclusionViolated { against: u64, breaches: Vec<InclusionBreach> },
    #[error("theory reaches a restrained value without naming it")]
    ImplicitReach { reaches: Vec<ImplicitReach> },
}

/// One error type for consumers that want one.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)] Value(#[from] ValueError),
    #[error(transparent)] Decode(#[from] DecodeError),
    #[error(transparent)] Label(#[from] LabelError),
    #[error(transparent)] Envelope(#[from] EnvelopeError),
    #[error(transparent)] Theory(#[from] TheoryError),
    #[error(transparent)] Acquire(#[from] AcquireError),
}
```

**Explanation (Error Taxonomy, Context 1)** · `expl:xchg:error-taxonomy-context-1` `Registry` derives `Clone`, which is what the sharing model (`dec:xchg:theory-sharing`) asks of it: a consumer wanting a registry on another thread clones it. `Instrument` and `Under` are exhaustive as sketched — they are the dispatch's instruments, not verdicts, and their arms are the acceptance definition's own closed set; `#[non_exhaustive]` stays on the verdict and error enums, where growth is genuinely expected (`sig:xchg:error-taxonomy`).

**Explanation (Error Taxonomy, Context 2)** · `expl:xchg:error-taxonomy-context-2` The composite operations compose the taxonomy rather than flattening it: `Document::from_canonical_bytes` surfaces `EnvelopeError`, with `NotCanonical` carrying the decoder's located refusal as its source — bytes outside the data language and a canonical value that is not a document are different answers, and the arm keeps them distinguishable. `BadLabel` carries the scanner's refusal of an offered string; `BadLabelType` covers a key-0 value that offers no string at all. `ReservedContentKey` is raised by `ContentKey::new` — inside `try_from_value` keys 0 and 1 are consumed as the envelope before content is read, so no content key at or below 1 can reach it there (`sig:xchg:error-taxonomy`).

**Explanation (Error Taxonomy, Context 3)** · `expl:xchg:error-taxonomy-context-3` `AcquireError::InclusionViolated` carries a `Vec<InclusionBreach>` — a verdict's payload riding inside an error — and that is not a violation of (`crit:xchg:error-or-verdict`) but its consequence: a theory that breaks the invariant is not the kind of thing `acquire` takes, and the verdict explaining why is the error's detail. `AcquireError::ImplicitReach` carries the restraint report's findings for the same reason (`dec:xchg:restraint-enforcement`). The standalone `check_inclusion` (`alg:xchg:inclusion-check`) returns the verdict as a verdict, for the owner's tooling, which is the surface that wants to look at a breach without failing, and `Theory::restraint` does the same for the report (`sig:xchg:error-taxonomy`).

**Explanation (Error Taxonomy, Context 4)** · `expl:xchg:error-taxonomy-context-4` `RegexpError` has three arms. `Malformed` is the pattern the engine reports as not well-formed under XML Schema rules, located where the engine locates it; `EngineRefused` is a well-formed pattern the engine declines for a reason of its own; `BudgetExhausted` is a match that ran past the seam's operation budget, the one arm that arises at match time rather than at `Theory::parse` (`dec:xchg:regexp-engine`). There is no translation arm because there is no translator, the budget arm being the remedy the guard requirement pre-authorized (`[DESIGN-rule:execution:counted-library-work]`), (`[CONCEPT-inv:execution:exhaustion-cannot-masquerade-as-completion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`), (`sig:xchg:error-taxonomy`). The fixed seam budget and its measured corpus are restricted implementation evidence recorded at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, not whole-library account conformance or a runtime measurement promoted to a contract bound.

**Convention (Every error is located)** · `conv:xchg:located-errors` Every `DecodeError` carries a byte offset into the input; every `TheoryError::Syntax` carries a line and column into the CDDL source; every `LabelError` carries a character position; every `Mismatch` and `InclusionBreach` carries the content key it concerns. A parse failure must carry its source location so consumers can report the offending input instead of losing the cause or panicking. `anyhow` appears nowhere: the library exposes typed errors that consumers can inspect.

## Sealed document structs (partly built) · `sec:xchg:document-structs`

**Amendment (Described document structs)** · `amend:xchg:document-structs` The built sealed declaration route uses private serde traversal and finite generated checks for its declared canonical subset. That subset is not the faithful public value boundary or a universal document requirement. Canonical and faithful handling preserve their own contracts, and runtime external CDDL checking is not discharged by debug correspondence for fixed generated types (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:cbor:native-value-distinctions]`), (`[DESIGN-rule:cbor:cddl-structural-checking]`), (`[DESIGN-rule:documents:standalone-declarations]`), (`[RECORDS-dec:extraction:invariant-adoption]`).

**Law (Single instance reading)** · `law:xchg:single-instance-reading` A domain document instance has one immutable complete projection, including the namespace and full version checked by its borrowed envelope case. Its case borrow is sealed for life and the version accessor delegates to that case, not a second tuple. Sealed here describes checked immutable document construction under (`rule:xchg:document-construction`), distinct from credential and file sealing under (`[PEERNETWORK-dec:observe:first-start-route]`) and (`[PEERNETWORK-rule:observe:credential-store-contract]`), and from the act-authentication host seal under (`[PEERNETWORK-amend:identity:host-seal]`); module-private describes visibility alone. The envelope attribute includes the structural document declaration and places module-private wire fields and checked conversion inside its generated module. No public setter, mutable semantic accessor, unrestricted deserializer or independently supplied header can change the instance. A future-case field supplied at construction is refused, never ignored; no alternate patch or floor projection can be returned. Complete canonical bytes, equality and an admitted name refer to that one stamped projection. The immutable one-case stamped projection is built; multiple-case instances remain designed.

**Rule (Additive domain minors)** · `rule:xchg:domain-minor-additivity` In a domain major, each later minor preserves every earlier field's name, type, meaning, wire location and instance requiredness; it never removes, renames, retypes or makes an earlier addition omittable, and earlier instance rules remain in force. A reversal requires a new major and concrete struct within the permanent assignment regime. Before the first stable release, (`[PEERNETWORK-conv:compatibility:experimental-assignment]`) permits replacing the current declaration and registry at 0.0.0. The special initial release pair of (`[PEERNETWORK-inv:interchange:initial-release-patch]`) preserves one body schema and one major-one struct; it is not a reversal or an ordinary major change. Patch changes neither shape nor instance rules. A minor addition takes a new optional envelope content key under (`[RECORDS-inv:interchange:minor-inclusion]`), never extends an earlier body array. This stricter domain instance rule does not amend the theory's optional-key inclusion law. It is designed and unbuilt.

**Invariant (Minor instance presence)** · `inv:xchg:minor-instance-presence` For a declared major, an instance whose borrowed envelope case is at the first assigned minor has exactly the base fields. At each later assigned minor, an instance has exactly every field of an instance at the preceding assigned minor, plus the fields that minor introduces, if any, present together as its named group. A field is introduced only at an assigned minor of its major. The envelope declaration maps minors to structural case groups in pn-document; checked construction and exact reading enforce the predicate in release builds before sealing, with a labelled debug assertion as supplementary evidence. Validation of the typed candidate precedes comparison with the selected case's fixed presence mask under (`rule:xchg:declared-instance-check`); theory membership is supplementary debug evidence for the declared route, not a release stage. Optional-key CDDL may admit a missing selected-minor field that this rule refuses; no default, repair or floor projection follows. The invariant and its assertion are designed and unbuilt. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Argument (Minor presence recurrence)** · `arg:xchg:minor-instance-presence` For assigned minors m0 < … < mk, let B be base fields and Gi the group introduced at mi. The adopted recurrence gives B ∪ G1 ∪ … ∪ Gi, exactly the selected presence mask: introductions occur only at assigned minors, the first case is B, and a later group may be empty. Induction uses (`rule:xchg:domain-minor-additivity`) for persistent fields and instance rules and (`[RECORDS-inv:interchange:minor-inclusion]`) for optional-key theory inclusion; gaps need no intervening case and field values are not frozen. The argument establishes the stated case recurrence, not a release-stage CDDL evaluation (`inv:xchg:minor-instance-presence`).

**Rule (Document construction and publication)** · `rule:xchg:document-construction` The following construction and lazy publication contract describes the resident route; the built storage-backed route is (`rule:xchg:streamed-seal`). A structural document holds its selected generated case contract under (`rule:xchg:document-schema`); the corresponding named schema is borrowed only by debug evidence or by a separate schema consumer. pn-document knows no namespace or version; its provided declared selection compares the trustworthy typed candidate with every case contract and requires exactly one match under (`rule:xchg:schema-selection`), with an inability distinguished from nonmatch. pn-envelope supplies the envelope selection and a namespace-and-major-specific public type over the same sealed publication mechanism; the declared namespace and nominal major bound the set, and its complete version comes from the fixed offered stamp contract whose agreement with case comments and compiled held assignment is lazy debug evidence, never a second mutable header. Construction validates fields, labelled instance predicates, operation constraints, typed and literal bounds, immutable reference roles and checked size arithmetic without serializing or hashing, and compares the candidate's presence with its selected case under (`rule:xchg:declared-instance-check`). Only bindings whose typed validation carries every non-presence constraint use this route. Testing and debug checks establish struct-to-schema correspondence under (`inv:xchg:declaration-correspondence`), rather than evaluating a candidate against CDDL in a release build. A domain Doc contains known role-typed reference words at construction. Its public declaration does not hold a resolved child or defer a child’s name until serialization; subject association is the family opener’s operation under (`[PEERNETWORK-rule:identity:domain-association]`). Construction derives every publication allowance from the immutable fields and descriptor and admits output, codec items, depth, frames and work and shared ownership against the caller's instance allowances before sealing; borrowed validation scratch is admitted for the Arrays subset under (`rule:xchg:document-rows`), while the fixed-width Maps constructor's order check retains only a borrowed previous key and its reader relies on the validated view's order; dynamic collection storage counts actual retained capacity, and all later declared-route reservations share the validation operation's cumulative account after admission against their separate bounds; it reserves no deferred dependency traversal. Publication uses those admitted derived allowances, not a later caller limit. Typed admission counts the generated all-build production accounting layout and dynamic semantic storage; debug-only evidence storage is excluded so a supplied typed allowance has the same boundary in debug and release. A retained read admits the input, canonical validation, field work, typed storage and retained output it uses, without deriving a writer plan. Fixed declaration/schema agreement is lazy debug evidence at first use, with its bounded result retained; no release binding setup or caller-selected evidence allowance is introduced. Lazy first byte demand serializes the complete projection through the canonical profile into storage admitted before seal, with no fallback allocation or partial result; a separate once cell publishes an admitted production name from those same bytes, including under concurrent demand. Completed demands retain the same publication and name; publication consumes its reservation only once, while an unwound hash may be retried. Writer and reservation correctness obey (`inv:xchg:document-budget`), not a public defect outcome. The expansion-support writer returns distinct reservation, writer and extent causes for arbitrary callers; only the generated Doc applies the construction argument and labelled debug assertions before its unreachable defect arms. The family owns the declaring module and preserves its construction discipline: code inside that module can bypass the generated privacy boundary and is outside the arm’s exclusion argument. Generic declared-document Hash remains designed without a current consumer; when admitted, it feeds retained complete bytes to the caller's state and never substitutes the cached name. Infallible publication needs no change to the existing Hash trait; this cut adds only the production-name consumer. Enveloped names include namespace and stamp; a private content form has no competing production name. No naming operation performs lookup, signing, randomness, time or authority assessment. Field and case access demand neither bytes nor names. Any later collector must retain the reservation or an equivalent pre-charged pool claim so that refilling remains infallible. The one-case construction and byte-publication route is built for its finite scalar/known-word profile and the admitted complete-body Arrays and fixed-width Maps subsets and the resident whole-body Sequences subset under (`rule:xchg:document-sequences`); this grants no identity or recipe. Case-presence selection remains designed.

**Explanation (Document Construction, Context 1)** · `expl:xchg:document-construction-context-1` Retained-byte publication and lazy name caching preserve correspondence only when the selected recipe hashes the same complete retained bytes. The library's self-describing name contract is distinct from the existing fixed-width role word; native and declared domain roles do not supply wire declarations by themselves. Field access need not demand bytes or names (`[DESIGN-rule:documents:self-describing-cbor-names]`), (`[DESIGN-rule:composition:retained-byte-name-checking]`).

**Rule (Streaming sealed publication)** · `rule:xchg:streamed-seal` The built storage-backed route validates and emits a generated finite typed projection into private caller-supplied staging, using the existing canonical codec and a fresh state of its declared StoredBinding role's recipe through pn-hash. Each pass charges its checked fixed and per-byte work, and the live state plus peak auxiliary workspace is admitted before emission. A bounded producer supplies each definite container count before its head and yields cells in order. The driver admits source calls, shape and sequence checks, byte copying, encoding, hashing and storage work before performing them. Counts and producer exhaustion are checked; they are not trusted length plans. The same cumulative account bounds the whole operation, including actual retained capacities, live workspace, stored capacity and all read-back work. A private failure latch prevents source, codec, storage, cancellation or resource failure from reaching freeze or returning a partial product. Successful complete emission establishes the candidate length and name, consuming freeze yields the immutable snapshot, and bounded full read-back recomputes its length and name. The returned name equals the declared role's recipe over the complete frozen bytes as read back by a fresh state, and the returned length equals their read-back extent; both must agree with the emission candidates before the pair returns. It accepts no independently supplied name or replacement storage. Cleanup failures preserve the primary failure and can leave only unassociated private storage. Name and lease-handle access after seal need no I/O; later storage delivery remains fallible under (`rule:xchg:stored-reading`). Private staging and its cumulative storage account, the source claim, typed source trait and latched permit, the checked pull boundary, generated flat-sequence producer, its publication driver and emission hashing, freeze, mandatory read-back and declared-name acceptance are built. This is no family, recipe or storage-backend admission.

**Signature (Stored publication seam)** · `sig:xchg:stored-publication` The existing storage-backed publication interfaces provide private staging, checked capacity/work reservations, an immutable frozen snapshot and complete read-back correspondence under consumer adapter assumptions. Their counters do not yet prove the whole-library allowance: library-owned formatting, cleanup and observation must be included. Consumer callback-interior cost scope remains a named accounting question. Stored metadata and leases do not promise permanent availability or authenticate a producer (`[DESIGN-rule:composition:composition-boundary]`), (`[DESIGN-rule:graphql:limited-evidence-claims]`), (`[DESIGN-rule:execution:counted-library-work]`).

**Rule (Declared instance check)** · `rule:xchg:declared-instance-check` The declared route separates checked typed validation from comparison with a selected schema case. In every build, construction and reading enforce the admitted wire profile, complete member shape, field constraints, labelled instance predicates, operation policy and resource bounds before a sealed value escapes. Every non-presence constraint of the case must have a checked type, adapter or declared predicate that enforces it; an unsupported binding is not admitted, and supplied CDDL cannot opt into this route. Case variation within a structural binding is presence variation over one fixed member layout and common non-presence constraints. The declaration generates at compile time a constant instance contract for each offered case, with that layout and an expected presence mask; it does not infer required instance presence from optional-key CDDL. The candidate's mask is computed from actual fields during checked validation. Comparing those masks is the selected-case check, not a substitute for that validation. Enveloped reading selects the declared namespace and offered major/minor first, validates the complete borrowed candidate and presence, and selects the exact patch afterwards under (`[PEERNETWORK-rule:identity:document-family-order]`); offered patches share the body's contract. A borrowed candidate is not a sealed document and allocates no owned typed collection before the patch stage. Checked row candidates follow (`rule:xchg:document-rows`); reserved validation scratch may hold borrowed keys or positions, but the owned family collection is materialized only after the exact patch succeeds. Struct-to-schema correspondence is established under (`inv:xchg:declaration-correspondence`), in review, testing and debug checks; declared release reads and construction do not run the general CDDL evaluator. Generic acceptance, supplied-schema evaluation and existing built operations keep their checks until coordinated replacement. The required-field one-case structural and envelope routes are built; generated optional-case masks and their comparison remain designed.

**Signature (Independent hash pair)** · `sig:xchg:hash-pair-api` The independent hashing interface accepts bytes and returns a deterministic digest with algorithm identity, fixed length for that algorithm and published vectors. Chunk boundaries do not change the result, and finish without new writes does not reset or change it. BLAKE3-32 is supplied initially; other lengths are not prohibited. CBOR name layout and name checking belong above hashing. The existing 32-byte signature remains a migration limitation until the interface is changed (`[DESIGN-rule:composition:minimal-hashing-contract]`), (`[DESIGN-rule:composition:hash-test-vectors]`).

**Signature (Native naming interface)** · `sig:xchg:native-naming` The existing native carrier binds a consumer recipe to retained bytes and a fixed 32-byte role word. Its native/declared role exclusion is a review premise, not a compiler guarantee. This facility proves only conditional byte correspondence, grants no domain validity or standalone library-document status, and is not the self-describing reference format. Native grammar and external identity remain consumer concerns (`[DESIGN-rule:documents:accepted-external-byte-sets]`).

**Signature (Declared naming interface)** · `sig:xchg:declared-naming` The existing declared name cell applies its compiled role recipe to the instance's complete retained bytes. The target library name records algorithm, kind and digest and identifies the covering profile for reproducible claims; a Rust role word alone is not that name. Migrating a consumer domain recipe requires explicit coordination and does not silently rebind an old identity (`[DESIGN-rule:documents:self-describing-cbor-names]`), (`[DESIGN-rule:composition:minimal-hashing-contract]`), (`[DESIGN-rule:composition:reproducible-name-checking]`).

**Rule (Native retention and correspondence)** · `rule:xchg:native-retention` pn-document's built NativeBytes<R> privately retains a ByteLease and a Name<R>, where R implements NativeNameRole under (`sig:xchg:native-naming`). retain(preimage, limits) takes an already selected slice and InstanceLimits, returns ResourceFailure or the complete carrier, and accepts no digest, mutable storage, claimed length or alternate recipe operand. Its bytes(), len(), is_empty() and name() accessors expose the same immutable retained subject and computed word. The constructor checks all arithmetic and allowances, reserves and copies through the existing allocation ledger, then hashes that retained copy through a fresh recipe state before returning. For input length n, work is n plus WORK_PER_BYTE times n plus FIXED_WORK; scratch is the state size plus AUXILIARY_BYTES; typed storage is the carrier layout plus shared-owner size. Input and output ceilings each bound n, validation_work bounds that work, scratch_bytes bounds that workspace, and typed_bytes bounds that typed storage. Work overflow is Representation; the scratch and typed sums are compiled constants whose overflow fails the build; a failed ceiling is Limit before allocation or recipe execution. The existing byte reservation and shared-owner allocation behavior remains; output bounds retained extent rather than physical allocator capacity. Canonical allocation, codec and depth allowances are unused because this route performs no CBOR decoding, evaluation or writing. Generic Hash feeds the entire retained bytes to the caller's state again, without substituting the name or granting that state production standing. NativeBytes establishes only the correspondence of (`[RECORDS-inv:identity:document-name-bytes]`), conditional on recipe conformance. An external-standard construction retains its standard's recipe; a platform-defined construction over native bytes uses BLAKE3 under (`[PEERNETWORK-rule:identity:platform-hash]`), without either selection itself admitting an identity. A recipe's initial state may carry its own fixed domain separator, including one required by an external standard; that separator is part of the recipe under (`[PEERNETWORK-def:identity:recipe]`), neither a transport frame nor served bytes. A platform-defined native construction owes the framing comparison of (`[PEERNETWORK-arg:identity:platform-hash-framing]`) at its admission, including applicable unframed canonical-document siblings. The domain owns grammar, correct preimage selection and its checked Doc or witnesses, under (`[PEERNETWORK-rule:identity:domain-association]`) and (`[PEERNETWORK-rule:identity:admission-order]`). A known reference carries the exact word without lookup or an algorithm tag; its surrounding consumer contract supplies the role and recipe. Native retention is built and covered by protocol-only byte/name, allocation, limit, lease and generic-feed controls; it adds no grammar to (`[RECORDS-lang:interchange:data-language]`) and leaves concrete recipe admission and streaming sealed publication designed under their respective owners.

**Signature (CBOR serde profiles and references)** · `sig:xchg:cbor-serde-api` The codec supplies faithful and explicitly selected deterministic handling through shared grammar machinery. Faithful handling preserves order, shape and admitted values; deterministic handling checks the identified profile without repair. A named embedded child retains its own form and protected bytes. The current fixed-width Ref adapter is a legacy helper, not the self-describing document reference, and present scalar/chunk restrictions remain implementation limitations. Counting and writing share the applicable work account (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:cbor:native-value-distinctions]`), (`[DESIGN-rule:composition:named-child-carriage]`), (`[DESIGN-rule:composition:name-only-reference]`), (`[DESIGN-rule:execution:counted-library-work]`).

**Table (CBOR Serde API Display 1)** · `tab:xchg:cbor-serde-api-display-1` The table compares canonical and general CBOR profile operations under (`sig:xchg:cbor-serde-api`).

|Matter|Canonical mode|General mode|
|------|--------------|------------|
|Heads and lengths on write|Preferred heads, definite lengths only|Preferred heads and definite lengths when known; explicit streaming/unknown-length sequence or map uses indefinite form. No random choice or padding generator.|
|Heads and lengths on read|Refuse wider spellings, indefinite lengths, trailing items|Admit legal wider heads and indefinite arrays/maps; chunked text and bytes are refused until staged reading is admitted. Still refuse malformed breaks, chunk kinds, UTF-8, reserved codes, trailing or truncated input.|
|Map order|Require canonical encoded-key order; never sort|Preserve supplied iteration order; accept received order.|
|Duplicate map keys|Refuse|Refuse under selected key semantics; transport requires decoded text-key equality for admitted spellings, including wider heads. Chunked spellings await staged reading.|
|Integers|Existing document profile: unsigned through u64; signed events refused|Signed through i64 plus unsigned u64 without a signed intermediate; no u128/i128 bignum conversion.|
|Floats|Refused by the initial typed document profile; legacy Value language unchanged|Finite f32/f64 only; write deterministic preferred spelling for that value with existing scalar machinery; accept wider finite spelling. NaN and infinities refused for the named consumers.|
|Tags, char and arbitrary simple values|Refused by this serde profile|Refused initially; neither named consumer needs them. Existing generic Value API retains its admitted full language.|
|Null and booleans|Unit/unit struct null; bool|Same; null is an ordinary transport value, not missing.|

**Rule (Public bridge and sealed traversal)** · `rule:xchg:public-bridge-boundary` A successful bridge publishes exactly one complete result under its selected representation contract and allowance; a failed traversal supplies no successful completion. Sink prefixes remain private or explicitly unsuccessful. Document form is declared, not universally canonical, and named children retain their own encoded bytes. Arbitrary callbacks establish neither conformance nor resource discipline by their existence (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:composition:named-child-carriage]`), (`[DESIGN-rule:composition:independent-child-forms]`), (`[DESIGN-rule:execution:counted-library-work]`).

**Invariant (Completed public traversal)** · `inv:xchg:bridge-publication` A successful bridge result publishes exactly one completed root whose selected member counts, recursive profile and resource accounting agree with the traversal; a failed or unfinished traversal publishes no result. For the built sink bridge only, published result means the successful completion returned by the bridge, not bytes already written to the caller's sink, because an arbitrary sink cannot withdraw bytes it has accepted. Such bytes may include a failed prefix and carry no publication standing; only private staging under (`rule:xchg:streamed-seal`) can present a sealed instance. This scopes the sink extension without weakening the resident slice bridge's failed-output cleanup or its existing completion witness. This is the publication property of (`rule:xchg:public-bridge-boundary`). The bridge completion assertion and its should-fail witness are built. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Signature (Structural documents and schema services)** · `sig:xchg:document-layer-api` Structural checking, retained-byte publication and optional generated-schema builders remain lower-level document facilities. Standard library documents additionally carry internal reading declarations; CDDL contract/query kinds have the exact-text and runtime checking contract. A provider-generated schema is not the sole authority for an external contract, and fixed role words are not self-describing names (`[DESIGN-rule:documents:standalone-declarations]`), (`[DESIGN-rule:documents:namespace-allocation]`), (`[DESIGN-rule:documents:self-describing-cbor-names]`), (`[DESIGN-rule:documents:distinct-declaration-roles]`), (`[DESIGN-rule:documents:two-deterministic-contract-kinds]`), (`[DESIGN-rule:documents:exact-cddl-text-body]`), (`[DESIGN-rule:documents:contract-head-directives]`), (`[DESIGN-rule:documents:cddl-query-contents]`), (`[DESIGN-rule:composition:name-only-reference]`).

**Explanation (Document Layer API, Context 1)** · `expl:xchg:document-layer-api-context-1` Their built and designed status is stated under (`rule:xchg:document-schema`), (`sig:xchg:document-layer-api`).

**Invariant (Sealed bytes satisfy their case)** · `inv:xchg:document-description` A constructed document's first published bytes, and the supplied bytes a declared read accepts, are members of the borrowed schema case's held theory and satisfy that case's declared instance rules. This follows from the admitted declaration-to-schema correspondence of (`inv:xchg:declaration-correspondence`), checked typed construction and selected presence under (`rule:xchg:document-construction`), and the canonical serialization. First publication is additionally evaluated in debug builds under (`rule:xchg:exact-document-reading`); a release read or construction does not re-establish correspondence by evaluating CDDL. Its debug membership assertion is built for the one-case scalar/known-word profile and the admitted complete-body Arrays and fixed-width Maps subsets. Resident sequence membership evidence is built under (`rule:xchg:document-sequences`); source-backed membership evidence remains designed under (`rule:xchg:stored-reading`); they require focused independent byte controls and positive evidence, not a successful skip. Its predicate is deliberately non-const because preparation and evaluation require bounded work and storage; predicate execution, arguments and evidence state are absent from release builds. Per-instance evaluation uses the admitted instance allowances; only mismatch asserts, while inability is an observed skip counted as neither successful evidence nor a public refusal. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Invariant (Publication within reservation)** · `inv:xchg:document-budget` A sealed document's or schema instance's serialization writes only into output and scratch reserved, or covered by a pre-charged pool claim, before the instance escaped, and publishes no partial buffer. This is the reserved-publication property of (`rule:xchg:document-construction`) and, for a schema instance, of (`rule:xchg:document-schema`). The complete sealed-publication obligation remains the invariant. The reserved public-profile writer replaces the retired private bridge, and pn-document publication returns distinct closed causes for a support writer refusal; the generated Doc's labelled budget assertions guard its own fixed writer; output and frame extents are admitted before sealing, and a complete lease alone escapes. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Rule (Stamp relation)** · `rule:xchg:stamp-relation` pn-envelope supplies a declared stamp relation and exact offered-case mechanism without a consumer release feature or pre-stable build restriction. The per-declaration stamp relation decides whether the stamp has the nominal major or is exactly the one alias stamp selected by the declaration, for its offered stamp at compilation and for each received header, and is not release selection. Alias matching establishes no theory, body, byte or release relation. Reading retains the received full version and accepted bytes under (`inv:xchg:exact-document-version`) and never converts an alias-stamped instance into a nominal-major stamp.

**Rule (Exact domain reading)** · `rule:xchg:exact-document-reading` The following contiguous-input route retains its stages; the designed source-backed realization is (`rule:xchg:stored-reading`). An enveloped domain read is the shared staged operation in pn-envelope above pn-document, never unrestricted serde deserialization. It applies operation prerequisites, protocol and input limits, complete canonical validation, header and namespace, exact held registry or, for a fixed declaration, its generated case contract and operation selection under (`rule:xchg:stamp-relation`) for the offered major/minor, a borrowed typed candidate's complete shape, field and labelled instance validation, comparison with the selected minor's fixed presence mask, patch restriction selecting the exact comment-bearing case, then bounded owned materialization and sealing. Candidate validation uses the existing canonical view and checked field adapters; it neither allocates a typed collection before the patch stage nor evaluates CDDL in a release build. All offered patch cases of that minor must have equal shape and predicates before they are offered, so an unoffered patch does not outrank a malformed body under (`[PEERNETWORK-rule:identity:document-family-order]`). The received instance retains its accepted bytes and its selected generated case contract matching the complete received stamp; its schema correspondence is lazy debug evidence, not a release schema borrow. It neither repairs bytes nor chooses a floor. Unknown fields are not discarded and absent fields are not defaulted except where the selected explicit member-omission mapping and instance rule permit them. Generic tolerant acceptance and general transport decoding do not construct a domain instance. Construction uses the same checked field adapters, instance predicates and case-presence comparison under (`rule:xchg:declared-instance-check`). Debug construction checks the declaration-to-schema correspondence without serializing or hashing; debug reading additionally evaluates the supplied accepted bytes before sealing, and debug first publication evaluates the complete bytes before publishing them. Focused inverse tests exercise the declared reader and separately evaluate its accepted bytes with the existing engine. No inferred draft or successful example establishes the correspondence for an unrestricted schema. Declared instance and field refusals remain ordinary; generated materialization copies the validated typed candidate after exact selection and resource admission, without returning an implementation-defect cause. Validated-view cursor and conversion arms carry their construction arguments; supplied-input and allocation refusals retain their establishing stages. Generic evaluation retains its structured nested causes, and existing built operations retain their evaluator, budgets and refusal order until their coordinated replacement. The one-case declared route is built; multiple-case presence comparison and minor indexing remain designed.

**Explanation (Exact Document Reading, Context 1)** · `expl:xchg:exact-document-reading-context-1` The marker's unbuilt domain adapter is an explicit example: unheld major and unassigned minor remain VersionRejected, while a held but unoffered exact assignment, or an offered one whose patch has no offered case, returns UnsupportedMeaning(stamp) and maps to unavailable interpretation, with no decoded value, body-validation claim or successful byte slice. An offered `(minor, patch)` case validates its selected shape and retains that literal patch. Generic tolerant validation remains a separate interchange result. The 80-byte marker ceiling and existing lineage-error precedence remain. This changes no admitted marker recipe, identity, historical carrier or existing MD1 records result (`[PEERNETWORK-rule:identity:marker-read-order]`), (`rule:xchg:exact-document-reading`).

**Rule (Stored reading and delivery)** · `rule:xchg:stored-reading` The designed stored reader stages external bytes privately under bounds and obtains one immutable candidate before interpreting it. Complete canonical validation precedes header and major/minor selection, full declared shape and predicate checking, and exact patch selection under (`rule:xchg:exact-document-reading`). Staged byte storage is not owned semantic collection materialization or a completed association. The existing codec reader and cursor owner gains bounded source access, shared head and canonical checks, absolute offsets and metered refillable workspace; no parallel domain parser or complete resident byte buffer is required. Large encoded map keys are compared through bounded source windows with every read and comparison charged. The document evaluator and adapters reuse that source access with independently charged passes. External or reopened bytes retain full release validation, even if an earlier writer produced them. An expected name is compared with the computed complete name, never installed as an answer. A retained lease identifies the same immutable snapshot, not an infallible storage device. Verified delivery recomputes complete length and recipe result, returns failure on unavailable, truncated or changed bytes, and never substitutes another object under the cached name. A destination requiring atomic acceptance stages transferred bytes until successful completion; failure may already have written a private prefix. Stored field traversal is fallible; the family obtains checked operands before completing any association under (`[PEERNETWORK-rule:identity:domain-association]`). These interfaces do not change the existing resident byte lease or admit a concrete storage adapter.

**Invariant (Sealing follows every earlier stage)** · `inv:xchg:document-stage` A byte read owns and seals a document only after every stage that (`rule:xchg:exact-document-reading`) places before owned materialization has succeeded for that input. The earlier borrowed typed candidate is private, confers no document status and cannot escape as a sealed value. The bounded staged reader and its assertion remain built; the one-case declared route now supplies borrowed validation, exact-stamp selection and sealing in that order. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Invariant (Exact case on reading)** · `inv:xchg:exact-document-version` A domain document sealed by a byte read borrows the offered envelope case whose checked namespace and complete version equal the received envelope's; no floor, alternate patch or other case stands for it. This is the received-case association required by (`rule:xchg:exact-document-reading`), supplied by the envelope above the version-free structural document layer. Its exact-stamp seal assertion is built for the one-case declared envelope route. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Rule (Structural schema selection)** · `rule:xchg:schema-selection` For admitted declared bindings the provided structural selector compares a trustworthy typed candidate's presence against every offered case contract and succeeds only with one definite match and definite nonmatch of all others. An inability is not nonmatch; equal masks, including cases distinguished only by gloss, refuse Ambiguous. All non-presence constraints are common checked type and instance constraints under (`rule:xchg:declared-instance-check`); a set needing different value-dependent case tests is not admitted to this selector. A policy override may select a case but cannot bypass typed validation, presence, predicates or checked instancing. Construction neither serializes nor names; reference fields are known words checked by the declared field validators, and checked row fields follow (`rule:xchg:document-rows`). Reading validates actual supplied canonical bytes through checked adapters. Arbitrary supplied schemas and generic registry acceptance retain evaluation, not this declared selection shortcut. Inferred default CDDL is a draft with unobserved alternatives and bounds unresolved, not a repository schema definition. Repository definitions are completed Rust values whose generated CDDL is publication. These selection rules are designed and unbuilt.

**Invariant (Definite structural selection)** · `inv:xchg:definite-schema-selection` A default declared structural selection returns a case only after every offered case has a definite presence-match result and exactly one matches the candidate's actual presence; an override does not lend a document before its selected presence contract and checked instance constraints hold. This is the selection property of (`rule:xchg:schema-selection`) and (`rule:xchg:declared-instance-check`). An inability is not a nonmatch. This invariant is designed and unbuilt. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Rule (Envelope schema selection)** · `rule:xchg:envelope-schema-selection` The generated envelope route compares fixed namespace/version and compiled bindings, with supplementary lazy debug evidence. It is not the runtime acceptance path for fetched CDDL contracts: those require exact text, mandatory head directives and agreement with their query document after name checking. Runtime input checks are not replaced by fixed-definition debug checks (`[DESIGN-rule:documents:two-deterministic-contract-kinds]`), (`[DESIGN-rule:documents:exact-cddl-text-body]`), (`[DESIGN-rule:documents:contract-head-directives]`), (`[DESIGN-rule:documents:cddl-query-contents]`), (`[DESIGN-rule:graphql:contract-retrieval-agreement]`).

**Invariant (Declared envelope pair)** · `inv:xchg:declared-envelope-pair` Every constructed or read stamped document belongs to its public struct's declared namespace, and its wire stamp has the declared nominal major or is exactly the one alias stamp explicitly selected by that declaration; with no alias selected, only the nominal major is allowed. The generated case contract, corresponding schema value and executable envelope agree with that declaration. Agreement among these fixed operands is lazy debug evidence; comparison of received bytes or a requested constructor case with the declared pair remains an ordinary runtime check. This is the declaration association of (`rule:xchg:envelope-schema-selection`). Its seal assertion is built for the one-case declared envelope route. The declaration fixes namespace, nominal major, relation and offered case; compile-time admission, runtime header checking and seal assertions use the same predicate, while debug evidence checks the schema and offered full stamp. This relies on admitted declaration correspondence and the unchanged exact-case and stage checks. Type uniqueness per stamp is not claimed. Within one selected registry, coordinate permanence (`[RECORDS-inv:interchange:permanence]`) and debug evidence keep overlapping admitted declarations on the one assigned theory: evidence checks that the coordinate is assigned and checks the binding against the supplied schema; association of that schema with the assigned theory remains a reviewed premise. Alias matching establishes no theory, body, byte or release relation. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Rule (Document declaration and schema)** · `rule:xchg:document-schema` The existing compiled declaration route supplies a finite checked wire contract and supplementary debug correspondence to a generated schema. Keep it as an optional lower-level helper, not the sole means of accepting CDDL contracts or defining all document forms. External contracts remain runtime input, and standard CDDL documents preserve exact text with single-source head directives (`[DESIGN-rule:cbor:cddl-structural-checking]`), (`[DESIGN-rule:cbor:runtime-descriptions]`), (`[DESIGN-rule:documents:two-deterministic-contract-kinds]`), (`[DESIGN-rule:documents:exact-cddl-text-body]`), (`[DESIGN-rule:documents:contract-head-directives]`), (`[DESIGN-rule:documents:cddl-query-contents]`).

**Explanation (Document Schema, Context 1)** · `expl:xchg:document-schema-context-1` The built generated-binding subset, bounded publication and debug correspondence evidence remain implementation capabilities. General runtime contracts, declaration-bearing forms and self-describing names require the new layer design; present one-case or collection restrictions do not settle it.

**Invariant (Declared binding corresponds to its schema)** · `inv:xchg:declaration-correspondence` An admitted declared binding's wire layout, field validators and labelled instance predicates enforce the constraints of its provider's schema value, and its fixed case-presence contract identifies exactly the member positions and instance presence prescribed for that case. Its canonical traversal describes those same fields, including the known reference words and checked row descriptors of (`rule:xchg:document-rows`); row shape, bounds, order, uniqueness and emptiness predicates agree with the schema and the declared instance rules. Optional-key theory inclusion does not require equality between the theory's inhabitants and the stricter instance set. This is the compiled binding correspondence required by (`rule:xchg:document-schema`) and (`rule:xchg:declared-instance-check`). Review and focused tests establish it with lazy first-use debug assertions; release runs neither that check nor its provider and contains no evidence cache or diagnostic arguments on the declared route; the fixed provider and allowance paths are type-checked without loading them. Release use requires that the exact source commit has passed the verification entry, including witnesses that deliberately break the fixed agreement and reach its assertions and, for each admitted declaration, a debug construction and read that reach its own evidence cell under (`[PEERNETWORK-rule:testing:confidence]`). This is an evidence prerequisite, not a runtime gate-status check. Shared generation ties the descriptor, wire and profile to one declaration; the schema comparator independently checks their fixed agreement before a debug operation proceeds. A missed fixed disagreement can therefore cause a wrong release projection or a refusal of a conforming document; it is not silently converted to a public setup refusal. Its comparator and debug assertion are built for the one-case scalar/known-word profile, the complete-body Arrays reference-pair descriptor including its declared instance-rule metadata, and the complete-body Maps descriptor with independent fixed byte widths and zero-or-more entries. The map comparator checks the provider's repeated typed-key member and both cell widths against the declared canonical map layout; it does not infer reference semantics from a byte width. The built resident sequence comparator compares flat occurrence, exact width, whole-body placement and declared order, distinctness and emptiness rules under (`rule:xchg:document-sequences`), and compares descriptor element kind with its typed wire adapter; a byte-string schema alone proves no reference role, and canonical encoding establishes no array order. Designed stored projection evidence follows the same binding and uses bounded source access under (`rule:xchg:stored-reading`), with inability remaining incomplete evidence. Predicate meaning remains an obligation of the labelled rule, its review and focused positive and negative controls; equal metadata alone does not establish a callback. The comparator is deliberately non-const: resolving the held schema and checking its finite correspondence can allocate and refuse under the declaration's evidence limits. The comparator, its cache and diagnostic arguments are absent from release builds; inability is incomplete debug evidence, not a public refusal or a successful comparison. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Invariant (Schema publication corresponds to its value)** · `inv:xchg:schema-publication` For the optional generated-schema facility, a frozen printer projection round-trips the provider's rules and ordered comments. This property does not promise preservation of external text and does not authorize normalization of a standard CDDL document's body; that body retains its exact selected bytes (`[DESIGN-rule:documents:exact-cddl-text-body]`), (`[RECORDS-dec:extraction:invariant-adoption]`).

**Invariant (Checked schema instance)** · `inv:xchg:schema-description` A lent schema value is the checked immutable value of its named provider. For a fixed declared binding, offered-case, provider, instance-rule and applicable assignment agreement are established by bounded lazy debug evidence at first use under (`rule:xchg:document-schema`); failed evidence asserts and lends no debug evidence token. A declared release instance uses its generated finite contract and lends no schema value, so it performs no schema setup, provider acquisition or agreement check. Wire correspondence, known-word validation and row descriptors obey (`inv:xchg:declaration-correspondence`); the envelope adds its fixed declared-pair, assignment and reserved-comment correspondence to that evidence. Generic externally supplied schema values and assignments retain their runtime checks and returned refusals. Instance bounds and reservations remain checked in every build because their operands are supplied values and allowances. Its lazy fixed-binding evidence assertion is built for the one-case structural and envelope routes. This invariant is adopted under (`[RECORDS-dec:extraction:invariant-adoption]`).

**Rule (Optional values and references)** · `rule:xchg:document-values` Optionality and omission follow the declared position contract; generic Option carriage grants no domain minor policy or GraphQL omission/null semantics. References carry self-describing names without implicit lookup, and a document scalar contract supplies the expected kind. Existing fixed-word adapters remain scoped compatibility helpers (`[DESIGN-rule:composition:name-only-reference]`), (`[DESIGN-rule:graphql:input-coercion]`), (`[DESIGN-rule:graphql:null-and-undefined]`), (`[DESIGN-rule:compatibility:mechanisms-without-host-policy]`).

**Rule (Checked row fields)** · `rule:xchg:document-rows` The declaration surface includes checked list-of-rows fields, owned by pn-document and generated by pn-document-derive, rather than a family-local parser before sealing. A generated finite row descriptor records the existing wire collection kind, row arity and cell adapters, nested row shape, bounds and declared order, uniqueness and emptiness predicates. Array rows stay arrays; a frame stays its admitted map of key/value pairs. The borrowed row candidate uses the existing validating CBOR cursor and exposes no unchecked public constructor or new generic value model. The admitted complete-body subsets are Arrays of reference pairs and Maps of fixed-width byte-string keys and values under (`rule:xchg:document-byte-maps`). Whole-body flat Sequences are built under (`rule:xchg:document-sequences`). Row-cell name lists remain outside this subset pending a designed enclosing row form with its amount and name-list cells, including the needed sibling collections; no positional sequence placement is admitted here. In complete-body placement the envelope body is the declared array or map itself, without an extra field container; borrowed validation, emitted profile and publication planning describe that same placement. Every build checks the admitted subset's constraints before sealing under (`rule:xchg:declared-instance-check`); the general CDDL evaluator remains correspondence evidence in debug and tests, not the release row validator.

**Explanation (Document Rows, Context 2)** · `expl:xchg:document-rows-context-2` Labelled body predicates over sibling row fields are part of the same declaration surface and run after all participating borrowed field shapes are checked, before the exact patch and owned collection materialization; disjoint sorted lists are compared in one merge pass. The complete-body Arrays route uses that predicate stage and supplies its sole checked Rows operand directly to its callback, so the callback needs no dynamic operand-kind recovery from its fixed descriptor. The complete-body Maps route checks key order and uniqueness during typed construction and takes them from the validated view during reading, without a body callback. Multiple sibling row fields and other sorted collections remain designed. The descriptor and predicates participate in (`inv:xchg:declaration-correspondence`). The acts-pair shape is the first foundation consumer and focused control; it does not admit or claim a built ActsDoc family before that family’s theories and operations are supplied. Evidence covers a valid ordered and empty list, bad cell shape, nonadjacent duplicate act, preservation of a deliberately nonlexicographic authoritative order and refusal before owned allocation. The ActsDoc family supplies its ordered association evidence separately under (`[PEERNETWORK-rule:identity:domain-association]`); the foundation controls do not establish accepted-set completeness. Complete-body Arrays reference pairs, their bounded borrowed uniqueness scratch and heap-based distinctness, body-predicate stage and synthetic acts-pair evidence are built. This family cut builds ActsDoc using that route; other transport row forms are admitted by their owning foundation cuts. Of those other row forms, complete-body Maps of fixed-width byte-string keys and values, their adjacent constructor order check and synthetic schema correspondence evidence are built (`rule:xchg:document-rows`).

**Argument (Bounded row uniqueness work)** · `arg:xchg:row-uniqueness-work` For the first Arrays reference-pair predicate under (`rule:xchg:document-rows`), reserve n borrowed-word slots and admit H(n) = 132 n floor(log2 n) + 36 n work before iterative heapsort and adjacent comparison, with H(0) = 0. Heap construction has at most n roots and extraction at most n sifts; each descends at most floor(log2 n) levels, with at most two 32-byte comparisons and one swap per level. Their comparisons consume at most 128 n floor(log2 n) units; swaps and loop/index work fit the remaining 4 n floor(log2 n), and the adjacent scan and outer loops fit 36 n. The descriptor's reference width is fixed; checked arithmetic and scratch admission precede use. Sorting only the borrowed scratch preserves authored order. This gives O(n log n) work and O(n) scratch without a quadratic all-pairs scan or a second index. These are the implementation's own admitted charges, not a dependency counter or a service allowance.

**Rule (Fixed-width byte map bodies)** · `rule:xchg:document-byte-maps` A complete-body Maps declaration binds an ordered vector of fixed-width byte-string key/value pairs to the envelope body map, with no per-entry tuple or extra body container. The key and value widths are independent declaration constants. Empty maps are admitted. Keys are strictly increasing in canonical encoded order under (`[RECORDS-lang:interchange:data-language]`), which for one fixed byte-string width is lexicographic payload order; values are plain bytes and may repeat. This order belongs intrinsically to the collection adapter rather than an optional body callback because it is required by the canonical map language. Construction refuses equal or descending supplied keys without sorting or repair, since sorting would conceal the supplied order and deduplication could discard supplied information. Reading takes strict order and uniqueness from the validated view, establishes the selected body's key and value widths in encoded entry order with key before value, and establishes the complete borrowed body before exact patch selection and owned collection admission under (`rule:xchg:exact-document-reading`). The constructor's adjacent order comparison establishes uniqueness in the same traversal, without uniqueness scratch; the reader does not repeat the canonical comparison. Every declared-route traversal and comparison after canonical validation is admitted before execution with checked arithmetic; canonical validation keeps its input and allocation bounds. Typed construction likewise admits its traversal and comparisons before execution with checked arithmetic, and inability remains distinct from structural refusal. Typed retention counts actual vector capacity, and publication derives and reserves the map head and both byte-string contributions for every entry under (`rule:xchg:document-construction`). The provider's schema, descriptor and canonical profile agree under (`inv:xchg:declaration-correspondence`); release validation uses typed adapters, not schema evaluation or descriptor-defect recovery.

**Argument (Adjacent byte-map order work)** · `arg:xchg:byte-map-order-work` For n entries of key width K, typed construction under (`rule:xchg:document-byte-maps`) compares only adjacent keys, admitting max(n−1, 0) times (K+1) units before those comparisons in addition to its charged cell visits. Each comparison inspects at most K payload bytes; the remaining unit covers comparison dispatch. Strict increase implies pairwise distinctness by transitivity, so no additional uniqueness scan or key collection is required. The previous key is borrowed from the immutable typed candidate, giving constant auxiliary order state. Reading obtains strict order and uniqueness from the validated view and charges only its subsequent shape and materialization work, without a second order comparison. This is linear in the supplied key bytes for a fixed declared width; the independently charged canonical, schema-evidence and materialization traversals remain distinct operations. Checked arithmetic precedes admission, and exhausted work establishes no verdict about an unvisited suffix.

**Rule (Flat checked sequences)** · `rule:xchg:document-sequences` The existing flat-sequence adapter supports a finite subset with fixed-width byte cells, strict order and distinctness. These restrictions describe this optional adapter, not all arrays or references; library references use self-describing names, and a general sequence gains no domain meaning or lookup behavior from the adapter (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:composition:name-only-reference]`), (`[DESIGN-rule:compatibility:mechanisms-without-host-policy]`).

**Argument (Sequence work and retained capacity)** · `arg:xchg:sequence-work` For n elements of width N, adjacent order validation admits max(n minus one, zero) times (N plus one) work before comparisons, in addition to n cell visits. Strict order implies distinctness, so no uniqueness index or sorted scratch collection is required. A borrowed reader saves the previous payload; a producer saves the previous owned word and current cell. Borrowed traversal also prepays each scanned encoded extent; later materialization prepays its scan, cell visits and copied bytes. Every arithmetic operation and conversion is checked before use. Resident retention counts the generated all-build layout, shared ownership and actual vector capacity times element size. A reader reserves only after exact patch selection, checks actual capacity, and fills without growth. A flat array contributes its preferred count head and one preferred byte-string head plus payload per element, with no row wrapper. The provider occurrence and width agree with the descriptor and canonical profile under (`inv:xchg:declaration-correspondence`); descriptor element kind agrees with its typed wire adapter, and placement and instance-rule metadata agree. A byte-string schema alone proves no reference role. Order meaning is established by review and positive and negative controls, not equal metadata. Resident accounting is built; producer accounting remains designed, and inability establishes no verdict about an unvisited suffix.

**Open Question (Document implementation and admissions)** · `open:xchg:document-struct-admissions` Transport still owes admission of the general profile's chunked-string reading under (`sig:xchg:cbor-serde-api`) and broader declaration and provider/publication forms under (`rule:xchg:document-schema`). Multiple offered cases, including the same-minor stable pair, and case-presence selection and minor indexing remain designed under (`rule:xchg:envelope-schema-selection`) and the unbuilt mechanism of (`inv:xchg:minor-instance-presence`). The built one-case bindings, checked schema text pair, reservation and publication, metadata evidence and stamp-relation mechanism have bounded evidence under (`expl:xchg:document-schema-context-1`), (`inv:xchg:declaration-correspondence`) and (`rule:xchg:stamp-relation`); generic evaluation within the admitted fragment is placed under (`dec:xchg:crate-layout`), the canonical profile, bounded mapping and reference words are recorded by (`sig:xchg:cbor-serde-api`), and registry and operation selection are bounded by (`rule:xchg:exact-document-reading`). These do not supply the unbuilt extensions. The selected producer closure and its recorded execution evidence have homes under (`[RECORDS-fact:extraction:registry-admission]`), (`tab:xchg:entry-dependencies`) and (`[RECORDS-fact:extraction:producer-evidence]`). Each new document-struct family, selection or procedural form offered by the library needs its own implementation and admission evidence; existing one-case evidence admits no further form, and no sample, inferred draft or general-mode value is a family admission. Existing built readers retain their recorded contracts until the library's own design replaces their interfaces, subject to its own implementation and verification obligations. A consumer's family migration, schema values, naming recipes and application admission belong to that consumer's repository; the library neither performs nor assesses that work and does not wait for it. Before stable, every library-assigned edition and form version is zero and a consumer holds exactly its pinned revision, with no preservation promised across revisions (`[PRACTICE-rule:practice:pre-v1-compatibility]`); compatibility from stable follows (`[RECORDS-rule:practice:release-coordination]`), (`[CONCEPT-dec:transport:identifier-meaning]`).

## Dependencies · `sec:xchg:dependencies`

**Explanation (Refused Dependencies, Context 3)** · `expl:xchg:refused-dependencies-context-3` The existing sorted map representation can use a vector or BTreeMap within its canonical subset. Faithful dynamic maps require preserved producer order; the old absence of a need for ordered storage does not constrain the target value model. Any dependency choice still requires its own admission (`[DESIGN-rule:cbor:faithful-default]`).

## Test plan · `sec:xchg:tests`

**Table (Metatheorem obligations)** · `tab:xchg:metatheorem-tests` The first six rows are the conventions' metatheory made executable, one property per metatheorem, named after it. The last four are properties of this design rather than of the conventions, and are here because each one is a claim this document makes that would otherwise go unchecked.

|Obligation|Property|
|----------|--------|
|(`[RECORDS-metathm:interchange:unique-names]`)|over generated values: `decode(encode(v)) == v`; `encode(decode(encode(v))) == encode(v)`; and `v1 == v2` exactly when `encode(v1) == encode(v2)`|
|(`[RECORDS-metathm:interchange:one-spelling]`)|over generated labels: parse, encode, and byte equality coincide; every label's bytes are ASCII, hence fixed points of NFC and NFD, checked without a normalization dependency|
|(`[RECORDS-metathm:interchange:bounded-determination]`)|over generated documents and states: `dispatch_prefix(reg, &bytes[..min(296, n)])` equals `dispatch(reg, env)`, and `Envelope::peek` reports at most `MAX_ENVELOPE_PREFIX` bytes consumed|
|(`[RECORDS-metathm:interchange:conservativity]`)|over generated minor chains: a content key absent from some earlier assigned minor is optional in every later minor's theory|
|(`[RECORDS-metathm:interchange:forward-compatibility]`)|over generated minor chains and conforming documents: `d ⊨ R(ℓ, M, m)` implies `d ⊨ Open(R(ℓ, M, m₀))` for every assigned `m₀ ≤ m`|
|(`[RECORDS-metathm:interchange:acceptance-monotonicity]`)|over growing states: a strict acceptance never changes; a tolerant acceptance converges to strict, to rejection, or stays tolerant; an unheld-major rejection turns only toward acceptance|
|(`prop:xchg:canonical-order`)|`a.cmp(b)` agrees with the bytewise comparison of the two canonical names|
|(`alg:xchg:inclusion-check`)|consecutive-pair inclusion over a chain implies all-pairs inclusion|
|(`alg:xchg:stamping`)|the binary search agrees with a linear scan over every generated state|
|(`impl:xchg:iterative-teardown`)|a value nested one million deep decodes, encodes, and drops without overflowing the stack|

## Rejected Ansätze · `sec:xchg:rejected`

**Ansatz (A serde-backed value model)** · `ansatz:xchg:serde-model` Replacing the complete Value language with serde's data model remains rejected: tags, the separate negative argument and canonical form are not supplied by serde. The derived-shape profile of (`sig:xchg:cbor-serde-api`) instead gives a closed mapping over the one shared byte machinery with explicit mode selection; its source derives describe traversal, not another byte encoder. Unsupported primitive events and attributes refuse. The private derived wire form of (`rule:xchg:document-schema`) and a general fallible serde caller are distinct from the sealed domain instance.

**Ansatz (A canonicalizing decoder)** · `ansatz:xchg:canonicalizing-decoder` Accept non-canonical bytes and re-encode them canonically, on the ground that the result is a perfectly good document. Then the crate's own API contradicts the conventions, which say in as many words that such bytes are "no document at all, at any ceiling" (`[RECORDS-def:interchange:acceptance]`), and everything built on byte equality — content addressing, signatures, deduplication — acquires a second, silent notion of what a document is. Rejected.

**Ansatz (A CDDL subset parser)** · `ansatz:xchg:cddl-subset-parser` Parse only the constructs the evaluator handles, treating the rest as opaque text. Then fragment membership cannot be decided over a theory containing an unparsed region, and the identity-of-type comparison of (`alg:xchg:inclusion-check`) can return "identical" for two opaque regions that differ — a false negative on a major boundary, which is the worst error the crate could make. Rejected in favor of (`dec:xchg:cddl-coverage`).

**Ansatz (Span-checked regular expression matching)** · `ansatz:xchg:span-checked-regex` Run an engine unanchored and accept when the match spans the whole subject. Then leftmost-first alternation rejects subjects XSD accepts, as `a|ab` against `ab` shows. Rejected in favor of an engine whose whole-string semantics are its own (`conv:xchg:regexp-anchoring`).

**Ansatz (One error enum, verdicts included)** · `ansatz:xchg:errors-swallow-verdicts` Fold rejection into the error type so that `accept` returns `Result<(), Error>`. Then the `?` operator erases the difference between a document this reader cannot yet judge and bytes that are not a document, and (`[RECORDS-metathm:interchange:acceptance-monotonicity]`) — whose whole content is that some negative answers turn positive as a state grows — has no type to be true of. Rejected; see (`conv:xchg:rejection-is-a-verdict`).

## Implementation gate · `sec:xchg:implementation-gate`

**Table (Adopted artifact evidence submission)** · `tab:xchg:adopted-artifact-evidence` Reviewed and admitted under (`[RECORDS-amend:xchg:implementation-entry-admission]`). Source statements below are what the committed files attest; they do not establish a transcription date or a pre-implementation sequence independently.

|Item|Present evidence|Limit|
|----|----------------|-----|
|RFC 8949 corpus|At pn-transport revision `5a063b7c1c248af6df0b4e36de07034f5cc05dec`, packages/interchange/tests/corpus/rfc8949-vectors.json identifies all 81 Appendix A rows, 30 derived section 4.2.1 rows and eight Appendix F rows; tests/vectors.rs checks the 119-row roster, exact canonical re-encoding and refusal predicates through pn-testkit.|The 81 Appendix A rows comprise 64 canonical cases and 17 refusals; (`amend:xchg:appendix-a-coverage`) accounts for every source example. Derived rows are repository-authored cases, not verbatim RFC vectors; source labels do not prove when transcription occurred.|
|RFC 8610 grammar|At pn-transport revision `5a063b7c1c248af6df0b4e36de07034f5cc05dec`, packages/cddl-serde/tests/corpus/rfc8610-abnf.txt names Appendix B Figure 13 and the RFC Editor text; its header states retrieval on 2026-08-21 and removal of page furniture.|A retained grammar reference, not an executable vector corpus or independently reconstructed authoring history.|
|RFC 8610 examples|The Appendix D prelude and compact and verbose Appendix H reputon files name their respective RFC sections and RFC Editor source in their headers; current CDDL corpus tests parse and check the retained examples.|Header provenance is available; no independent historical transcription log is available.|
|Dependencies|(`tab:xchg:entry-dependencies`) records the locked manifests and resolved features; (`tab:xchg:dependencies`) gives original rationale, (`[PEERNETWORK-amend:harness:dependency-review]`) records development tools, and (`[PEERNETWORK-amend:observe:core-dependencies]`) records tracing. regexml's reviewed fork provenance is retained by (`[RECORDS-rep:vendor:regexml-admission]`).|Current review does not establish dependency verification at implementation start; the original version table is historical, not the current lock.|
|Adoption decisions|(`[RECORDS-rep:xchg:audit]`) records specification, hostile-input and fidelity reviews; (`[RECORDS-rec:xchg:commissioning]`) records the accepted implementation and residual limits. Independent reviews examined acceptance/adoption disclosures, preservation of all 93 vector predicates and all 23 property generators and their strength, and accepted the foundation evidence.|These review scopes do not reconstruct the original author's history. Historical audit and fuzz campaigns are reported evidence, not rerun or relabelled as current executions.|
|Present witnesses|The pn-transport entry at revision `9a38f4143c5d9624a0a874ab1ebe54e224c15ed2` executes canonical and refusal vectors, the departed property sites with recorded seeds, CDDL corpus cases, public and integration cases, doctests and deterministic regexp/oracle guards, joined to that source. (`[RECORDS-conv:xchg:metatheorems-as-tests]`), (`strat:xchg:test-strategy`) and (`[DESIGN-rule:execution:counted-library-work]`), (`[CONCEPT-inv:execution:exhaustion-cannot-masquerade-as-completion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`) fix their purposes.|Passing finite witnesses is not a proof of every input or a substitute for independent admission. The fixed seam budget and its measured corpus are restricted implementation evidence recorded at commit `ba5285db4139e5533d0f54c55b4cbb8ccbe87d27`, not whole-library account conformance or a runtime measurement promoted to a contract bound.|

**Amendment (Itemized concept review)** · `amend:xchg:concept-review-submission` Records the independent interchange contract review admitted against (`[RECORDS-gate:xchg:concept-review]`), (`[RECORDS-spec:xchg:concept]`) and the statements that (`fact:practice:interchange-implementation-contract-basis`) identifies. The retained label names the former submission; the following judgments now record the review, including its consumer and trace corrections. (`[RECORDS-amend:xchg:concept-entry-admission]`) records its review-basis admission.

**Table (Concept Review Submission Display 1)** · `tab:xchg:concept-review-submission-display-1` The table records each concept review judgment and its premise under (`amend:xchg:concept-review-submission`).

|Review item|Convention and present evidence|Reviewed judgment and premise|
|-----------|-------------------------------|-----------------------------|
|Purpose|(`[RECORDS-formul:xchg:purpose]`), (`[PEERNETWORK-req:interchange:fixed-once]`), (`[RECORDS-lang:interchange:data-language]`); one Value model, canonical encoder, refusing decoder and structural registry.|Confirmed: one first-party Value model, canonical encoder, refusing decoder, envelope, label, version, registry, acceptance, CDDL and regexp seam implement the contract. No second production codec exists; ciborium reaches the lock only through the development dependency criterion.|
|Consumers|(`[RECORDS-sig:xchg:consumers]`), (`[PEERNETWORK-sig:design:records]`), (`[PEERNETWORK-amend:interchange:bite-one-contract-map]`).|Confirmed with correction: no production consumer exists and publish remains false. Consumers are the crate's tests, benches and fuzz targets and execwrap's observation comparison example through its pn-interchange development dependency. Bite 1 is proposed and unimplemented; external publication still needs namespace and registry allocation.|
|Completeness|R1–R12 in (`[RECORDS-spec:xchg:concept]`), APIs in the statements that (`fact:practice:interchange-implementation-contract-basis`) identifies, current harness roster and (`tab:xchg:adopted-artifact-evidence`).|Confirmed complete: R1–R12 trace to record 008's language, grammar, version, satisfaction, fragment, inclusion, companion, assignment, permanence, acceptance and restraint statements; R11 traces to RFC 8610. Correcting the R9 and R10 trace, (`[RECORDS-inv:interchange:patch-identity]`) is structural: Coordinate has no patch and acceptance never reads it. (`[RECORDS-law:interchange:major-boundary]`) is governance, machine-checkable only through R7; (`[PEERNETWORK-amend:interchange:api-messages]`) belongs to the API work, and (`[PEERNETWORK-req:interchange:fixed-once]`) has its own entry admission.|
|Discipline|(`[RECORDS-req:xchg:workspace-discipline]`), (`[RECORDS-req:xchg:std-only]`), (`[RECORDS-req:xchg:determinism]`), (`[DESIGN-rule:cbor:writer-and-reader-duties]`).|Confirmed: thiserror supplies the error surface, no graph dependency exists, regexp is confined to its seam, the root has no no_std attribute, and canonical constructors and refusal without repair make non-determinism unrepresentable.|
|Scope|(`[RECORDS-conv:xchg:out-of-scope]`), (`[PEERNETWORK-cav:interchange:governance-obligations]`), (`[PEERNETWORK-rec:identity:decision]`).|Confirmed: no transport, storage, signing, key handling, schema authoring or governance belongs to this crate. It has no digest; sha2 belongs to cli-common's observation store. Canonical naming is not content-derived application identity.|
|Verification frame|(`[RECORDS-conv:xchg:metatheorems-as-tests]`), (`strat:xchg:test-strategy`), (`[RECORDS-rep:xchg:audit]`), (`[RECORDS-rec:xchg:commissioning]`).|Confirmed as the frame: the RFC 8949 corpus, now 119 rows (86 canonical, 33 refusals) under (`amend:xchg:appendix-a-coverage`), RFC 8610 grammar and examples, 23 seeded properties, CDDL corpus, doctests and regexp/oracle guards. Historical audit and fuzz campaigns remain historical; finite cases claim no universal completeness.|

**Table (Entry dependency evidence)** · `tab:xchg:entry-dependencies` The existing rows retain the recorded locked metadata's versions, licences and workspace-resolved features. These rows are evidence of the built placements. The serde_core row states the direct bridge request separately from feature unification; the producer entry lints the interchange library alone, where serde_core resolves with no features. The evaluator, its prepared controls, pattern execution and reservation boundary are extracted into pn-document. Assigned theories, registry, acceptance, namespace/version, open-companion conventions and the bounded staged reader are extracted into pn-envelope; pn-interchange re-exports their public types as the same-type facade. The public profiles have isolated serde-only, serde/alloc and serde/derive lint selections and profile tests in serde-only and serde/alloc/value/derive selections. The checked notation construction/text service retains its existing syntax/error selection. Registry packages retain their fetched manifests as the source of record; regexml is the exact Git fork of (`[RECORDS-rule:vendor:regexml]`) and pn-testkit is pinned first-party development support. The departed library checks belong to this producer entry at exact revision `9a38f4143c5d9624a0a874ab1ebe54e224c15ed2`; the source retains its consumer and publication admission (`[PEERNETWORK-tab:decomposition:transport-consumer-entry]`). Present artifact evidence does not establish the unavailable authoring-start check. Hash, the notation leaves, the evaluator and the envelope extraction are built, together with public CBOR profiles, omission, references and allocation drivers. The codec attribute and the one-case map document attribute are built; the one-case envelope attribute is built; broader cases remain designed. The unused private bridge, writer and reader, is retired; declared publication uses the shared public profile bridge with admitted reservations, and declared reading owns its validated-view traversal. Checked Rust schema values and the comment-preserving text pair are built. The built structural and one-case envelope declaration subsets are owned by (`rule:xchg:document-schema`).

|Package|Version|Licence|Resolved features|Role|
|-------|-------|-------|-----------------|----|
|thiserror|2.0.21|MIT OR Apache-2.0|default, std|Typed public error derivation; accepted under MIT.|
|regexml|0.2.2|Apache-2.0 OR MPL-2.0|None|Exact Git XSD matcher fork, with MPL-2.0 notices at its root and reviewed provenance (`[RECORDS-rule:vendor:regexml]`), (`[RECORDS-rep:vendor:regexml-admission]`); one regexp seam.|
|tracing|0.1.44|MIT|attributes, default, std, tracing-attributes|Labelled nonbinding observation; no global subscriber installed by the library.|
|proptest|1.12.0|MIT OR Apache-2.0|bit-set, default, fork, regex-syntax, rusty-fork, std, tempfile, timeout|Development-only property generation and replay; fork and timeout execution disabled by the harness; accepted under MIT.|
|criterion|0.8.2|Apache-2.0 OR MIT|None|Development-only measurement through the owned runner; accepted under MIT, with the dated source and feature review of (`[PEERNETWORK-amend:harness:dependency-review]`).|
|serde_json|1.0.154|MIT OR Apache-2.0|default, raw_value, std|Development vector input and reporting; not an alternative interchange codec; accepted under MIT.|
|serde_core|1.0.229|MIT OR Apache-2.0|None for the isolated pn-cbor-serde/serde selection; alloc, result, std where unified|Raw slice bridge runtime evidence, accepted under MIT; the unused private bridge is retired. Codec and one-case map document private-wire consumers have the build-host admission below; one-case envelope private-wire execution is admitted by the build-host review below.|
|blake3|1.8.8|CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception|Requested std only, no defaults; selected by consumer recipes|Existing optional-edge evidence under (`[PEERNETWORK-open:crypto:platform-hash-review]`); pn-hash/blake3 has isolated evidence, pn-domain-types selects it as a normal edge, and other consumers retain their own edges and evidence, without changing private-mode holds.|
|pn-testkit|0.1.0|AGPL-3.0-only|None|Pinned pn-common development contract runner at `887b5d9d01ed853dc193c90a5214309453603b68`, excluded from every production graph.|

**Explanation (Entry Dependencies, Context 1)** · `expl:xchg:entry-dependencies-context-1` The serde_core 1.0.229 fetched archive matches the committed registry checksum and its 27 extracted files. Its two unsafe expressions convert initialized UTF-8 or ASCII prefixes to strings: the bounded formatting buffer preserves whole UTF-8 writes, and the IPv4 formatter emits only decimal digits and dots within its fixed buffer. Its build script generates a private export file in OUT_DIR and selects compiler and target cfgs; it has no build dependency, native compiler or network operation. The raw pn-cbor-serde/serde selection compiles the trait, serializer, deserializer, formatting and private support modules without serde_core's default std, result or alloc features, and selects neither the owned Value nor its tracing and error-derive edges; the build script still runs with OUT_DIR, CARGO_PKG_VERSION_PATCH, TARGET and RUSTC as inputs. The upstream source retains both licence files. The bridge supplies its own bounded operations and refuses the formatting fallback even when another consumer enables std or alloc (`tab:xchg:entry-dependencies`).

**Explanation (Entry Dependencies, Context 2)** · `expl:xchg:entry-dependencies-context-2` The document attribute consumes Rust item and attribute tokens, parses them with the locked syn 3.0.10, and emits Rust tokens and compile diagnostics through quote 1.0.47 and proc-macro2 1.0.107; it reads no schema file, environment, database or network and writes no file. The emitted provider path is executed only by debug evidence or an explicit publication tool, never by macro expansion. No first-party build script is introduced (`[PEERNETWORK-amend:decomposition:transport-consumer-dependency-evidence]`). The attribute adds no host execution beyond token expansion and the dependency scripts reviewed by the consumer (`[PEERNETWORK-amend:decomposition:transport-consumer-dependency-evidence]`), (`tab:xchg:entry-dependencies`).

**Explanation (Entry Dependencies, Context 3)** · `expl:xchg:entry-dependencies-context-3` The envelope attribute reads only Rust item and attribute tokens, parses them with the already admitted syn 3.0.10 and emits Rust tokens and diagnostics with quote 1.0.47 and proc-macro2 1.0.107. It reads no schema file, host configuration, network or registry at expansion, writes no file and adds no first-party build script. Its generated schema and held-assignment paths are debug-only operands; the release fixture compiles without their definitions. The generated private wire's runtime codec is the existing pn-cbor-serde profile bridge. The retained consumer review (`[PEERNETWORK-amend:decomposition:transport-consumer-dependency-evidence]`) grants no producer admission (`tab:xchg:entry-dependencies`).

**Explanation (Entry Dependencies, Context 4)** · `expl:xchg:entry-dependencies-context-4` The blake3 1.8.8 archive declares edition 2024 and no minimum Rust version. Relative to 1.8.7 it aligns internal block buffers, changes hexadecimal conversion and its invalid-character diagnostic, fixes the zero-block branch of the Unix AVX-512 extended-output routine, and changes constant_time_eq from the 0.4 line to 0.6.2. In the selected closure, arrayvec's inline bounded buffer uses raw writes behind its capacity checks; cpufeatures issues CPUID and XGETBV under architecture and register checks; constant_time_eq carries inline assembly; shlex converts unchecked UTF-8 only after its UTF-8-preserving parser; find-msvc-tools' Windows interfaces are compiled out on this target; and cc and rustversion run on the build host only. The retained consumer advisory search is not independent cryptanalytic review (`[PEERNETWORK-amend:decomposition:transport-consumer-dependency-evidence]`). The BLAKE3 build script probes the native compiler and, on x86_64 Linux with the expected compiler support, assembles SSE2, SSE4.1, AVX2 and AVX-512 implementations; CPU detection chooses an available implementation at run time. pure is a testing switch that retains Rust intrinsics and transitive unsafe code. Cargo.lock owns registry archive checksums (`[PEERNETWORK-amend:decomposition:transport-consumer-dependency-evidence]`). The source inventory and producer execution establish neither confirmation against the specification nor independent cryptographic assurance (`[PEERNETWORK-amend:decomposition:transport-consumer-dependency-evidence]`); those remain held under (`[PEERNETWORK-open:crypto:platform-hash-review]`), (`tab:xchg:entry-dependencies`).

**Amendment (Appendix A coverage)** · `amend:xchg:appendix-a-coverage` Explains (`tab:xchg:test-sizing`) for (`tab:xchg:adopted-artifact-evidence`): RFC 8949 Appendix A contains 81 examples, counted from its source text with wrapped table cells joined into one example. Every example is retained once in the corpus, with its exact encoded bytes: 64 canonical rows and 17 refusals under (`[RECORDS-lang:interchange:data-language]`) and (`[DESIGN-rule:cbor:writer-and-reader-duties]`). This source count replaces the approximate totals and the unsettled indefinite-length count; no Appendix A row remains owed. The corpus has 119 rows in total, 86 canonical and 33 refusals, including the unchanged 30 derived rows and eight Appendix F rows. Each transcribed row cites RFC 8949 Appendix A; the RFC itself is not reproduced. No errata text is part of this evidence. Byte-level admission of tags is distinct from explicit theory provision under (`[RECORDS-inv:interchange:restraint]`). The roster witness checks counts and uniqueness, and the row witnesses require exact canonical re-encoding or refusal, without repair.

**Table (Appendix A Coverage Display 1)** · `tab:xchg:appendix-a-coverage-display-1` The table counts RFC 8949 Appendix A examples by class and disposition under (`amend:xchg:appendix-a-coverage`).

|Appendix A class|Source rows|Canonical|Refusals|Source-backed additions|
|----------------|----------:|--------:|-------:|-----------------------|
|Integers|16|16|0|10: 1, 10, 25, 100, 1000, 1000000, 1000000000000, −10, −100, −1000|
|Bignums, as tagged byte strings|2|2|0|Both examples; neither requires an out-of-range Value integer|
|Other tagged examples|6|6|0|All six, including their admitted content|
|Floating-point examples|22|16|6|None; six non-shortest infinity and NaN encodings refuse|
|Simple values|6|6|0|None|
|Definite byte strings|2|2|0|None|
|Definite text strings|7|7|0|None|
|Definite arrays|5|5|0|One: ["a", {"b": "c"}]|
|Definite maps|4|4|0|None|
|Indefinite-length forms, including nested forms|11|0|11|Seven added to the four retained refusals|
|Total|81|64|17|26 additions: 19 canonical and seven refusals|

**Amendment (Current artifact execution evidence)** · `amend:xchg:entry-executed-evidence` For (`[RECORDS-gate:xchg:implementation]`), the obligation register attaches the retained vector roster and canonical and refusal row claims under the present-artifact premises of (`[RECORDS-amend:xchg:adopted-artifact-entry]`) and coverage limits of (`amend:xchg:appendix-a-coverage`). Their checked evidence paragraph is the Current artifact execution evidence entry in packages/execwrap/README.md, the foundation evidence register for this entry, since execwrap has declared INTERCHANGE reach while PEERNETWORK prose cannot import package claims; interchange's own scoped admissions are in pn-transport's packages/interchange/README.md at revision `9a38f4143c5d9624a0a874ab1ebe54e224c15ed2`. No package source, test or corpus changes for this hosting. The current-source join proves the 119-row roster and its predicates, not unavailable authoring history; dependency and adoption evidence remain (`tab:xchg:adopted-artifact-evidence`) and (`tab:xchg:entry-dependencies`).

## Specification (Bounded GraphQL over CBOR) · `spec:graphql:bounded-parser-design`

**Specification (First-cut parser design)** · `spec:graphql:bounded-parser-scope` This document describes the existing bounded parser and upstream re-export integration. It is not the completed design for the library-owned CBOR-native value, rules, execution or checking boundary; target obligations are in the transport basis and layer requirements, and the executable rules boundary is specified by (`[DESIGN-spec:graphql:executable-rules-design]`).

### Stage and limits API · `sec:graphql:bounds-api`

**Signature (Bounded parser stages)** · `sig:graphql:bounds-api` The existing parser stages and eight finite limits are a local bounded API, not the complete execution/check allowance. Honor an explicitly supplied allowance, including exhaustion; fallback defaults apply only when none is supplied. The target interface uses library-owned types and outcomes; how local counters participate remains accounting design work (`[DESIGN-rule:execution:caller-allowance-and-fallback]`), (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`).

**Algorithm (Lexical source walk)** · `alg:graphql:lexical-walk` Check the whole source-byte ceiling before lexical work, including unselected definitions, then scan the whole source before parsing. Ignore a BOM and line comments ending at CRLF, lone CR or LF, and recognize escaped triple quotes in block strings. Refuse the first reached lexical fault, unmatched or mismatched closer, token excess or nesting excess in source order; at one position test lexical fault and closer before token and nesting excess. Check before each push or charge, refuse an incomplete token or unclosed delimiter at end as a lexical syntax refusal, and use the same `Limits` carried by all later stages. The grammar parse that follows admits the same BOM, line-comment and block-string forms, so the walk and the parse agree on them; the grammar and its depth guard remain separate from these supplied ceilings, and a grammar syntax refusal precedes the depth guard, which applies while the executable tree is built (`sig:graphql:bounds-api`).

**Algorithm (Reachable fragment graph)** · `alg:graphql:fragment-graph` Select the operation first. Walk only its syntactically reachable fragment spreads, ignoring directives and including spreads reached through other fragments, with active-cycle detection, completed-fragment memoization, a token-bounded stack and fallible reservations. A missing definition or active cycle refuses before recursive expansion; an unreachable definition is left for the default-document restriction rather than independently validated (`alg:graphql:document-bound`).

**Algorithm (Unpruned expansion)** · `alg:graphql:expansion` Count every reached occurrence of a field, alias, root and repeated spread before merging fields or applying directive pruning. Roots have depth one and inline fragments add none. Charge the limits before work, call the nonfallible inspection hook at the selected directive and field positions, which observes and removes no selection from the count, and do not perform schema or scalar validation inside the count (`alg:graphql:fragment-graph`), (`sig:graphql:bounds-api`).

**Algorithm (Default-document check)** · `alg:graphql:document-bound` After graph and expansion checks, compare the selected operation with the document's operation and fragment definitions: one operation and every fragment syntactically reachable are required. The consuming `check_default` produces the only `Admitted`; a caller cannot substitute another limit set or expose an uncounted document through the checked route. The one-operation restriction and syntactic reach under (`alg:graphql:fragment-graph`) bound what this checked route forwards; they establish neither bounded general GraphQL validation nor the complete rules admission contract, linear validation or interruptibility (`[DESIGN-dec:graphql:rules-entries]`).

### Refusals and evidence · `sec:graphql:refusals`

**Table (Typed parser refusals)** · `tab:graphql:refusals` The library reports these causes without consumer message classes or ceiling keys, preserving the refusal order of (`alg:graphql:lexical-walk`), (`alg:graphql:fragment-graph`), (`alg:graphql:expansion`) and (`alg:graphql:document-bound`).

|Library cause|
|-------------|
|LexicalSyntax, ParserSyntax|
|ParserDepth, DefaultDocument|
|Limit(SourceBytes, Tokens, SourceNesting, SelectionDepth, RootSelections, Fields, Aliases, FragmentWork)|
|OperationSelection, MissingFragment, FragmentCycle, GraphWalkLimit|
|Allocation|

**Verification (Focused parser controls)** · `verif:graphql:focused-controls` Parser conformance requires a neutral lexical agreement control for BOM, CR/LF comments and escaped block strings; cap/excess and an earlier malformed closer before later excess; typed parser-depth refusal and admitted neighbour; missing and cyclic fragments before expansion, a selected extra operation followed by default refusal and an admitted one-operation neighbour, and unreachable-definition refusal; repeated spreads, aliases and directive-pruning examples that count before pruning with hook order and exact/one-below limits. The consumer retains its byte messages, cancellation, cost, validation, directive flags and execution witnesses; these controls alone establish no engine execution (`alg:graphql:lexical-walk`), (`alg:graphql:fragment-graph`), (`alg:graphql:expansion`).

**Caveat (Resource evidence)** · `cav:graphql:resource-evidence` Existing reservation controls cover only the named parser stacks and vectors. Dependency parsing, inspection callbacks and other uncounted work prevent a whole-library allowance claim; library-owned work must receive accounting coverage. Any callback-interior exclusion beyond resolver internals requires an explicit boundary (`[DESIGN-rule:execution:counted-library-work]`).

**Verification (Closure admission evidence limit)** · `verif:graphql:closure-admission` Dependency admission evidence does not establish a CBOR-native value boundary, and an exposed normal serde_json representation edge is not justified by the absence of a JSON serializer. Check the parser selection for leakage of third-party types into the public surface (`[DESIGN-rule:graphql:pure-cbor-exchange]`), (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`).

### Parser syntax exposure · `sec:graphql:parser-exposure`

**Signature (Parser syntax exposure)** · `sig:graphql:parser-api` The parser re-export and Admitted accessors expose upstream syntax types. The target public interface exposes library-owned contracts, with one internal CBOR-native engine pin and replaceable execution. The public upstream syntax paths remain migration debt until the Rules source-parsing entry (`[DESIGN-dec:graphql:rules-entries]`), with its executable reader integration qualified under (`[DESIGN-rule:graphql:rules-syntax-binding]`), replaces them (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`), (`[DESIGN-cav:compatibility:public-excluded-exports]`).

**Verification (Independent parser consumer)** · `verif:graphql:reexport-consumer` The isolated consumer witnesses the upstream parser re-export and its parse result. Replacement-boundary evidence shows library-owned declarations without execution-internal types or conventions, with native value contracts and the response bound to the exact SDL of its admitted view. This parser witness does not prove the new boundary (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`).
