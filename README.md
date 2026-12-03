# Peer Network Transport · `guide:practice:overview`

**Goal (A shared document transport)** · `goal:practice:shared-transport` The Peer Network develops these libraries in its Rust repository, peer-network-rs. Peer Network Transport (pn-transport) is their planned home for writing, reading and carrying documents without deciding what they mean to an application. It is meant to give programs a shared account of bytes, schemas, envelopes and bounded work without taking over consumer domain rules (`prin:practice:domain-boundary`).

**Fact (Present state)** · `fact:practice:present-state` This repository holds documents, licences and label declarations; it builds or releases no crates. The seven named crates in (`tab:practice:planned-crates`) exist in peer-network-rs and are planned to move here. GraphQL over CBOR has no crate there: its engine sits in the node package and its CBOR message entries in pn-interchange. Interfaces may change without notice until a consumer pins a published commit; from then on (`rule:practice:consumer-notice`) applies.

## The boundary · `sec:practice:boundary`

**Explanation (What travels)** · `expl:practice:transport-scope` The plan covers CBOR, a compact binary format for values, with one canonical document spelling; CDDL, a language describing CBOR values, with parsing, printing and name resolution; bounded CDDL checks; and build-host attributes, code prepared during compilation. Envelopes identify assigned schemas and versions; a registry accepts their assignments; interchange adds the canonical encoding route and tested schema and registry claims. The plan also covers a 32-byte hashing protocol and GraphQL queries and answers over CBOR, while consumer view types stay with their consumer (`[PEERNETWORK-dec:decomposition:document-crates]`), (`[PEERNETWORK-amend:interchange:api-messages]`).

**Principle (Domain facts stay with consumers)** · `prin:practice:domain-boundary` Transport decides from syntax, bytes, declared schemas and resource allowances. A decision needing a consumer's token, account, chain or other domain fact belongs with that consumer. This makes encoding and refusals reviewable at their boundary (`arg:practice:local-reasoning`).

**Caveat (What this repository does not supply)** · `cav:practice:no-domain` This repository plans no application schema, view type, identity recipe, domain validation, storage service or network protocol (`prin:practice:domain-boundary`). Where today's API control carriers go remains open (`open:practice:api-carriers`). A carried document keeps its canonical name and acceptance laws; carriage adds no meaning to its contents (`[PEERNETWORK-amend:interchange:api-messages]`).

## Planned crates · `sec:practice:crates`

**Proposal (The crate split)** · `proposal:practice:crate-plan` The split in (`tab:practice:planned-crates`) follows peer-network-rs's transport packages and document layers (`[PEERNETWORK-dec:decomposition:document-crates]`). The GraphQL crate name (`open:practice:graphql-name`) and API carrier placement (`open:practice:api-carriers`) remain open.

**Table (Planned crates)** · `tab:practice:planned-crates`

|Planned crate|Responsibility|
|-------------|--------------|
|pn-cbor-serde|Canonical and general CBOR values, validation, profiles and encoding|
|pn-cddl-serde|CDDL syntax, parsing, printing and name resolution|
|pn-document|Bounded CDDL evaluation over canonical CBOR, document declarations and publication|
|pn-document-derive|Build-host attributes for CBOR profiles and document declarations|
|pn-envelope|Assigned theories, envelopes and registry acceptance|
|pn-interchange|Interchange facade, tested schema and registry claims, and canonical encoding route|
|pn-hash|32-byte hash protocol and optional hashers|
|Name open|GraphQL queries and answers over CBOR, excluding consumer view types|

**Proposal (Hasher selection)** · `proposal:practice:hash-selection` This repository plans to own the 32-byte Hash and Hasher protocol and its hashers, with BLAKE3 the planned default; a consumer may select it or supply its own conforming hasher (`[PEERNETWORK-sig:xchg:hash-pair-api]`). Today the Peer Network selects BLAKE3 for its platform-defined names (`[PEERNETWORK-rule:identity:platform-hash]`), and its document layer fixes BLAKE3 for production naming. Protocol conformance assigns no name recipe (`[PEERNETWORK-sig:xchg:hash-pair-api]`); the future selection point is open (`open:practice:hash-selection-point`).

**Open Question (Document-name hasher selection)** · `open:practice:hash-selection-point` Where a consumer selects its document-name hasher after the move is a joint design question with peer-network-rs, decided by the project's owner. The production naming interface waits for that design (`proposal:practice:hash-selection`).

**Open Question (API control carrier placement)** · `open:practice:api-carriers` Today's pn-interchange contains the Peer Network's API control carriers, control schema and control register example. Their placement after the move is a joint design question with peer-network-rs, decided by the project's owner (`prin:practice:domain-boundary`). The move of pn-interchange waits on it.

**Open Question (GraphQL crate name)** · `open:practice:graphql-name` The project's owner chooses the GraphQL-over-CBOR crate name with its interface design; naming waits for that design (`expl:practice:transport-scope`).

## Consumers and changes · `sec:practice:consumers`

**Outlook (Pinned public commits)** · `outlook:practice:consumer-pins` Peer-network-rs is the first planned consumer. Consumers will pin a published commit of this repository; moving that pin is each consumer's own reviewed change. Changed bytes, names, refusals, bounds or charges need notice before landing (`rule:practice:consumer-notice`).

**Note (Working rules)** · `rem:practice:contributing-route` [CONTRIBUTING.md](CONTRIBUTING.md) gives the working rules, the label forms and the current check (`guide:practice:contributing`). [AGENTS.md](AGENTS.md) explains why choosing a statement's kind is part of understanding it (`intuit:foundation:kind-is-the-thinking`). Records may live in adr/ and further documents in docs/ under the declared owners (`fact:practice:document-homes`).

**Fact (Licences)** · `fact:practice:licences` First-party code is licensed AGPL-3.0-only; [LICENSE-CODE](LICENSE-CODE) carries its notice and the address of the terms (`dec:practice:licence-text`). First-party documentation is dedicated under CC0-1.0 in [LICENSE-DOCS](LICENSE-DOCS).

**Credit (Imported documentation)** · `credit:practice:import-origin` The [peer-network-rs label registry](.linter/imports/peer-network.toml) is an export of that project's CC0 documentation at its recorded source commit (`fact:practice:imported-registry`). The import identifies statements without making their text first-party authorship here.
