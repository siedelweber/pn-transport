# Peer Network Transport · `guide:practice:overview`

**Goal (A shared document transport)** · `goal:practice:shared-transport` Peer Network Transport (pn-transport) provides libraries for writing, reading and carrying documents without deciding what they mean to an application. It gives programs a shared account of bytes, schemas, envelopes and bounded work while consumer domain rules stay with their owners (`prin:practice:domain-boundary`), (`dec:extraction:package-ownership`).

**Fact (Present state)** · `fact:practice:present-state` This repository holds the seven built crates in (`tab:practice:transport-crates`), their selected implementation, direct documents and isolated gate. Their import provenance is peer-network-rs at the commit in (`fact:extraction:source-tree`); the library records and adopted invariants are indexed in (`guide:extraction:library-records`), while consumer records remain source-owned. An eighth crate, pn-graphql-cbor, is specified but has no implementation or Cargo member yet. Its bounded parser, optional engine re-export and later adapters remain unbuilt; the consumer node still owns GraphQL execution and its control carriers, while generic CBOR message entries remain in pn-interchange. A consumer's published pin invokes (`rule:practice:consumer-notice`).

## The boundary · `sec:practice:boundary`

**Explanation (What travels)** · `expl:practice:transport-scope` The seven crates cover CBOR, a compact binary format for values, with one canonical document spelling; CDDL, a language describing CBOR values, with parsing, printing and name resolution; bounded CDDL checks; and build-host attributes prepared during compilation. Envelopes identify assigned schemas and versions; a registry accepts their assignments; interchange adds the canonical encoding route and tested schema and registry claims. pn-hash supplies a 32-byte hashing protocol. The specified pn-graphql-cbor library will share domain-neutral GraphQL parsing, bounds and request forms over CBOR; consumers retain schema content, views, resolver semantics, domain errors and edition content. Data structure and encoding, parsing and validation, bounds and counting, costs, execution and request/response forms can be transport work when they meet (`crit:graphql:shared-form`); HTTP, hyper, tower, listeners, connections, service and lifecycle belong to consumers (`def:graphql:meaning-forms-wire`), (`dec:graphql:library-direction`), (`[PEERNETWORK-dec:decomposition:document-crates]`). No parser or engine route is built by this document.

**Principle (Domain facts stay with consumers)** · `prin:practice:domain-boundary` Transport decides from syntax, bytes, declared schemas and resource allowances. A decision needing a consumer's token, account, chain or other domain fact belongs with that consumer. This makes encoding and refusals reviewable at their boundary (`arg:practice:local-reasoning`).

**Caveat (What this repository does not supply)** · `cav:practice:no-domain` This repository supplies no application schema, view type, identity recipe, domain validation, storage service or network protocol (`prin:practice:domain-boundary`). The Peer Network's API control carriers stay in its node package (`dec:practice:api-carriers`). A carried document keeps its canonical name and acceptance laws; carriage adds no meaning to its contents (`[PEERNETWORK-amend:interchange:api-messages]`).

## Transport crates · `sec:practice:crates`

**Decision (The crate split)** · `dec:practice:crate-plan` The split in (`tab:practice:transport-crates`) follows the source's transport packages and document layers (`[PEERNETWORK-dec:decomposition:document-crates]`), and adds the specified pn-graphql-cbor boundary under (`dec:graphql:library-direction`), (`dec:practice:graphql-name`).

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
|pn-graphql-cbor (specified)|Bounded GraphQL parsing and optional engine re-export; no implementation or Cargo member yet|

**Fact (Hasher selection)** · `fact:practice:hash-selection` This repository owns the 32-byte Hash and Hasher protocol and an optional BLAKE3 backend. Each consumer declares its own name recipe and selects a conforming hasher; the Peer Network selects BLAKE3 for its declared roles (`sig:xchg:hash-pair-api`), (`[PEERNETWORK-rule:identity:platform-hash]`), (`dec:practice:hash-selection-point`).

**Decision (Document-name selection point)** · `dec:practice:hash-selection-point` The declared role's consumer binds the recipe and its hasher; transport supplies the neutral naming route without choosing a consumer recipe or backend (`fact:practice:hash-selection`), (`[PEERNETWORK-rule:identity:recipe-permanence]`).

**Decision (API control carrier placement)** · `dec:practice:api-carriers` The Peer Network's closed control schema, register and publishers live in its node package; pn-interchange carries only generic transport entries (`prin:practice:domain-boundary`), (`dec:xchg:crate-layout`).

**Decision (GraphQL crate name)** · `dec:practice:graphql-name` Name the specified domain-neutral GraphQL-over-CBOR library pn-graphql-cbor. The name describes query forms over CBOR without assigning consumer views or HTTP service to transport (`dec:graphql:library-direction`), (`expl:practice:transport-scope`).

## Consumers and changes · `sec:practice:consumers`

**Outlook (Pinned public commits)** · `outlook:practice:consumer-pins` Peer-network-rs is the first planned consumer. Consumers will pin a published commit of this repository; moving that pin is each consumer's own reviewed change. Changed bytes, names, refusals, bounds or charges need notice before landing (`rule:practice:consumer-notice`).

**Note (Working rules)** · `rem:practice:contributing-route` [CONTRIBUTING.md](CONTRIBUTING.md) gives the working rules, label forms and current check (`guide:practice:contributing`). [AGENTS.md](AGENTS.md) explains why a statement's kind matters (`intuit:foundation:kind-is-the-thinking`). [Extraction records](adr/README.md) identify provenance and admissions; further documents live in docs/ under the declared owners (`fact:practice:document-homes`).

**Fact (Licences)** · `fact:practice:licences` First-party code is licensed AGPL-3.0-only; [LICENSE-CODE](LICENSE-CODE) carries its notice and the address of the terms (`dec:practice:licence-text`). First-party documentation is dedicated under CC0-1.0 in [LICENSE-DOCS](LICENSE-DOCS).

**Credit (Imported documentation)** · `credit:practice:import-origin` The [peer-network-rs label registry](.linter/imports/peer-network.toml) and the [CLICOMMON](.linter/imports/pn-common-clicommon.toml) and [TESTKIT](.linter/imports/pn-common-testkit.toml) support imports from pn-common export their respective source documentation at their recorded commits (`fact:practice:imported-registry`). The import identifies statements without making their text first-party authorship here.
