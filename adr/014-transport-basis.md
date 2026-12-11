# Transport basis · `spec:transport:014-transport-basis-record`

**Document (Scope and grounds)** · `guide:transport:014-transport-basis-scope` This record gives the target contract precedence over retained implementation records and records settled library choices. It does not claim that existing code implements that contract.

## Normative precedence · `sec:transport:014-transport-basis-normative-precedence`

**Decision (Basis precedence)** · `dec:transport:basis-precedence` The transport vision, principles, invariants and layer requirements define the target library contract. Retained extraction, canonical-envelope and parser records apply only within their explicit scopes; contrary implementation behavior is a gap, not an amendment to the contract. The rule-level decided values resolve the earlier operation-set question.

## Decided values · `sec:transport:014-transport-basis-decided-values`

**Decision (Initial operations)** · `dec:transport:initial-operations` Queries, mutations and CBOR-native introspection ship initially; a consumer may switch introspection off for its deployment, and subscriptions are deferred until a consumer needs them. Queries and mutations are the core exchange, introspection provides scalar-contract discovery, and subscription delivery belongs to the wire, so deferral imposes no present consumer cost.

**Decision (Library namespace root)** · `dec:transport:library-namespace-root` The root and library `extensions` key are `io.github.siedelweber.pntransport`, the reverse-domain form of the publisher-controlled host name `siedelweber.github.io`. Lowercase letters and dots keep it valid under dotted-label syntax. Each library form, kind, profile and directive takes one label under this root, chosen with its layout in the rules-layer design stage; an example CDDL namespace never becomes a library allocation.

**Decision (Spellings)** · `dec:transport:scalar-spellings` The deterministic profile's single NaN is `0xf97e00`, the typical single representation named by RFC 8949 §4.2.2. String is a CBOR text string (major type 3), and Boolean is CBOR false (`0xf4`) and true (`0xf5`), their direct counterparts in CBOR's data model. These choices give the decided values concrete spellings without changing their meaning.

**Decision (Initial hash algorithms)** · `dec:transport:initial-hash-algorithm` BLAKE3 with a 32-byte output is the only algorithm supplied initially, with its identifier under the library root and published test vectors. Another supplied algorithm is added only under a new identifier when a consumer needs it; consumers can supply hashers under their own namespaces. One supplied algorithm keeps the checked surface small, while the extension boundary covers other needs.
