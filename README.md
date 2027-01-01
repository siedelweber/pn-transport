# Peer Network Transport · `guide:practice:overview`

**Goal (A shared document transport)** · `goal:practice:shared-transport` pn-transport is a CBOR-native GraphQL library. Its separately useful CBOR/CDDL, document, composition and hashing facilities support library-owned GraphQL rules and execution while consumers retain domain meaning and deployment (`[CONCEPT-sec:transport:transport-vision-1-the-vision]`), (`[CONCEPT-prin:architecture:replaceable-parts-serve-one-centre]`).

**Fact (Present state)** · `fact:practice:present-state` This repository holds the twelve crates in (`tab:practice:transport-crates`), their available implementations, direct documents and isolated gate. The original seven have import provenance in peer-network-rs at the commit in (`[RECORDS-fact:extraction:source-tree]`); the library records and adopted invariants are indexed in (`[RECORDS-guide:extraction:library-records]`), while consumer records remain source-owned. The eighth, pn-graphql-cbor, builds a bounded parser with upstream syntax types; its execution adapter remains unbuilt. The consumer node still owns GraphQL execution and its control carriers, while generic CBOR message entries remain in pn-interchange. A consumer's published pin invokes (`[PRACTICE-rule:practice:consumer-notice]`). The [project plan](docs/plan/README.md) records project state, existing building blocks and outstanding work, each against the commit it reads.

## The boundary · `sec:practice:boundary`

**Explanation (What travels)** · `expl:practice:transport-scope` CBOR values/codecs and CDDL descriptions form the foundation; declaration-bearing documents and composition use independent hashing; GraphQL rules sit below execution. These facilities are separately importable within the GraphQL-led scope. Existing canonical Value, assigned-envelope and parser APIs are implementation subsets, not the complete library contract (`[DESIGN-rule:cbor:faithful-default]`), (`[DESIGN-rule:composition:minimal-hashing-contract]`), (`[DESIGN-rule:compatibility:directional-separately-useful-facilities]`).

**Principle (Domain facts stay with consumers)** · `prin:practice:domain-boundary` Transport decides from syntax, bytes, declared schemas and resource allowances. A decision needing a consumer's token, account, chain or other domain fact belongs with that consumer. This makes encoding and refusals reviewable at their boundary (`[PRACTICE-rule:practice:transport-decisions]`).

**Caveat (What this repository does not supply)** · `cav:practice:no-domain` The library supplies no application domain truth, authentication policy, storage service or network lifecycle. Consumers retain their schemas, meaning contracts, resolver semantics and domain naming recipes. A carried child keeps its own declared form and exact named bytes; carriage imposes neither a universal canonical form nor the assigned-registry compatibility laws (`[CONCEPT-prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere]`), (`[DESIGN-rule:composition:independent-child-forms]`), (`[DESIGN-rule:compatibility:mechanisms-without-host-policy]`).

## Transport crates · `sec:practice:crates`

**Decision (The crate split)** · `dec:practice:crate-plan` The package split is an implementation arrangement beneath the ownership order from CBOR/CDDL through documents and composition to GraphQL rules and execution, with hashing independent. Package count does not define the architecture (`[DESIGN-rule:compatibility:directional-separately-useful-facilities]`).

**Table (Transport crates and adjacent work)** · `tab:practice:transport-crates`

|Crate or adjacent work|Responsibility|
|----------------------|--------------|
|pn-cbor-serde|Canonical and general CBOR values, validation, profiles and encoding|
|pn-cddl-serde|CDDL syntax, parsing, printing and name resolution|
|pn-document|Bounded CDDL evaluation over canonical CBOR, document declarations and publication|
|pn-document-derive|Build-host attributes for CBOR profiles and document declarations|
|pn-envelope|Assigned theories, envelopes and registry acceptance|
|pn-interchange|Interchange facade, tested schema and registry claims, and canonical encoding route|
|pn-hash|32-byte hash protocol and optional hashers|
|pn-graphql-cbor|Bounded GraphQL parsing and upstream parser types|
|pn-transport-test-data|Shared transport test data so facilities can exchange carriers without importing one another|
|pn-operation-account|Shared operation vocabulary and the single production accounting implementation so facilities use the same types and meter|
|pn-sdl-serde|Schema definition language syntax and models, reading and printing|
|pn-adapters|Shared source, sink and wire interfaces, byte delivery and supplied-hash binding|

**Fact (Hasher selection)** · `fact:practice:hash-selection` The current Hash and Hasher interface returns 32 bytes and has an optional BLAKE3 backend. This is the present implementation, not conformance to the algorithm-identified, per-algorithm-length contract; consumer recipe selection remains distinct from the library's initially supplied BLAKE3 algorithm (`[DESIGN-rule:composition:minimal-hashing-contract]`), (`[DESIGN-rule:composition:hash-test-vectors]`).

**Decision (Document-name selection point)** · `dec:practice:hash-selection-point` Consumers retain their domain preimage and recipe choices. The library supplies BLAKE3-32 initially and accepts consumer algorithms under their own namespaces through its independent hashing contract. A name type declares its document reading, byte hashing and uniqueness claim; a name check establishes only that declared reading. Standalone names carry their procedure identifier, kind and digest, while a typed reference position carries its digest under the type fixed by its contract. Identity-bearing positions in library-owned forms use the BLAKE3-32 type and claim uniqueness; consumer-owned contracts retain their choice (`[DESIGN-rule:documents:self-describing-cbor-names]`), (`[DESIGN-rule:composition:minimal-hashing-contract]`), (`[CONCEPT-dec:documents:library-form-reference-algorithm]`).

**Decision (API control carrier placement)** · `dec:practice:api-carriers` The Peer Network's closed control schema, register and publishers live in its node package; pn-interchange carries only generic transport entries (`prin:practice:domain-boundary`), (`[PLAN-dec:xchg:crate-layout]`).

**Decision (GraphQL crate name)** · `dec:practice:graphql-name` Name the domain-neutral GraphQL-over-CBOR library pn-graphql-cbor. The name describes query forms over CBOR without assigning consumer views or HTTP service to transport (`[RECORDS-dec:graphql:library-direction]`), (`expl:practice:transport-scope`).

## Consumers and changes · `sec:practice:consumers`

**Outlook (Pinned public commits)** · `outlook:practice:consumer-pins` Peer-network-rs is the first planned consumer. Consumers will pin a published commit of this repository; moving that pin is each consumer's own reviewed change. From the stable release, changed bytes, names, refusals, bounds or charges need notice before landing (`[PRACTICE-rule:practice:consumer-notice]`).

**Note (Working rules)** · `rem:practice:contributing-route` [CONTRIBUTING.md](CONTRIBUTING.md) answers a visitor's first questions and gives the working rules, label forms and current check (`[PRACTICE-guide:practice:contributing]`). [AGENTS.md](AGENTS.md) explains why a statement's kind matters (`intuit:foundation:kind-is-the-thinking`). [Extraction records](adr/README.md) identify provenance and admissions; further documents live in docs/ under the declared owners (`[PRACTICE-fact:practice:document-homes]`).

**Fact (Licences)** · `fact:practice:licences` First-party code is licensed AGPL-3.0-only; [LICENSE-CODE](LICENSE-CODE) carries its notice and the address of the terms (`[RECORDS-dec:practice:licence-text]`). First-party documentation is dedicated under CC0-1.0 in [LICENSE-DOCS](LICENSE-DOCS).

**Credit (Imported documentation)** · `credit:practice:import-origin` The [peer-network-rs label registry](.linter/imports/peer-network.toml) and the [CLICOMMON](.linter/imports/pn-common-clicommon.toml) and [TESTKIT](.linter/imports/pn-common-testkit.toml) support imports from pn-common export their respective source documentation at their recorded commits (`[PRACTICE-fact:practice:imported-registry]`). The import identifies statements without making their text first-party authorship here.
