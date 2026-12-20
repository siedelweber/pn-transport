# Existing implementation · `guide:practice:existing-implementation-inventory`

**Fact (Implementation evidence basis)** · `fact:practice:implementation-evidence-basis` This inventory reads commit `6f0ec70c8337f23ccbbc23ad97266a1b16a8b6bb`. Paths establish declarations or retained source, not a passing build or conformance. Existing implementation evidence remains limited to the predicates it actually checks; retained extraction, canonical-envelope and parser accounts apply only within their stated scopes, and contrary implementation behavior is a gap against the target contract (`dec:transport:basis-precedence`), (`dec:practice:moved-crates`).

**Fact (Retained testing material)** · `fact:practice:retained-testing-material` testing/fixtures/src/lib.rs defines the primitive Vector carrier, with case material in testing/fixtures/src/cbor.rs and names.rs. These are existing reuse candidates under (`dec:testing:literal-fixtures`), not proof of qualified facility fixtures. An existing account recorder exposing events does not establish compatibility with the question protocol; no recorder is qualified by this inventory, and the required observation boundary remains (`def:testing:control-observation`), (`open:testing:facility-support-bindings`).

**Fact (Existing parser helper)** · `fact:practice:existing-parser-helper` packages/graphql-cbor/src/lib.rs contains the bounded helper and re-exports async_graphql_parser, packages/graphql-cbor/Cargo.toml declares that dependency, and packages/graphql-cbor/tests/reexport-consumer holds the re-export consumer. This establishes existing parser material, not the designed Rules or accounting interface; the public-surface qualification gap remains (`fact:transport:design-status-public-testing`).

**Table (Declared workspace packages)** · `tab:practice:declared-workspace-packages` Cargo.toml declares the following nine workspace members. Each row's manifest supplies its package name; optional dependencies and feature selections do not by themselves establish an available or tested interface.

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

**Fact (Declared dependency sources)** · `fact:practice:declared-dependency-sources` Cargo.toml declares registry dependencies including async-graphql-parser =7.2.1, blake3 1.8.8 and serde_core 1.0.229, with their feature requests; regexml is pinned to Git revision 3f9fe69c2d6364087409caac7aacee6d56b17f92 and pn-common support to 887b5d9d01ed853dc193c90a5214309453603b68. These are manifest requirements, not a report of all resolved versions or fresh dependency admission; Cargo.lock and the retained admission records have their separate evidence scopes (`tab:extraction:direct-registry`), (`fact:extraction:registry-admission`).

**Fact (Declared verification arrangements)** · `fact:practice:declared-verification-arrangements` Cargo.toml excludes packages/interchange/fuzz from the workspace, declares shared Rust and Clippy lint settings, and defines release-debug and gate profiles; the gate profile enables debug assertions and overflow checks. These are configuration facts, not evidence that any profile ran. ci/check.sh is the repository check script; its invocation and operative standing remain with CONTRIBUTING.md and (`cav:testing:adoption-scope`). No test result or package conformance is claimed here.
