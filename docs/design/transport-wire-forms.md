# Wire forms for pn-transport · `spec:transport:wire-forms`

## Scope and reading contract · `sec:transport:wire-scope-and-reading-contract`

**Document (Wire scope)** · `guide:transport:wire-scope` This specification describes library wire forms, retained interpretations and their concrete layouts. SDL and responses are faithful dynamic documents; stable meaning contracts are deterministic CBOR documents. A faithful record binds delivered response bytes, served-view evidence, operation and supplied variables without a stability or retention promise. Before the stable release, library forms are read with the consumer's pinned revision; the compatibility promises in this document apply from that release (`dec:transport:stable-identities`). From that release, reuse an existing byte layout where these obligations are already expressible without changing its interpretation; give changed layouts or meanings a new identifier or edition. Concrete examples demonstrate layouts only until checked by implementation conformance tests. Rule numbers refer to the rules and their additions. Queries, mutations and consumer-enabled introspection are initial and subscriptions are deferred. Allowance units, charges, defaults and exhaustion encoding are specified in (`spec:execution:allowance-accounting-design`). (`dec:transport:initial-operations`).

**Rule (Wire CDDL reading contract)** · `rule:documents:wire-cddl-reading-contract` The CDDL blocks share one scope and use RFC 8610 notation. Each section names its entry type; when publishing a contract for that form, place its entry rule first rather than treating the support definitions' display order as a contract root. CDDL describes structure; the accompanying constraints specify identifier dispatch, retained-byte checks, deterministic spelling, GraphQL semantics and agreement between separately encoded facts. A CDDL match alone establishes none of those additional findings. A byte string controlled by `.cbor` contains exactly one encoded CBOR item, not a sequence; inspecting it for a separately requested check never permits rewriting its bytes. [CDDL controls](https://www.rfc-editor.org/rfc/rfc8610.html#section-3.8.4).

**Definition (Wire identifiers and editions)** · `def:documents:wire-identifiers-and-editions` The library root is `io.github.siedelweber.pntransport`. Each suffix in this table is one label appended to that root, including the preceding dot. These are form identifiers, not repository statement labels. Before the stable release every library-assigned edition in this table is zero, written `[0, 0, 0]` for a triple, and a form's meaning is the one defined by the revision the consumer pins (`dec:transport:stable-identities`). Component compatibility promises begin with the first nonzero edition at the stable release: a new major component is a new document type, and a new minor component only adds optional fields, so a reader of the later minor edition reads documents of the earlier one, while an earlier reader refuses a field it does not know. The patch component carries no compatibility promise. From that release, a change of meaning takes a new identifier or edition under (`rule:compatibility:one-meaning-per-identifier`), (`dec:transport:stable-identities`).

**Table (Scope and reading contract)** · `tab:transport:wire-identifier-suffix-table` The table gives each identifier suffix and the contract it names under (`def:documents:wire-identifiers-and-editions`).

|Suffix|Identified contract|
|------|-------------------|
|`.name`|Self-describing name layout|
|`.blake332`|Unkeyed BLAKE3, first 32 output bytes|
|`.det`|The single built-in deterministic profile|
|`.document`|Standalone declaration and body layout|
|`.cddl`|Exact-text CDDL document kind and namespace|
|`.cddlquery`|CDDL query document kind and namespace|
|`.specifiedby`|Scalar contract URL carrier|
|`.contract`|Non-scalar contract directive and carrier|
|`.schema`|Schema binding in library extensions|
|`.gqlprojection`|GraphQL view selection, assembly order and SDL-model lowering, edition 0 (`def:graphql:schema-projection-edition`)|
|`.response`|Faithful GraphQL response reading form used here|
|`.request`|Native GraphQL request layout, edition 0 (`dec:graphql:exchange-request-identity`)|
|`.record`|Faithful record kind and namespace|
|`.variables`|Inline/by-name variable-binding layout|
|`.bundle`|Bundle layout and standalone bundle kind and namespace|
|`.completeness`|Finite material-inventory declaration|
|`.report`|Separate-findings report kind and namespace|
|`.leaf`|Insertion/reference discriminator and carriage|
|`.blob`|Base blob document kind and namespace|
|`.media`|Media document kind and namespace|
|`.accounting`|Common allowance charge schedule, edition 0 (`def:execution:account-schedule-identity`)|
|`.exhaustion`|Separate allowance-exhaustion carrier, edition 0 (`def:execution:account-exhaustion-form`)|
|`.reportexhaustion`|Curtailed check report paired with its exhaustion carrier, edition 0 (`dec:evidence:records-exhaustion-carrier`)|
|`.sdlprint`|Canonical SDL printer mapping, edition `[0, 0, 0]` (`dec:sdlserde:printer-edition`)|
|`.constraints`|The descriptor carrier grammar, literal extraction, local dispatch table and evaluation rules of this edition.|
|`.constraint-op-bindings`, `.constraint-op-label-branches`, `.constraint-op-association`|Binding-table structure, structural arm labels and required supplied-association binding.|
|`.constraint-op-check`, `.constraint-op-true`, `.constraint-op-false`, `.constraint-op-all`, `.constraint-op-or`, `.constraint-op-not`, `.constraint-op-iff`, `.constraint-op-when`|Identified obligations and Boolean operations.|
|`.constraint-op-eq`, `.constraint-op-lt`, `.constraint-op-le`, `.constraint-op-gt`, `.constraint-op-ge`|Exact comparisons of the specified operand sorts.|
|`.constraint-op-present`, `.constraint-op-bit`, `.constraint-op-bytes-bit`, `.constraint-op-bytes-empty`, `.constraint-op-collection-empty`, `.constraint-op-composite-empty`|Presence, bit and emptiness predicates.|
|`.constraint-op-extent-count`, `.constraint-op-extent-length`, `.constraint-op-unique-alternative`|Backed extent claims and completed unique structural selection.|
|`.constraint-op-each`, `.constraint-op-some`, `.constraint-op-some-over`, `.constraint-op-for-type`|Actual collection and resolved-type occurrence quantification.|
|`.constraint-op-order`, `.constraint-op-unique`, `.constraint-op-set`, `.constraint-op-zip-equal`, `.constraint-op-predicate`|Ordering, distinctness, explicit set/indexwise relations and supplied predicates.|
|`.constraint-op-uint`, `.constraint-op-value`, `.constraint-op-literal`, `.constraint-op-count`, `.constraint-op-bytes-length`, `.constraint-op-prefix`, `.constraint-op-bytes-uint`, `.constraint-op-selected-alternative`|Scalar, magnitude and branch-label operands.|
|`.constraint-op-root`, `.constraint-op-subject`, `.constraint-op-subjects`, `.constraint-op-keys`, `.constraint-op-values`|Explicit root/subject positions and collection views.|
|`.constraint-grammar-uint-be-min`, `.constraint-grammar-u8-tagged-le-min`|The two whole-field minimal unsigned-prefix grammars.|
|`.constraint-comparator-natural`, `.constraint-comparator-bytes-lex`, `.constraint-comparator-text-utf8`, `.constraint-comparator-fixed-bytes-uint`, `.constraint-comparator-tuple`|Identified ordering and equality relations, including explicit comparator parameters.|
|`.gql-int`, `.gql-float`, `.gql-string`, `.gql-boolean`, `.gql-id`|Built-in scalar descriptors, edition `[0, 0, 0]` (`tab:graphql:scalar-forms-identities`)|
|`.gql-schema`, `.gql-type`, `.gql-typekind`, `.gql-field`, `.gql-inputvalue`, `.gql-enumvalue`, `.gql-directive`, `.gql-directivelocation`|Introspection type descriptors, edition `[0, 0, 0]` (`tab:graphql:scalar-forms-identities`)|
|`.bytes`, `.bigint`, `.decimal`|Opt-in byte-string, big-integer and exact-decimal scalar contract namespaces, version `[0, 0, 0]` (`tab:graphql:scalar-forms-sources`)|
|`.inserted`, `.referenced`, `.documentleaf`|Opt-in document-leaf scalar contract namespaces, version `[0, 0, 0]`, using the provisional leaf tags (`tab:graphql:scalar-forms-sources`), (`open:graphql:scalar-forms-leaf-allocation`)|
|`.byname-name`, `.byname-version`, `.byname-value`, `.byname-material`, `.byname-contract`, `.byname-request`|By-name route input, version and retrieved-value contract namespaces, version `[0, 0, 0]`, the retrieved value using the provisional insertion tag (`tab:graphql:retrieval-identifiers`), (`open:graphql:scalar-forms-leaf-allocation`)|
|`.byname-reference-finding`, `.byname-check-status`|By-name finding union and check-status namespaces, version `[0, 0, 0]` (`tab:graphql:retrieval-identifiers`)|
|`.byname-occurrence-status`, `.byname-missing-status`, `.byname-unsupported-status`, `.byname-occurrence-finding`, `.byname-missing-finding`, `.byname-contract-checks`|Proposed new by-name status, product-finding and six-member contract-check namespaces, version `[0, 0, 0]` (`tab:graphql:retrieval-identifiers`)|
|`.byname-reference-status`, `.byname-contract-part`, `.byname-contract-check`|Retained previous-surface namespaces, version `[0, 0, 0]`; not advertised by the replacement surface and interpreted with their pinned revision (`rule:compatibility:one-meaning-per-identifier`)|
|`.byname-cbor`, `.byname-text`, `.byname-candidate`, `.byname-unique`, `.byname-matches`, `.byname-unsupported`, `.byname-result`, `.byname-query`|By-name route candidate, result and standalone query-root contract namespaces, version `[0, 0, 0]`, carrying retrieved values under the provisional insertion tag (`tab:graphql:retrieval-identifiers`), (`open:graphql:scalar-forms-leaf-allocation`)|
|`.requestmetadata`|Request metadata component, edition 0 (`def:admission:metadata-form`)|
|`.admissionfailure`|Request admission refusal detail in an individual GraphQL error's extensions, edition 0 (`def:admission:refusal-wire`)|
|`.admission`|Opt-in minimal rejection profile namespace, edition label `0` (`dec:admission:rejection-surface`)|
|`.admission-query`|Minimal rejection profile `Query` contract namespace, version `[0, 0, 0]` (`def:admission:rejection-contract`)|

**Definition (Wire identifier syntax and occurrence)** · `def:documents:wire-identifier-syntax-and-occurrence` In the CDDL, `label` is a nonempty ASCII reverse-domain identifier, with at least two dot-separated nonempty labels; each label contains lowercase letters, digits or hyphens, with neither a leading nor trailing hyphen. Consumer labels are rooted in domains they control. This syntax does not prove control or prevent misuse. The single-label suffix allocation above is confined to the library's root. Where a layout carries an identifier it carries the full string: the root as the extensions key, `.blake332` as an algorithm, `.det` as a profile, and `.cddl`, `.cddlquery`, `.record`, `.bundle`, `.report`, `.blob` and `.media` as kind and namespace. The `.constraints` identifier appears in full in its descriptor header; its operator, grammar and comparator identities occur in discovery and unsupported-capability reports (`def:constraints:descriptor-identifier-reading`). The foundation's identified forms and bindings are routed through (`spec:transport:foundation-facility-design`). The `.contract` directive appears in SDL under the spelling section 5 gives. A library contract namespace occurs in full in its CDDL head directive and query documents, a library profile namespace occurs in full in a schema binding, the root also occurs as the library's owner key in request metadata and in an individual GraphQL error's extensions, the separate exhaustion carrier carries `.exhaustion` in full as its identity and `.accounting` in full as its schedule identity (`def:execution:account-exhaustion-form`), and the curtailed check report's carrier carries `.reportexhaustion` in full as its identity (`dec:evidence:records-exhaustion-carrier`). The other suffixes identify layouts without occurring in bytes. No abbreviation table or implied algorithm is part of the encoding.

**Listing (Scope and reading contract)** · `listing:transport:wire-shared-cddl` The CDDL block gives the shared identifier, version and form definitions under (`def:documents:wire-identifier-syntax-and-occurrence`). The leading `1` of `deterministic` and `builtin-deterministic` selects the deterministic alternative of `form`, whose faithful alternative is the integer `0`; neither integer is an edition or form version under (`dec:transport:stable-identities`).

```cddl
label = tstr .regexp "[a-z0-9]([a-z0-9-]*[a-z0-9])?(\\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+"
version = [major: uint, minor: uint, patch: uint]
v0 = [0, 0, 0]
det-id = "io.github.siedelweber.pntransport.det"
blake-id = "io.github.siedelweber.pntransport.blake332"
faithful = 0
deterministic = [1, profile: label]
form = faithful / deterministic
builtin-deterministic = [1, det-id]
```

**Rule (Wire faithful default and components)** · `rule:cbor:wire-faithful-default-and-components` Faithful is the default for names used as components, declarations, bindings, records, bundles, reports and leaves. Their component encoding inherits an explicitly deterministic enclosing document when that document's profile covers the values. The two contract document kinds always declare the built-in deterministic profile. A faithful component need not use shortest heads or sorted maps; its producer's order and shape survive reading. Library metadata maps in these layouts have unique keys and the listed fields only; rejecting duplicate or unrecognized metadata is a shape check, not an instruction to sort faithful data. Open consumer maps and GraphQL extensions are explicitly identified below.

**Rule (Wire deterministic profile)** · `rule:cbor:wire-deterministic-profile` The `.det` profile implements (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`): definite lengths, shortest heads, encoded-byte lexicographic map-key order, no duplicate keys, shortest exact float width, NaN only `f9 7e 00`, and distinct negative zero `f9 80 00`. Type contracts govern ordinary integers versus bignums; tag-2 and tag-3 contents have no leading zero octets, and in a numeric union an integer is an ordinary integer if it fits and a big integer otherwise, a float stays a float in its shortest exact width, and integers and floats never convert into each other. A schema-typed bignum remains tagged even when small, the declared departure from preferred serialization under RFC 8949 §§3.4.3, 4.2.1 and 4.2.2. Other tags retain identity and deterministic contents, except that tag 24's byte payload is untouched. A reader rejects nonconforming bytes rather than repairing them. This is not a response canonicalization profile. [CBOR deterministic encoding](https://www.rfc-editor.org/rfc/rfc8949.html#section-4.2).

### Hand-derived example notation · `sec:transport:wire-hand-derived-example-notation`

**Caveat (Wire hand derived evidence limits)** · `cav:transport:wire-hand-derived-evidence-limits` Every example below is a hand derivation of the CBOR heads, lengths, field positions and literal octets. No serializer, decoder or implementation test generated or verified these examples. Capitalized byte constants are textual substitutions for the complete hex given here; juxtaposition means concatenation, without delimiters, length prefixes or a reference mechanism beyond the displayed bytes. Thus an example using constants specifies every byte, not an omitted payload. Line breaks and annotations are not bytes. Implementation tests must later expand and verify them, including rejection cases.

**Example (Wire example byte constants)** · `ex:transport:wire-example-byte-constants` `R` is the 33 ASCII octets of the root. `A`, `P`, `C`, `Q`, `U`, `B` and `T` below are complete CBOR text strings, including their heads. Their lengths are obtained by adding each ASCII suffix length to 33. `X` is a complete text string for the illustrative consumer namespace `org.example.x`; it is not a library allocation.

**Listing (Hand-derived example notation)** · `listing:transport:wire-example-constant-hex` The text block gives the byte constants that the examples substitute under (`ex:transport:wire-example-byte-constants`).

```text
R = 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c
    77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74
A = 78 2a R 2e 62 6c 61 6b 65 33 33 32       ; root.blake332: 42 text octets
P = 78 25 R 2e 64 65 74                      ; root.det: 37
C = 78 26 R 2e 63 64 64 6c                   ; root.cddl: 38
Q = 78 2b R 2e 63 64 64 6c 71 75 65 72 79    ; root.cddlquery: 43
U = 78 28 R 2e 72 65 63 6f 72 64             ; root.record: 40
B = 78 28 R 2e 62 75 6e 64 6c 65             ; root.bundle: 40
T = 78 28 R 2e 72 65 70 6f 72 74             ; root.report: 40
X = 6d 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 ; org.example.x: 13
Z = 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
    00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
O = 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
    01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
V = 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02
    02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02
```

**Caveat (Wire synthetic digest limits)** · `cav:composition:wire-synthetic-digest-limits` `Z`, `O` and `V` are deliberately synthetic 32-byte digests for layout examples. No example claims that they hash the associated SDL, operation, response or contract. They give structurally well-formed names, not successful name-check vectors. This prevents a hand layout derivation from posing as a hand computation of BLAKE3. Actual hash and end-to-end conformance vectors remain separate evidence.

## 1. Self-describing names · `sec:transport:wire-self-describing-names`

**Definition (Wire name form)** · `def:composition:wire-name-form` **Label:** `.name`; **form:** faithful as a component, deterministic under an enclosing covering profile. A standalone name carrier is `[procedure, kind, digest]`. The procedure identifier resolves the declared document reading, its byte hashing, digest length and exactly one claims-uniqueness flag; kind selects retained-blob checking or reproduction under a declared profile. A concrete typed reference `ref<A, K>` carries only the digest because its containing contract supplies A and K. The type's flag is declaration metadata, not a second assertion chosen per reference value. Identity-bearing positions require the flag true. Identity-bearing typed reference positions in library-owned forms use concrete BLAKE3-32 types claiming uniqueness; from the stable release another algorithm requires a new edition (`dec:transport:stable-identities`). (`rule:documents:self-describing-cbor-names`).

**Listing (1. Self-describing names)** · `listing:transport:wire-name-cddl` The CDDL block gives the name layouts under (`def:composition:wire-name-form`).

```cddl
name-kind = 0 / [1, profile: label]
name = [procedure: label, kind: name-kind, digest: bstr]
blob-name = [procedure: label, 0, digest: bstr]
reproducible-name = [procedure: label, [1, profile: label], digest: bstr]
ref<A, K> = bstr
identity-name = name
identity-blob-name = blob-name
identity-reproducible-name = reproducible-name
```

**Rule (Wire name type declarations)** · `rule:composition:wire-name-type-declarations` The `identity-*` productions have the semantic constraint that their resolved name type claims uniqueness. The standalone tuple remains three entries: its procedure identifier denotes the declaration carrying the flag, so no second flag is inferred or appended to a digest. Unknown declarations prevent a completed name check. From the stable release, a library type declaration's meaning, including its flag and reading, cannot change under that same type identifier (`dec:transport:stable-identities`). (`rule:documents:library-form-reference-algorithm`), (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`), (`inv:representation:the-uniqueness-claim-is-explicit-and-honoured`).

**Rule (Wire library reference types)** · `rule:composition:wire-library-reference-types` The library-owned reference aliases implement the algorithm policy of (`rule:documents:self-describing-cbor-names`); their shape is a rule-level format requirement. (`rule:documents:library-form-reference-algorithm`), (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`), (`inv:representation:the-uniqueness-claim-is-explicit-and-honoured`).

**Listing (Library reference CDDL)** · `listing:transport:wire-library-reference-cddl` The CDDL block gives the concrete library reference aliases (`rule:composition:wire-library-reference-types`).

```cddl
library-blob-ref = ref<blake-id, 0>
library-cddl-ref = ref<blake-id, [1, det-id]>
library-document-ref = [0, ref<blake-id, 0>] / [1, ref<blake-id, [1, det-id]>]
library-repro-ref = ref<blake-id, [1, det-id]>
```

**Definition (Library reference policy)** · `def:composition:wire-library-reference-policy` `blake-id` declares ordinary exact-byte BLAKE3 with its first 32 output bytes and claims uniqueness. The 0/1 branch of `library-document-ref` declares blob/deterministic kind; it is not an inferred kind or an algorithm field. From the stable release, another algorithm or newly admitted deterministic-profile branch takes a new edition of the enclosing library form (`dec:transport:stable-identities`). (`rule:documents:library-form-reference-algorithm`).

**Rule (Identity reference positions)** · `rule:composition:wire-identity-reference-positions` Names carried as the subject of a check are data, not identity references: the `expected` input in a report admits either flag. Identity-bearing CDDL, SDL, operation, variable, bundle-member and report-source references require the flag true. Consumer-defined scalar reference types retain their declared algorithms. From the stable release, a library name type's reading, hash, width and flag keep one meaning under its identifier (`dec:transport:stable-identities`). (`rule:documents:library-form-reference-algorithm`), (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`), (`inv:representation:the-uniqueness-claim-is-explicit-and-honoured`).

**Rule (Wire name dispatch and checking)** · `rule:composition:wire-name-dispatch-and-checking` Resolve the naming procedure and kind from the standalone carrier or concrete reference type before checking digest length or running its declared reading. The supplied `.blake332` procedure is the exact-byte reading followed by ordinary unkeyed BLAKE3 with its first 32 output bytes and claims uniqueness; the hash itself remains bytes in, digest out. Consumer procedure declarations supply their reading, hashing, length, flag and test vectors. A completed check reports only the declared reading's result and flag. Unknown declarations or required algorithms yield algorithm not supported without guessing a flag or using width as a fallback. Digest length disagreement is malformed input, and profile conformance is a separate finding. Two different documents satisfying one uniqueness-claiming name cause a release/debug panic; same bytes are the same document. No successful check proves byte-oracle certainty, authenticity or collision resistance. (`rule:composition:declared-naming-readings`), (`rule:composition:honour-the-uniqueness-flag`).

**Example (Wire name examples)** · `ex:composition:wire-name-examples` **Hand-derived hex:** `83` starts the three-item name; `58 20` starts a 32-byte digest. The following constants are complete layout examples reused below. `NS` is a schema-source blob placeholder, `NO` an operation-source placeholder, `NR` a response placeholder, and `NC` a deterministic CDDL-document placeholder. Their encoded lengths are 80, 80, 80 and 120 bytes respectively: `A` occupies 44 bytes and `[1, P]` occupies 41 instead of the blob kind's one byte.

**Listing (1. Self-describing names)** · `listing:transport:wire-name-example-hex` The text block gives the four name constants under (`ex:composition:wire-name-examples`).

```text
NS = 83 A 00 58 20 Z
NO = 83 A 00 58 20 O
NR = 83 A 00 58 20 V
NC = 83 A 82 01 P 58 20 Z
```

**Example (Wire empty input name example)** · `ex:composition:wire-empty-input-name-example` For a real hash-contract vector, the existing ordinary-mode vector gives empty input the digest `af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262`. The corresponding blob-name encoding is hand-assembled below; the digest is transcribed from the published vector, not derived by hand or recomputed here. Empty input is a byte blob, not a valid CBOR standalone document. [Existing BLAKE3 vectors](../../packages/hash/tests/ordinary_vectors.rs).

**Listing (1. Self-describing names)** · `listing:transport:wire-empty-input-name-hex` The text block gives the encoded empty-input name under (`ex:composition:wire-empty-input-name-example`).

```text
83 A 00 58 20
af 13 49 b9 f5 f9 a1 a6 a0 40 4d ea 36 dc c9 49
9b cb 25 c9 ad c1 12 b7 cc 9a 93 ca e4 1f 32 62
```

## 2. Standalone declarations · `sec:transport:wire-standalone-declarations`

**Definition (Wire standalone form)** · `def:documents:wire-standalone-form` **Label:** `.document`; **form:** explicitly faithful or deterministic; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:documents:two-deterministic-contract-kinds`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`). The base standalone layout is a five-entry map; section 12 adds one required media-type declaration for the media kind only. Keys `0` and `1` retain the existing namespace and version roles; keys `2`, `3` and `4` mean kind, form and body. Consumer bodies can be arrays, maps, scalars or other contract-admitted CBOR shapes. The outer map is framing, not a requirement that every body be a map.

**Listing (2. Standalone declarations)** · `listing:transport:wire-standalone-cddl` The CDDL block gives the standalone declaration map under (`def:documents:wire-standalone-form`).

```cddl
document<K, N, E, F, Body> = {
  0: N,       ; namespace
  1: E,       ; format edition
  2: K,       ; document kind
  3: F,       ; faithful or deterministic profile
  4: Body
}
standalone = document<label, label, version, form, any>
```

**Rule (Wire declaration dispatch)** · `rule:documents:wire-declaration-dispatch` Kind selects a document contract; namespace identifies its publication family; edition selects the family contract's version; form selects the byte-spelling contract. None stands in for another. For the standard kinds below, kind and namespace intentionally have the same literal value, but remain separate fields; no consumer-kind equality is implied. Their outer edition is independent of the contract version inside CDDL text. From the stable release, a new interpretation of keys cannot reuse this layout's identity (`dec:transport:stable-identities`). A reader first locates the declared form without repairing the map and then checks that form over the original entire item, including declarations. Apparent sorting is not a declaration.

**Caveat (Wire component and native scope)** · `cav:documents:wire-component-and-native-scope` Names, bindings and other components used at declared positions are not additional standalone documents and need no recursive envelope. If published independently as a document, a component uses this framing with a declared kind and body contract. Raw SDL and operation source are the expressly bound text blobs of the basis, not CBOR standalone documents. Other externally defined native bytes likewise require a declaring CBOR document or schema position; sections 11–12 supply the generic document kinds for unknown and known types respectively.

**Example (Wire standalone example)** · `ex:documents:wire-standalone-example` **Hand-derived hex:** this 40-byte standalone example uses the illustrative kind and namespace `org.example.x`, edition `[1,0,0]`, faithful form `0` and integer body `0`. `a5` gives five pairs; the two occurrences of `X` occupy 14 bytes each. Its convenient key order does not make it deterministic.

**Listing (2. Standalone declarations)** · `listing:transport:wire-standalone-example-hex` The text block gives the complete standalone example under (`ex:documents:wire-standalone-example`).

```text
a5 00 X 01 83 01 00 00 02 X 03 00 04 00
```

## 3. CDDL document · `sec:transport:wire-cddl-document`

**Definition (Wire CDDL document form)** · `def:documents:wire-cddl-document-form` **Label, kind and namespace:** `.cddl`; **edition:** `[0,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:cddl-structural-checking`), (`rule:cbor:runtime-descriptions`), (`rule:documents:two-deterministic-contract-kinds`), (`rule:documents:exact-cddl-text-body`), (`rule:documents:contract-head-directives`), (`rule:graphql:required-type-contracts`), (`rule:graphql:layout-and-type-meaning`), (`rule:graphql:contract-retrieval-agreement`). The body is a byte string of exact UTF-8 CDDL source. A reproducible name taken over it covers the complete outer document, not a printer's output or the text body alone. Textual differences remain byte differences.

**Listing (3. CDDL document)** · `listing:transport:wire-cddl-document-cddl` The CDDL block gives the CDDL document layout under (`def:documents:wire-cddl-document-form`).

```cddl
cddl-id = "io.github.siedelweber.pntransport.cddl"
cddl-document = document<cddl-id, cddl-id, v0, builtin-deterministic, bstr>
```

**Rule (Wire CDDL head reading)** · `rule:documents:wire-cddl-head-reading` The head comment directives provide the contract namespace and three-part version. Require exactly one `; @pn-envelope 0`, one `; @pn-namespace "…"` and one `; @pn-version M m p` before the first CDDL rule, in that order. Accept ordinary intervening comments and blank lines; require decimal unsigned version components with no leading zero except `0`, and a namespace satisfying `label`. LF and CRLF line endings are accepted and retained. Reject duplicates, missing directives, malformed reserved directives and any later occurrence of these reserved directives. Other ordinary CDDL comments remain text; this does not import the existing assigned-theory instance-rule machinery. The marker identifies this directive vocabulary, not another envelope inserted around the source. The first CDDL rule is the contract's entry type; it must describe a value, with other rules providing its dependencies. Attaching the query to an SDL type does not rename that entry rule or select another production. These parsing choices provide one unambiguous reading without normalizing accepted text.

**Example (Wire CDDL document example)** · `ex:documents:wire-cddl-document-example` **Hand-derived hex:** `S` below contains four LF-terminated lines, of 17, 32, 20 and 9 bytes: 78 bytes in total, so its body head is `58 4e`. The contract is `org.example.x`, version `[1,0,0]`, with CDDL `x = uint`. The complete `CD` example is 211 bytes. Its own namespace and edition belong to the library document; the contract's namespace and version occur only in `S`.

**Listing (3. CDDL document)** · `listing:transport:wire-cddl-document-example-hex` The text block gives the example contract source and its complete document under (`ex:documents:wire-cddl-document-example`).

```text
S = 3b 20 40 70 6e 2d 65 6e 76 65 6c 6f 70 65 20 30 0a
    3b 20 40 70 6e 2d 6e 61 6d 65 73 70 61 63 65 20 22
    6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 22 0a
    3b 20 40 70 6e 2d 76 65 72 73 69 6f 6e 20 31 20 30 20 30 0a
    78 20 3d 20 75 69 6e 74 0a
CD = a5 00 C 01 83 00 00 00 02 C 03 82 01 P 04 58 4e S
```

## 4. CDDL query document · `sec:transport:wire-cddl-query-document`

**Definition (Wire CDDL query form)** · `def:documents:wire-cddl-query-form` **Label, kind and namespace:** `.cddlquery`; **edition:** `[0,0,0]`; **form:** `.det`. The body is `[contract-namespace, contract-version, document-reference]`, where `library-cddl-ref` is fixed by the library-form algorithm policy. It requests a particular stable contract using a uniqueness-claiming name type and supplies namespace/version metadata for a separate check, never a latest-version search. The SDL attachment supplies the type name; no type-name field is added. (`rule:documents:two-deterministic-contract-kinds`), (`rule:documents:cddl-query-contents`), (`rule:graphql:required-type-contracts`), (`rule:graphql:scalar-contract-carrier`), (`rule:graphql:non-scalar-contract-carrier`), (`rule:graphql:contract-discovery`), (`rule:graphql:common-by-name-route`), (`rule:graphql:contract-retrieval-agreement`).

**Listing (4. CDDL query document)** · `listing:transport:wire-cddl-query-cddl` The CDDL block gives the CDDL query document layout under (`def:documents:wire-cddl-query-form`).

```cddl
cddlquery-id = "io.github.siedelweber.pntransport.cddlquery"
query-body = [namespace: label, version: version, document: library-cddl-ref]
cddl-query = document<cddlquery-id, cddlquery-id, v0, builtin-deterministic, query-body>
```

**Rule (Wire query agreement checks)** · `rule:documents:wire-query-agreement-checks` Resolve `library-cddl-ref` as the BLAKE3-32 reference that the library-form algorithm policy fixes and require a uniqueness-claiming reproducible name under `.det`. Apply the declared naming reading, report its flag and separately check the returned CDDL document's kind, edition and deterministic form and the head namespace/version against the query. A name match proves only its declared reading; it does not prove directive agreement or identify original bytes as an oracle. Missing or unsupported material remains distinct. Different matching bytes under one uniqueness-claiming name panic rather than becoming a mismatch or set.

**Example (Wire CDDL query example)** · `ex:documents:wire-cddl-query-example` **Hand-derived hex:** `CQ` below is the complete 194-byte query example: the declaration through key `4` occupies 141 bytes, and the body occupies `1 + 14 + 4 + 34 = 53`. The last 34 bytes are the byte-string head and 32-byte digest of the CDDL-document reference; the query contract supplies BLAKE3-32, its uniqueness claim and the deterministic name kind. The all-zero digest is synthetic, not a claim that `CD` hashes to zero. A test may check its shape and metadata without pretending the name check succeeds.

**Listing (4. CDDL query document)** · `listing:transport:wire-cddl-query-example-hex` The text block gives the complete query document example under (`ex:documents:wire-cddl-query-example`).

```text
CQ = a5 00 78 2b 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 71 75 65 72 79 01 83 00 00 00 02 78 2b 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 71 75 65 72 79 03 82 01 78 25 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 64 65 74 04 83 6d 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 83 01 00 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 # 194 bytes
```

## 5. SDL contract carriers · `sec:transport:wire-sdl-contract-carriers`

**Definition (Wire contract carrier forms)** · `def:graphql:wire-contract-carrier-forms` **Labels:** `.specifiedby` and `.contract`; **form:** a text carrier of a `.det` query document, with faithful retention of the published SDL bytes; **serves:** (`rule:graphql:built-in-and-introspection-meaning`), (`rule:graphql:required-type-contracts`), (`rule:graphql:scalar-contract-carrier`), (`rule:graphql:non-scalar-contract-carrier`), (`rule:graphql:contract-discovery`), (`rule:graphql:published-sdl-authority`), (`rule:graphql:layout-and-type-meaning`), (`rule:compatibility:one-meaning-per-identifier`). The decoded carrier is exactly one `cddl-query`, including its standalone declarations. Neither a bare query body nor a URL to a mutable endpoint is accepted. Standard padded Base64 uses the RFC 4648 alphabet with no whitespace and zero unused pad bits; the literal prefix is exactly `data:application/cbor;base64,`. No percent encoding or URL-safe alphabet variant is part of this carrier. [Base64](https://www.rfc-editor.org/rfc/rfc4648.html#section-4).

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-carrier-cddl` The CDDL block gives the decoded directive-argument records under (`def:graphql:wire-contract-carrier-forms`).

```cddl
contract-url = tstr .regexp "data:application/cbor;base64,([A-Za-z0-9+/]{4})*([A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?"
scalar-carrier = { "url": contract-url }
nonscalar-carrier = { "query": contract-url }
```

**Rule (Wire directive carrier checking)** · `rule:graphql:wire-directive-carrier-checking` The CDDL describes the decoded directive-argument records for checking, not an additional CBOR serialization of SDL. Apply the URL constraints above, Base64-decode its suffix, and check `cddl-query` and its deterministic spelling. The scalar uses `@specifiedBy(url: String!)`. The non-scalar directive's identifier is `io.github.siedelweber.pntransport.contract`; its SDL spelling is `io_github_siedelweber_pntransport_contract`, an explicit mapping because GraphQL names cannot contain dots. It has exactly one required argument `query: String!`, with no default, and is not repeatable. Reserve that spelling for this signature and reject a conflicting definition rather than selecting a different directive by inference. Its definition in published SDL is exactly the following signature; surrounding descriptions or whitespace remain part of the consumer's SDL blob. [GraphQL directive definitions](https://spec.graphql.org/October2021/#sec-Type-System.Directives).

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-directive-sdl` The GraphQL block gives the contract directive's definition under (`rule:graphql:wire-directive-carrier-checking`).

```graphql
directive @io_github_siedelweber_pntransport_contract(query: String!) on OBJECT | INTERFACE | UNION | ENUM | INPUT_OBJECT
```

**Rule (Wire type contract carrier coverage)** · `rule:graphql:wire-type-contract-carrier-coverage` Require one carrier on every named type defined by the published SDL, including opt-in library scalars. A type definition and its extensions are checked together: they cannot supply competing contracts. Built-in scalars and introspection types have no carrier and retain GraphQL meaning through the fixed library forms. Scalar discovery uses `specifiedByURL` when enabled; non-scalar applications are read from the named published SDL. The machine-readable scalar carrier is the single declared deviation from the human-readable specification-link requirement, not a second schema authority.

**Example (Wire contract carrier example)** · `ex:graphql:wire-contract-carrier-example` The scalar carrier is `data:application/cbor;base64,` followed by standard padded Base64 of the complete query document. It encodes 194 query bytes as 260 Base64 octets plus the 29-octet prefix, for 289 octets. These are data URLs, not a second retrieval route.

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-carrier-octets` The text block gives the complete carrier URL octets under (`ex:graphql:wire-contract-carrier-example`).

```text
64 61 74 61 3a 61 70 70 6c 69 63 61 74 69 6f 6e 2f 63 62 6f 72 3b 62 61 73 65 36 34 2c 70 51 42 34 4b 32 6c 76 4c 6d 64 70 64 47 68 31 59 69 35 7a 61 57 56 6b 5a 57 78 33 5a 57 4a 6c 63 69 35 77 62 6e 52 79 59 57 35 7a 63 47 39 79 64 43 35 6a 5a 47 52 73 63 58 56 6c 63 6e 6b 42 67 77 41 41 41 41 4a 34 4b 32 6c 76 4c 6d 64 70 64 47 68 31 59 69 35 7a 61 57 56 6b 5a 57 78 33 5a 57 4a 6c 63 69 35 77 62 6e 52 79 59 57 35 7a 63 47 39 79 64 43 35 6a 5a 47 52 73 63 58 56 6c 63 6e 6b 44 67 67 46 34 4a 57 6c 76 4c 6d 64 70 64 47 68 31 59 69 35 7a 61 57 56 6b 5a 57 78 33 5a 57 4a 6c 63 69 35 77 62 6e 52 79 59 57 35 7a 63 47 39 79 64 43 35 6b 5a 58 51 45 67 32 31 76 63 6d 63 75 5a 58 68 68 62 58 42 73 5a 53 35 34 67 77 45 41 41 46 67 67 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 3d
```

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-carrier-base64` The text block gives the carrier's Base64 text in four-character groups under (`ex:graphql:wire-contract-carrier-example`).

```text
data:application/cbor;base64,pQB4K2lvLmdpdGh1Yi5zaWVkZWx3ZWJlci5wbnRyYW5zcG9ydC5jZGRscXVlcnkBgwAAAAJ4K2lvLmdpdGh1Yi5zaWVkZWx3ZWJlci5wbnRyYW5zcG9ydC5jZGRscXVlcnkDggF4JWlvLmdpdGh1Yi5zaWVkZWx3ZWJlci5wbnRyYW5zcG9ydC5kZXQEg21vcmcuZXhhbXBsZS54gwEAAFggAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=
```

## 6. Schema binding and library extensions · `sec:transport:wire-schema-binding-and-library-extensions`

**Definition (Wire schema and response forms)** · `def:graphql:wire-schema-and-response-forms` **Label:** `.schema`; **form:** faithful inside the faithful response. The binding is `[namespace, edition-label, served-sdl-reference]`; the last position has type `library-blob-ref` under the library-form algorithm policy and claims uniqueness. Namespace and edition designate the consumer's schema; the reference binds the exact SDL served, including its contract carriers. A new printing may be served with its own blob name, never substituted under this binding. The naming check establishes the declared exact-byte blob reading and flag, not an oracle for original bytes; an observed broken uniqueness claim panics. (`rule:graphql:built-in-and-introspection-meaning`), (`rule:graphql:input-coercion`), (`rule:graphql:graphql-map-keys`), (`rule:graphql:null-and-undefined`), (`rule:graphql:declared-tag-boundaries`), (`rule:graphql:graphql-error-distinctions`), (`rule:graphql:published-sdl-authority`), (`rule:graphql:collected-response-order`), (`rule:graphql:order-apart-from-validity`), (`rule:graphql:schema-binding-in-extensions`), (`rule:graphql:separate-answer-findings`).

**Listing (6. Schema binding and library extensions)** · `listing:transport:wire-schema-and-response-cddl` The CDDL block gives the schema binding, library extensions and response layouts under (`def:graphql:wire-schema-and-response-forms`).

```cddl
schema-binding = [namespace: label, edition: tstr .ne "", sdl: library-blob-ref]
library-extensions = { "schema": schema-binding }
extensions = {
  "io.github.siedelweber.pntransport": library-extensions,
  * tstr => any
}
response = {
  ? "data": any,
  ? "errors": [+ graphql-error],
  "extensions": extensions
}
graphql-error = {
  "message": tstr,
  ? "locations": [+ { "line": uint, "column": uint }],
  ? "path": [+ (tstr / uint)],
  ? "extensions": { * tstr => any }
}
```

**Rule (Wire response shape checks)** · `rule:graphql:wire-response-shape-checks` The wildcard in `extensions` admits other owners' keys, never a second occurrence of the library root. This edition defines only `schema` under that root; additional library entries need a specified meaning rather than being silently accepted. The response has only the three GraphQL top-level fields shown. CDDL's `any` is a structural bound, not permission to bypass schema completion: `data` is a response object or null, input and response objects use text keys, undefined is rejected, and tags occur only at declared scalar/document boundaries. Error locations are positive one-based integers; paths use response names and zero-based list indices. Source locations, paths and extensions have their GraphQL roles. A pre-execution failure omits `data`; propagated execution failure can make `data` null. At least `data` or nonempty `errors` occurs. Responses with only `extensions` are not completed answers.

**Rule (Wire response faithful reading)** · `rule:graphql:wire-response-faithful-reading` The response form declares faithful handling; adding another top-level form field would violate the response shape. Faithful-record framing and the reader's response contract carry that reading context. Its maps retain collected order; sorting for naming is forbidden. Schema-binding array order fixes positions without giving CBOR map order semantic meaning.

**Example (Wire schema and response example)** · `ex:graphql:wire-schema-and-response-example` The response binds the exact served SDL. `SB` is 51 bytes and `RE` is 113 bytes. All synthetic digests are layout placeholders.

**Listing (6. Schema binding and library extensions)** · `listing:transport:wire-schema-and-response-example-hex` The text block gives the schema binding and response examples under (`ex:graphql:wire-schema-and-response-example`).

```text
SB = 83 6d 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 61 31 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 # 51 bytes
RE = a2 64 64 61 74 61 a0 6a 65 78 74 65 6e 73 69 6f 6e 73 a1 78 21 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 a1 66 73 63 68 65 6d 61 83 6d 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 61 31 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 # 113 bytes
```

## 7. Faithful records and variable bindings · `sec:transport:wire-durable-record-and-variable-bindings`

**Definition (Wire faithful record and variable forms)** · `def:evidence:wire-durable-and-variable-forms` **Labels:** `.record` and `.variables`; **record kind and namespace:** `.record`; **edition:** `[0,0,0]`; **form:** faithful only; **serves:** (`rule:composition:retained-byte-name-checking`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:graphql:schema-binding-in-extensions`), (`rule:graphql:optional-durable-record`), (`rule:graphql:named-operation-text`), (`rule:graphql:variable-bindings`), (`rule:graphql:response-blob-identity`), (`rule:graphql:no-response-canonicalization-contract`), (`rule:graphql:external-authenticity`). The record is named only as a blob of its delivered bytes, and the response is always a blob-named tag-24 child. The response's schema binding identifies the exact SDL served for the admitted view. The operation has an explicit selected name or null for the anonymous operation, a mandatory source blob name, and optional retained raw UTF-8 source bytes; supplied variables are bound inline or by name, and the inventory states which named material is omitted. Null is not a substitute for omitting a required operation selection in a multi-operation source.

**Listing (7. Faithful records and variable bindings)** · `listing:transport:wire-durable-and-variable-cddl` The CDDL block gives the faithful record and variable-binding layouts under (`def:evidence:wire-durable-and-variable-forms`).

```cddl
record-id = "io.github.siedelweber.pntransport.record"
record-form = 0 / builtin-deterministic   ; bundles and reports only; a record is always faithful
named-response = [reference: library-blob-ref, bytes: #6.24(bstr .cbor response)]
operation-binding = {
  0: tstr / null,
  1: library-blob-ref,
  ? 2: bstr
}
variable-binding =
    [0, value: any]
  / [1, value-reference: library-blob-ref]
  / [2, value-reference: library-repro-ref]
variable-bindings = { * tstr => variable-binding }
record-body = {
  0: named-response,
  1: operation-binding,
  2: variable-bindings,
  3: bundle-body
}
faithful-record = document<record-id, record-id, v0, faithful, record-body>
```

**Rule (Wire variable binding checks)** · `rule:evidence:wire-variable-binding-checks` The variables map records supplied input values before coercion and default insertion, keyed by GraphQL variable name without `$`. A missing key means omitted; `[0, null]` means explicitly supplied null. Each supplied variable independently chooses inline or by-name, permitting mixed bindings. A named variable identifies the bytes of exactly one CBOR value interpreted under that variable's schema and operation context, not an invented standalone variable schema. If its bytes are carried in the bundle they use tag 24. A reproducible variable name requires its covering profile and type contract; a blob variable name promises only retained bytes. Ordinary inline values are unnamed nesting. Naming does not hide guessable values from candidate testing.

**Rule (Wire source retention and retrieval)** · `rule:evidence:wire-source-retention-and-retrieval` The optional operation source is raw UTF-8 because its name covers source text, not a CBOR string head. It therefore uses a byte string, not tag 24: tag 24 asserts an encoded CBOR item. The same applies to raw published SDL supplied by a bundle. This is distinct from an inserted named CBOR document or the named response. Retain and hash the exact bytes before source parsing; a reprinted source is another blob. Missing source is fetched through the single by-name route; no URL or alternate retrieval protocol is added here. [Encoded CBOR in tag 24](https://www.rfc-editor.org/rfc/rfc8949.html#section-3.4.5.1).

**Caveat (Wire faithful record evidence limits)** · `cav:evidence:wire-durable-evidence-limits` There is no signature, timestamp, producer-authentication flag or overall evidence status in the record. A consumer signature can surround its own named tag-24 carriage of the record. Nor does an empty evidence bundle mean the record is fully checked; the explicit inventory in section 8 states its limited material claim.

**Example (Wire faithful record and variable example)** · `ex:evidence:wire-durable-and-variable-example` The faithful record uses kind `io.github.siedelweber.pntransport.record` and form 0. `VB` and `OP` illustrate variables and operation binding, and `RR` carries the response unchanged with its context. Their sizes are 44, 52 and 424 bytes. No reproducible record form is admitted.

**Listing (7. Faithful records and variable bindings)** · `listing:transport:wire-durable-and-variable-example-hex` The text block gives the variable, operation and faithful record examples under (`ex:evidence:wire-durable-and-variable-example`).

```text
VB = a2 61 78 82 00 f6 61 79 82 01 58 20 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 # 44 bytes
OP = a3 00 f6 01 58 20 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 02 4c 7b 5f 5f 74 79 70 65 6e 61 6d 65 7d # 52 bytes
RR = a5 00 78 28 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 72 65 63 6f 72 64 01 83 00 00 00 02 78 28 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 72 65 63 6f 72 64 03 00 04 a4 00 82 58 20 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 d8 18 58 71 a2 64 64 61 74 61 a0 6a 65 78 74 65 6e 73 69 6f 6e 73 a1 78 21 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 a1 66 73 63 68 65 6d 61 83 6d 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 61 31 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 a3 00 f6 01 58 20 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 02 4c 7b 5f 5f 74 79 70 65 6e 61 6d 65 7d 02 a0 03 a2 00 a3 00 01 01 82 82 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 82 00 58 20 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 02 81 82 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 80 # 424 bytes
```

## 8. Bundles and completeness · `sec:transport:wire-bundles-and-completeness`

**Definition (Wire bundle and completeness forms)** · `def:composition:wire-bundle-and-completeness-forms` **Labels:** `.bundle` and `.completeness`; **standalone bundle kind and namespace:** `.bundle`; **edition:** `[0,0,0]`; **form:** faithful by default, optionally `.det` over its own framing; **serves:** (`rule:composition:retained-byte-name-checking`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:composition:name-only-reference`), (`rule:composition:explicit-following`), (`rule:composition:reference-outcomes`), (`rule:composition:completeness-and-bundles`), (`rule:composition:composition-boundary`), (`rule:graphql:optional-durable-record`), (`rule:graphql:named-operation-text`), (`rule:graphql:variable-bindings`), (`rule:graphql:separate-answer-findings`), (`rule:graphql:external-authenticity`), (`rule:graphql:limited-evidence-claims`). A bundle carries a finite explicit inventory and a list of members. It supplies bytes, not storage policy or an implicit traversal request. Faithful records embed its body as an unnamed component; a separately named bundle uses the standalone wrapper below.

**Listing (8. Bundles and completeness)** · `listing:transport:wire-bundle-cddl` The CDDL block gives the bundle and completeness layouts under (`def:composition:wire-bundle-and-completeness-forms`).

```cddl
bundle-id = "io.github.siedelweber.pntransport.bundle"
completeness = {
  0: 0 / 1,
  1: [* library-document-ref],
  2: [* library-document-ref]
}
bundle-member =
    [0, reference: library-document-ref, bytes: #6.24(bstr .cbor any)]
  / [1, reference: library-blob-ref, source: bstr]
bundle-body = {
  0: completeness,
  1: [* bundle-member]
}
bundle-document = document<bundle-id, bundle-id, v0, record-form, bundle-body>
```

**Rule (Wire bundle member carriage)** · `rule:composition:wire-bundle-member-carriage` A bundle member with discriminator 0 carries a named encoded CBOR item under tag 24; discriminator 1 carries raw UTF-8 SDL or operation source without tag 24. Inventories and members use the library reference types that the library-form algorithm policy fixes, requiring uniqueness for identity; generic references use the blob/reproducible branches their contract declares. Every member keeps its own reading form. A candidate for a non-unique matching query is not silently inserted as an identity inventory entry. Its bytes can instead be carried and separately named with a uniqueness-claiming type, or checked without identity carriage.

**Rule (Wire inventory consistency)** · `rule:composition:wire-inventory-consistency` The finite inventory identifies dependencies using uniqueness-claiming name types under the library-form algorithm policy. Compare the complete resolved name type and digest, not digest width alone. When the same identity name has two encountered document byte strings, compare them directly: identical bytes are one document and different bytes panic in release and debug. The deferred list is a subset of required names; present and deferred cannot both be asserted in the same scope. Extra members imply no check. Non-unique match sets are not identity inventories and cannot deduplicate different documents by a shared name.

**Rule (Wire faithful record inventory coverage)** · `rule:composition:wire-durable-inventory-coverage` For a faithful record the inventory at least includes its named dependencies: the exact served SDL for its admitted view, operation source, named variables, and references at declared positions found in the carried response. The inline response is carried directly rather than deferred. Further contract and child-reference dependencies can extend the inventory as explicit inspection proceeds; until that work establishes closure, present means only present for the declared scope, never transitively complete evidence. Checking inventory coverage and inspecting a carried item do not fetch further names. Missing bytes, mismatches and unsupported identifiers receive their own findings; they are not repaired by altering the producer's completeness declaration. Bytes that are present have not thereby been checked, and a profile label or current view cannot replace a missing recorded SDL.

**Example (Wire bundle and inventory examples)** · `ex:composition:wire-bundle-and-inventory-examples` The bundle examples carry a declared completeness set, a named encoded response and a raw source member. `LS` is the SDL reference written as a 36-byte typed reference; `EC` declares it as both required and deferred, `EB` supplies no members, and `BD` is a complete standalone faithful bundle. `DB`, `BM` and `BS` have sizes 119, 155 and 49 bytes. Required and deferred names are identities with the uniqueness flag true.

**Listing (8. Bundles and completeness)** · `listing:transport:wire-bundle-example-hex` The text block gives the inventory, bundle and member examples under (`ex:composition:wire-bundle-and-inventory-examples`).

```text
LS = 82 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 # 36 bytes
EC = a3 00 01 01 81 LS 02 81 LS # 79 bytes
EB = a2 00 EC 01 80 # 83 bytes
BD = a5 00 B 01 83 00 00 00 02 B 03 00 04 EB
DB = a2 00 a3 00 01 01 82 82 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 82 00 58 20 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 02 81 82 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 80 # 119 bytes
BM = 83 00 82 00 58 20 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 d8 18 58 71 a2 64 64 61 74 61 a0 6a 65 78 74 65 6e 73 69 6f 6e 73 a1 78 21 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 a1 66 73 63 68 65 6d 61 83 6d 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 61 31 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 # 155 bytes
BS = 83 01 58 20 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 4c 7b 5f 5f 74 79 70 65 6e 61 6d 65 7d # 49 bytes
```

## 9. Separate check reports · `sec:transport:wire-separate-check-reports`

**Definition (Wire check report form)** · `def:evidence:wire-check-report-form` **Label, kind and namespace:** `.report`; **edition:** `[0,0,0]`; **form:** faithful by default, optionally `.det` over report framing; **serves:** (`rule:cbor:cddl-structural-checking`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:reference-outcomes`), (`rule:graphql:contract-retrieval-agreement`), (`rule:graphql:engine-independent-answer-checking`), (`rule:graphql:order-apart-from-validity`), (`rule:graphql:separate-answer-findings`), (`rule:graphql:external-authenticity`), (`rule:graphql:limited-evidence-claims`). A report body is an ordered array of findings. It has no aggregate status and no implication from absence. An empty array records no findings. A report interrupted during checking may retain completed findings but is not a complete-answer claim; the distinct exhaustion carrier is deliberately left to accounting, not encoded as another reference outcome. A finite-action ending is the local typed cause specified by (`dec:evidence:records-ended-carriage`), not a finding or an exhaustion control. Completed findings may be encoded independently, but the report carries neither that local cause nor a terminal checking status.

**Listing (9. Separate check reports)** · `listing:transport:wire-check-report-cddl` The CDDL block gives the check report and finding layouts under (`def:evidence:wire-check-report-form`).

```cddl
path-step = [0, index: uint] / [1, key: bstr .cbor any] / [2] / [3]
location = [source: library-blob-ref, path: [* path-step]]
input = ["expected", name] / [role: tstr .ne "expected", reference: library-document-ref]
inputs = [* input]
diagnostic = [at: [* path-step], constraint: tstr, detail: tstr]
diagnostics = [* diagnostic]
answer-context = [operation: operation-binding, variables: variable-bindings]
name-outcome = "match" / "hash mismatch" / "missing"
name-result = [claims-uniqueness: bool, name-outcome] / [null, "algorithm not supported"]
reference-result = [claims-uniqueness: bool, ("verified" / "missing" / "hash mismatch")] / [null, "algorithm not supported"]
finding =
    [0, location, inputs, name-result, ? diagnostics]
  / [1, location, inputs, ("match" / "mismatch" / "unavailable"), ? diagnostics]
  / [2, location, inputs, answer-context, ("valid" / "invalid" / "unavailable"), ? diagnostics]
  / [3, location, inputs, answer-context, ("in collected order" / "not in collected order" / "unavailable"), ? diagnostics]
  / [4, location, inputs, sdl-type: tstr, ("conforms" / "does not conform" / "unavailable"), ? diagnostics]
  / [5, location, inputs, {0: name-result, 1: ("match" / "mismatch" / "not checked")}, ? diagnostics]
  / [6, location, inputs, reference-result, ? diagnostics]
  / [7, location, inputs, ("conforms" / "does not conform" / "algorithm not supported" / "unavailable"), ? diagnostics]
check-report = document<report-id, report-id, v0, record-form, [* finding]>
retrieved-material = [0, #6.24(bstr .cbor any)] / [1, bstr]
retrieval-result = [0, document: retrieved-material / null] / [1, documents: [* retrieved-material]]
```

**Rule (Retrieval result semantics)** · `rule:evidence:wire-retrieval-result-semantics` Identity references require a true uniqueness flag. The `expected` input carries a name as check data and is excluded from the general reference-role alternative; it may have either flag. The algorithm-not-supported outcome carries a null flag and no completed name check, whether the declaration or its required algorithm is unavailable; a boolean flag accompanies only a completed check result. Result branch 0 is for a uniqueness claim; branch 1 is a set for no claim, including empty and singleton sets. Set membership compares complete bytes directly. A broken uniqueness claim panics, and allowance exhaustion or incomplete enumeration is not a completed result. Raw-source material is permitted only where the declared position admits it; it does not introduce a native document kind. (`rule:composition:honour-the-uniqueness-flag`), (`rule:composition:flag-directed-retrieval-results`), (`rule:composition:release-enabled-uniqueness-assertion`), (`inv:composition:retrieved-documents-satisfy-the-declared-naming-reading`), (`inv:evidence:findings-stay-specific-to-their-evidence`), (`inv:representation:the-uniqueness-claim-is-explicit-and-honoured`), (`inv:composition:retrieval-shape-follows-the-declared-flag`), (`inv:representation:a-broken-uniqueness-claim-panics`).

**Rule (Wire finding classes and outcomes)** · `rule:evidence:wire-finding-classes-and-outcomes` Finding class 0 is a declared naming reading and its uniqueness flag, class 1 is the served-SDL association, classes 2 and 3 are validity and collected order, class 4 is type/CDDL conformance, class 5 separates naming from contract-directive agreement, class 6 is an individual reference reading and its flag, and class 7 is profile conformance. Verified or match means only the declared reading succeeded. Missing or unsupported prerequisites are not success. A broken uniqueness claim is not a class or result: it panics in release and debug. (`rule:composition:reproducible-name-checking`).

**Rule (Wire location path checking)** · `rule:evidence:wire-location-path-checking` Locations identify retained material by its actual blob name and a path into that material. Path step `0` selects an array index; `1` selects a map key whose exact encoded CBOR bytes are retained in the byte string; `2` enters a tag's content; `3` enters the single encoded item inside a tag-24 byte string. Empty path selects the root. Walking such a path never resolves a reference. Diagnostics specify a failed constraint and position without claiming consumer domain truth. If malformed bytes cannot support a structural path, use the root and state the byte offset in the diagnostic detail. Map-key comparison follows the enclosing contract, not pointer identity or a host hash-table's order.

**Rule (Wire finding inputs and context)** · `rule:evidence:wire-finding-inputs-and-context` Every finding lists its named inputs by role and exact name; validity and collected-order findings also carry the selected operation and supplied-variable bindings. A response can be checked without requesting a faithful record. When checking a record, identify it with role `context` and require these bindings and the response's exact served-SDL binding to agree with the record. A successful finding uses the required bytes; missing, malformed or unsupported evidence is not replaced by a current schema, renewed admission or rerun resolvers. Roles occur at most once except distinct `contract` inputs. These semantic checks supplement the CDDL and do not certify authenticity, trusted admission facts or honest execution.

**Table (9. Separate check reports)** · `tab:transport:wire-finding-evidence-table` The table gives each finding class's required evidence and limited result under (`rule:evidence:wire-finding-inputs-and-context`).

|Class|Required evidence and limited result|
|-----|------------------------------------|
|`0` bytes|`expected` is the name being tested; the location identifies actual retained bytes. For missing material the location points to the requesting binding instead. A match establishes the declared reading only and reports its uniqueness flag, not byte-oracle certainty or deterministic conformance.|
|`1` schema|`response` and `sdl`; locate the response's schema binding. Compare the named published SDL with that binding, including a separately supplied expected schema designation if that is part of the check. A namespace label is not proof of ownership.|
|`2` validity|`response`, `operation` and `sdl`, with operation identity matching `answer-context`; named variables and necessary `contract` inputs are identified individually. Check GraphQL validity with the selected operation and supplied variables, without execution.|
|`3` order|The same response, operation, schema and `answer-context` as class `2`, including variable and runtime-type evidence needed for field collection. Emit a positive or negative order finding only for an otherwise valid answer; pair it with the validity finding for those same inputs to display “valid, in collected order” or “valid, not in collected order”. Lack of evidence yields `unavailable`, not a guessed order.|
|`4` value|`sdl`, `query` and `contract`; locate one SDL-defined-type value and bind the selected type through its SDL contract application. Report constraint failure independently of GraphQL validity. Built-in scalars and introspection types do not acquire CDDL queries here.|
|`5` contract|`query` and `contract`; locate the query binding or fetched contract. Key `0` checks the requested name and key `1` checks both head namespace and three-part version. Missing material leaves key `1` not checked.|
|`6` reference|`expected` is the requested name as checking data; locate that occurrence or its candidate. `verified` means only that the declared reading yielded that name and reports the type's flag. The retrieval branch follows that flag; a broken uniqueness claim panics rather than becoming a finding.|
|`7` profile|`expected` is the reproducible name whose profile is tested; `contract` identifies the covering type contract when needed. Locate actual retained bytes. A byte match can coexist with `does not conform`.|

**Rule (Wire finding associations and consistency)** · `rule:evidence:wire-finding-associations-and-consistency` Named variable inputs identify the binding using role `variable/` followed by its GraphQL variable name and must agree with the recorded operation and supplied-variable bindings; inline values preserve omission and null. Value/CDDL findings bind the SDL-defined type name, query document and contract through the exact served SDL. Identity-bearing inputs use the library-form algorithm policy and require the uniqueness claim. A name-reading finding reports the flag without proving it; unsupported or absent material is not success, and a broken claim panics instead of producing competing findings. No mutable type-name registry substitutes for the recorded association.

**Example (Wire check report example)** · `ex:evidence:wire-check-report-example` The report example records a missing reference with its declared uniqueness flag. `FR` and `CR` have sizes 205 and 301 bytes. A broken uniqueness claim is a panic, not a finding. (`69`)

**Listing (9. Separate check reports)** · `listing:transport:wire-check-report-example-hex` The text block gives the finding and report examples under (`ex:evidence:wire-check-report-example`).

```text
FR = 84 06 82 58 20 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 84 82 01 4b 6a 65 78 74 65 6e 73 69 6f 6e 73 82 01 58 23 78 21 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 82 01 47 66 73 63 68 65 6d 61 82 00 02 81 82 68 65 78 70 65 63 74 65 64 83 78 2a 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 62 6c 61 6b 65 33 33 32 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 82 f5 67 6d 69 73 73 69 6e 67 # 205 bytes
CR = a5 00 78 28 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 72 65 70 6f 72 74 01 83 00 00 00 02 78 28 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 72 65 70 6f 72 74 03 00 04 81 84 06 82 58 20 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 02 84 82 01 4b 6a 65 78 74 65 6e 73 69 6f 6e 73 82 01 58 23 78 21 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 82 01 47 66 73 63 68 65 6d 61 82 00 02 81 82 68 65 78 70 65 63 74 65 64 83 78 2a 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 62 6c 61 6b 65 33 33 32 00 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 82 f5 67 6d 69 73 73 69 6e 67 # 301 bytes
```

## 10. Insertion and reference · `sec:transport:wire-insertion-and-reference`

**Definition (Wire insertion and reference form)** · `def:composition:wire-insertion-and-reference-form` **Label:** `.leaf`; **form:** faithful as a scalar component, with independent child forms and deterministic outer spelling where declared; **serves:** (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:composition:name-only-reference`), (`rule:composition:explicit-following`), (`rule:graphql:declared-tag-boundaries`), (`rule:graphql:document-leaf-positions`), (`rule:graphql:insertion-reference-discriminator`), (`rule:graphql:document-inputs`). Use two provisional tags: `60000` for insertion and `60001` for reference. These numbers are local design placeholders, not assertions that IANA has assigned or reserved them or that another protocol cannot use them. Registration is a later public act requiring a recorded grant for that public act before stable (`def:practice:acceptance-roles`); collision or allocation elsewhere requires replacing the provisional number before publication. The two tags make the branch explicit without using tag 24 to mean “reference” or “insert”.

**Listing (10. Insertion and reference)** · `listing:transport:wire-document-leaf-cddl` The CDDL block gives the insertion, reference and document-leaf layouts under (`def:composition:wire-insertion-and-reference-form`).

```cddl
inserted<A, K, D> = #6.60000(
    [0, value: D]
  / [1, digest: ref<A, K>, bytes: #6.24(bstr .cbor D)]
)
referenced<A, K> = #6.60001(ref<A, K>)
document-leaf<A, K, D> = inserted<A, K, D> / referenced<A, K>
```

**Rule (Wire leaf carriage and position checks)** · `rule:composition:wire-leaf-carriage-and-position-checks` Insertion choice `0` is an unnamed document value in ordinary nesting, with no tag 24 or invented name. Choice `1` carries a typed reference, the digest alone, beside the exact encoded child bytes in tag 24. The child declares its own form; a canonical parent never changes those bytes. A reference tag's entire content is the digest, with no algorithm, name kind, expected document kind, namespace or fetch URL alongside it. The position's scalar CDDL declares all of these by supplying `A`, `K` and the expected document `D`, and admits insertion, reference or both. Tag checking at a document-scalar position does not make generic tags valid at other GraphQL positions, and inputs containing these tags travel through CBOR variables.

**Example (Wire insertion and reference examples)** · `ex:composition:wire-insertion-and-reference-examples` For the explicitly declared consumer scalar parameters BLAKE3-32 and the deterministic profile, `LI` and `LR` contain digest-only typed references. Their sizes are 254 and 37 bytes. The library-form policy does not rewrite a consumer scalar's declared parameters.

**Listing (10. Insertion and reference)** · `listing:transport:wire-document-leaf-example-hex` The text block gives the insertion and reference examples under (`ex:composition:wire-insertion-and-reference-examples`).

```text
LI = d9 ea 60 83 01 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 d8 18 58 d3 a5 00 78 26 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 01 83 00 00 00 02 78 26 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 03 82 01 78 25 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 64 65 74 04 58 4e 3b 20 40 70 6e 2d 65 6e 76 65 6c 6f 70 65 20 30 0a 3b 20 40 70 6e 2d 6e 61 6d 65 73 70 61 63 65 20 22 6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 22 0a 3b 20 40 70 6e 2d 76 65 72 73 69 6f 6e 20 30 20 30 20 30 0a 78 20 3d 20 75 69 6e 74 0a # 254 bytes
LR = d9 ea 61 58 20 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 # 37 bytes
```

## 11. Base blob document · `sec:transport:wire-blob-document`

**Definition (Wire blob document form)** · `def:documents:wire-blob-document-form` **Label, kind and namespace:** `io.github.siedelweber.pntransport.blob` (`.blob`); **edition:** `[0,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:cddl-structural-checking`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`), (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:blob-document`). The blob document always means bytes of unknown type. Consumers with their own meaning use their own kinds; otherwise they use section 12's media document when the type is known and this blob document when it is not. The blob kind has no media-type declaration, optional or otherwise, and does not imply `application/octet-stream`.

**Listing (11. Base blob document)** · `listing:transport:wire-blob-document-cddl` The CDDL block gives the blob document layout under (`def:documents:wire-blob-document-form`).

```cddl
blob-id = "io.github.siedelweber.pntransport.blob"
blob-document = document<blob-id, blob-id, v0, builtin-deterministic, bstr>
```

**Rule (Wire blob kind dispatch)** · `rule:documents:wire-blob-kind-dispatch` The entry type is `blob-document`. It uses exactly section 2's five fields: the library's namespace, edition, kind and deterministic-profile declaration, followed by the exact file bytes as the byte-string body at key `4`. No key `5` is admitted for this kind. Its shape is already admitted by `standalone`; its kind-specific check requires `.det`, its own edition and a byte-string body.

**Rule (Wire blob exact body carriage)** · `rule:documents:wire-blob-exact-body-carriage` The body's bytes are unchanged, including an empty file, non-text bytes, line endings and any external binary grammar. They are not parsed, normalized, transcoded or placed under tag 24 merely because they happen to encode CBOR. Deterministic encoding fixes the surrounding declarations, map and byte-string head; it does not canonicalize the file. If the named blob document is inserted elsewhere, tag 24 carries the entire encoded CBOR document, preserving its own name and form.

**Rule (Wire blob document naming)** · `rule:documents:wire-blob-document-naming` An exact-byte reproducible naming reading of a blob document covers the complete deterministic document: namespace, edition, kind, profile declaration and byte-string body. It is a stable reference to the file together with its declaration as bytes of unknown type. A blob name is instead a name kind over bytes alone and promises no reproduction from a value: it can name the raw file bytes, or any other chosen bytes, including the complete encoded document. A blob name over the raw file is not the blob document's reproducible name; changing declarations changes the document's named bytes even when the file is unchanged. The CDDL document remains its own specific kind of this exact-byte-body pattern, with its own contract checks; it is not replaced by a blob or media document. Complete-byte coverage in this paragraph describes the exact-byte naming reading; other declared naming readings are permitted. A name check reports only that reading and its uniqueness flag, never a unique oracle for the original document bytes.

**Example (Wire blob document example)** · `ex:documents:wire-blob-document-example` **Hand-derived hex:** `BL` is the complete CBOR text string for `.blob`: the 33-byte root `R` plus the five-byte suffix `.blob` gives 38 text bytes, hence `78 26`. `BP` uses `a5` for five entries, edition `[0,0,0]`, form `[1,P]`, and body `42 68 69` for the file bytes `hi`. It has 134 bytes: 131 through key `4`, then the three-byte body encoding. Even though these bytes are readable as text, the blob document declares their type unknown. `R` and `P` expand to the complete hand-derived hex constants above.

**Listing (11. Base blob document)** · `listing:transport:wire-blob-document-example-hex` The text block gives the complete blob document example under (`ex:documents:wire-blob-document-example`).

```text
BL = 78 26 R 2e 62 6c 6f 62
BP = a5 00 BL 01 83 00 00 00 02 BL 03 82 01 P 04 42 68 69
```

## 12. Media document · `sec:transport:wire-media-document`

**Definition (Wire media document form)** · `def:documents:wire-media-document-form` **Label, kind and namespace:** `io.github.siedelweber.pntransport.media` (`.media`); **edition:** `[0,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:cddl-structural-checking`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`), (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:media-document`). The media document holds exact file bytes with a required, explicitly supplied RFC 6838 media type. Consumers with their own meaning use their own kinds; anything else whose type is known uses this kind. The type is neither optional nor inferred. An explicit `application/octet-stream` declaration belongs here; it is not the blob kind's unknown-type declaration.

**Listing (12. Media document)** · `listing:transport:wire-media-document-cddl` The CDDL block gives the media document layout under (`def:documents:wire-media-document-form`).

```cddl
media-id = "io.github.siedelweber.pntransport.media"
media-type = tstr .ne ""
media-core = document<media-id, media-id, v0, builtin-deterministic, bstr>
media-document = {
  ~media-core,
  5: media-type
}
standalone /= media-document
```

**Rule (Wire media kind dispatch)** · `rule:documents:wire-media-kind-dispatch` The entry type is `media-document`. CDDL unwrapping reuses section 2's five fields without nesting another map: key `4` is still the exact file bytes as a byte string, and required key `5` is the media-type declaration. The choice extension admits this six-entry kind wherever `standalone` is used; it does not admit key `5` for the blob kind or any other kind. Because the base `standalone` choice also matches a five-entry map that declares the media kind, kind dispatch applies `media-document` to that kind and refuses a missing key `5`; membership in `standalone` alone does not. The media kind always declares `.det` and its own edition. [CDDL unwrapping](https://www.rfc-editor.org/rfc/rfc8610.html#section-3.7).

**Rule (Wire media type checking)** · `rule:documents:wire-media-type-checking` The declaration is an RFC 6838 media-type string: its type and subtype follow that RFC's naming requirements, and any parameters follow its parameter requirements and the media type's specification. CDDL constrains the string carrier; those requirements are additional semantic checks. Retain the supplied string exactly, without case folding, parameter reordering or a substituted alias. A missing declaration, an empty string and null are all rejected. The declaration states what the producer calls the file; it does not prove that the bytes satisfy that media type. [RFC 6838 naming](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.2) and [parameters](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.3).

**Rule (Wire media body and naming)** · `rule:documents:wire-media-body-and-naming` The body preserves the file's exact bytes, without parsing, normalization, transcoding or content-based type inference. Under an exact-byte naming reading, a reproducible name covers the complete deterministic document, including the required media type and the body. Changing the declaration changes the named document bytes even when the file is unchanged. A raw-file blob name covers only the file bytes and is not this reproducible document name. Named insertion uses tag 24 around the entire encoded media document, not around the arbitrary file bytes alone. Complete-byte coverage in this paragraph describes the exact-byte naming reading; other declared naming readings are permitted. A name check reports only that reading and its uniqueness flag, never a unique oracle for the original document bytes.

**Example (Wire media text example)** · `ex:documents:wire-media-text-example` **Hand-derived hex, `text/plain`:** `ML` is the complete CBOR text string for `.media`: the 33-byte root `R` plus the six-byte suffix `.media` gives 39 text bytes, hence `78 27`. `MT` uses `a6` for six entries and body `42 68 69` for the file bytes `hi`. The ten ASCII octets of `text/plain` use head `6a`. The total is 148 bytes: 133 through key `4`, three for the byte-string body, and 12 for key `5` and its text value.

**Listing (12. Media document)** · `listing:transport:wire-media-text-example-hex` The text block gives the complete text/plain media document example under (`ex:documents:wire-media-text-example`).

```text
ML = 78 27 R 2e 6d 65 64 69 61
MT = a6 00 ML 01 83 00 00 00 02 ML 03 82 01 P 04 42 68 69
     05 6a 74 65 78 74 2f 70 6c 61 69 6e
```

**Example (Wire media octet example)** · `ex:documents:wire-media-octet-example` **Hand-derived hex, `application/octet-stream`:** `MO` carries the two file bytes `00 ff` under head `42`. The media-type string has 24 ASCII octets, so its text head is `78 18`. Key `5`, that two-byte head and the 24 text octets occupy 27 bytes, giving a total of `133 + 3 + 27 = 163` bytes. Both media examples put keys `0` through `5` in deterministic encoded-byte order. These examples derive layouts by hand, not digests or successful hash-check results; implementation verification remains separate.

**Listing (12. Media document)** · `listing:transport:wire-media-octet-example-hex` The text block gives the complete application/octet-stream media document example under (`ex:documents:wire-media-octet-example`).

```text
MO = a6 00 ML 01 83 00 00 00 02 ML 03 82 01 P 04 42 00 ff
     05 78 18 61 70 70 6c 69 63 61 74 69 6f 6e 2f
     6f 63 74 65 74 2d 73 74 72 65 61 6d
```

## Open points · `sec:transport:wire-open-points`

**Decision (Wire native object boundary)** · `dec:documents:wire-native-object-boundary` 1. **External native bytes:** native bytes of any external grammar are never standalone library documents. They sit inside a CBOR document or schema position whose CDDL contract declares them, typically as typed byte-string fields retaining the exact native bytes, and they may have a hash name over those exact bytes separately from the library name of the declaring CBOR document; consumer-native identifiers remain consumer-owned, and there is no native document kind. Any file's exact bytes can be the byte-string body of a declaring document under an admitting contract; with a declared covering deterministic profile, the reproducible document name covers both the file and its kind, namespace, edition and form, so identical file bytes under different declarations are different documents, while a bare file-blob name says nothing about their declared meaning. Consumers use their own kinds for their own meanings; otherwise they use section 12's media document when the type is known and section 11's blob document when it is not. The exact-text CDDL document is the library's own instance. Raw SDL and operation source retain their specified blob bindings at declared positions; raw native bytes do not become tag-24 payloads unless they are themselves an encoded CBOR item under the relevant contract. (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:blob-document`), (`rule:documents:media-document`) state this boundary.

**Caveat (Wire provisional tag allocation)** · `cav:composition:wire-provisional-tag-allocation` 3. **Provisional tag allocation:** `60000` and `60001` have no public assignment claimed here. The IANA action under its recorded grant (`def:practice:acceptance-roles`) and the resulting final values remain prerequisites to stable use. The `.leaf` mapping and byte vectors must agree with the resulting allocation; this specification makes no registration.

**Open Question (Wire runtime checking evidence)** · `open:evidence:wire-runtime-checking-evidence` 2. **Runtime evidence for independent answer checking:** collected order and some validity checks require runtime-type information that a selection may not expose. Checks use the recorded served SDL, operation, supplied variables and available type evidence, without executing resolvers or reevaluating admission. Missing evidence yields unavailable findings, not guessed types or a current-view substitution. The checking design specifies sufficient evidence and its provenance; from the stable release, adding any response or record field requires a specified compatible form or a new identifier or edition (`dec:transport:stable-identities`). Neither the record nor a positive check establishes trusted admission inputs or resolver truth. Answered by (`dec:evidence:records-runtime`) and (`cav:evidence:records-runtime-limit`). Records owns that answer; this question is removed once the designs citing it cite those statements instead.

**Open Question (Wire remaining rules contracts)** · `open:graphql:wire-remaining-rules-contracts` 4. **Rules-layer contracts and remaining qualification:** the by-name surface is specified by (`spec:graphql:retrieval-design`) with its revision-scoped identities in (`tab:graphql:retrieval-identifiers`); standard custom-scalar contracts and built-in/introspection identities by (`tab:graphql:scalar-forms-sources`) and (`tab:graphql:scalar-forms-identities`); supported CDDL evaluation by (`dec:cbor:foundation-supported-domain`); and media parameters, separators, whitespace and quoting by (`dec:documents:admission-media-syntax`) and (`def:documents:admission-media-parameters`). Finite-action endings have the local carriage in (`dec:evidence:records-ended-carriage`); their representation is (`def:execution:account-action-ending`). Combined-report exhaustion attachment belongs to Records (`dec:evidence:records-exhaustion-carrier`); accounting owns the stop and its allowance (`def:execution:account-exhaustion-form`), (`dec:execution:account-report-permit`). These design answers do not establish implementation evidence or close unrelated waits: tag allocation remains (`open:graphql:scalar-forms-leaf-allocation`), concrete naming integration evidence remains (`open:composition:naming-integration`), and media implementation qualification remains (`open:documents:admission-media-evidence`). Positive digest-linked examples and implementation verification of hand-derived bytes remain conformance work, not evidence claimed here. No alternate retrieval route, uncontracted SDL-defined type or successful unsupported check follows from an outstanding qualification. The named design owners retain these waits: Scalars closes tag allocation with assigned tag values; Names closes naming integration with its concrete backend evidence; Document admission closes media qualification with implementation evidence. Records and Wire forms own positive digest-linked examples and implementation verification of the hand-derived bytes. Runtime checking uses (`dec:evidence:records-runtime`) and (`cav:evidence:records-runtime-limit`), with no remaining choice of evidence here.

## Existing layouts superseded and retained · `sec:transport:wire-existing-layouts-superseded-and-retained`

**Caveat (Wire superseded layout scope)** · `cav:transport:wire-superseded-layout-scope` This comparison uses the retained package sources at `ba1577d1bcc91f41109a75baf3bfbc4a23a57abd` as its implementation evidence. It specifies replacement targets, not a migration or a claim that existing adopted records have already changed. Reconciliation of conflicting repository records precedes implementation. No old bytes acquire the new interpretation by inspection or successful generic decoding.

**Table (Existing layouts superseded and retained)** · `tab:transport:wire-superseded-layout-table` The table gives what the library forms do with each existing layout under (`cav:transport:wire-superseded-layout-scope`).

|Existing layout or behavior|Disposition under these forms|
|---------------------------|-----------------------------|
|Bare 32-byte `Ref` / `pn.cbor.ref32.v0`, and role-bound fixed-width document names|Superseded for library names and references by `.name` and the `.leaf` reference tag. Keep the independent byte-hashing boundary and BLAKE3 vectors; do not infer an algorithm from the old word width: a library reference is again a digest alone, but its contract declares the algorithm and name kind. [Reference encoding](../../packages/cbor-serde/src/reference.rs), [name representation](../../packages/document/src/name.rs).|
|Retained native bytes and opaque byte-string carriers|Retain exact-byte storage and hashing as utilities, not standalone document admission. The `.blob` and `.media` kinds supply generic declaring CBOR documents for unknown and known types respectively, with reproducible names; consumer kinds or CDDL-declared schema positions supply more specific meanings. This adds declarations around the unchanged file bytes rather than reinterpreting a native preimage or its old name as a blob or media document. The CDDL document remains its own kind. [Native-byte carrier](../../packages/document/src/publication.rs).|
|Envelope map: key `0` namespace, key `1` three-part version, content keys from `2`|Retain the namespace/version roles, but supersede that envelope as the standard standalone form. The new key `2` is kind, `3` form and `4` one body. Nothing in the bytes marks which of the two layouts a map uses, so the pinned revision selects the library layout before the stable release; from that release its namespace and edition select the layout under (`dec:transport:stable-identities`): under (`rule:compatibility:one-meaning-per-identifier`) a namespace and edition denote one layout, and a family adopting this layout does so under a namespace or edition that none of its envelope documents uses; otherwise old content at key `2` would be read as a kind. Array bodies remain supported. No assigned-theory registry or open-companion policy is imported, and the only version rule is the one for typed stable documents. [Envelope writer](../../packages/envelope/src/envelope.rs).|
|Debug declaration-evidence head parser and schema publication|Reuse the directive vocabulary, exact version components and rejection of duplicate reserved directives. Replace debug-only evidence and envelope-assignment coupling with runtime checking of the exact-text CDDL document and query agreement. Schema printing is not exact source retention; its output cannot silently supply an existing contract name. [Head parser](../../packages/envelope/src/declaration_evidence.rs), [publication evidence](../../packages/cddl-serde/src/publication.rs).|
|Generic tag 24 and caller-ordered CBOR response writer|Retain byte carriage and caller-order preservation as foundations. Tag 24 remains distinct from the provisional leaf discriminator. The new response form constrains top-level fields and supplies schema binding; field collection and order-preserving reading are still required. The existing writer alone supplies none of those checks. [Response writer](../../packages/interchange/src/encode.rs).|
|Canonical scalar/map machinery and canonical-only wire adapters|Reuse shortest heads, encoded-byte key order, selected NaN, negative-zero handling and byte-string adapters where they meet `.det`; do not import sorting into faithful values or treat the existing profile as the complete schema-directed one. Existing tag handling needs the bignum checks recorded in the gap analysis. [Wire adapter](../../packages/document/src/wire.rs), [numeric handling](../../packages/cbor-serde/src/scalar.rs).|
|CDDL query, SDL carriers, schema binding, faithful record, bundle/completeness and separate-findings report|These are missing layouts supplied by this specification, not renamed implementations. Existing theory acceptance, parser refusals and transient message retention are not wire-compatible substitutes. Their absent status is recorded in the gap analysis; no new implementation is asserted here.|
