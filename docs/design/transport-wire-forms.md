# Wire forms for pn-transport · `spec:transport:wire-forms`

**Document (Scope)** · `guide:transport:wire-scope` A producer writes declarations, names, contract carriers and faithful evidence; a reader recovers their exact represented claims. This document owns their wire layouts and semantic constraints. Construction, reading, capture and findings export use the complete operation boundary (`dec:operation:artifact`), (`dec:operation:export`). Structural matching alone establishes neither naming nor historical validity (`rule:cbor:cddl-structural-checking`).

## Scope and reading contract · `sec:transport:wire-scope-and-reading-contract`

**Definition (Wire identifiers and editions)** · `def:documents:wire-identifiers-and-editions` Append each suffix below to `io.github.siedelweber.pntransport`, the root chosen by (`dec:transport:library-namespace-root`). These are full wire identifiers, distinct from repository labels. Library editions and contract versions are zero, with triples written `[0, 0, 0]`; their interpretation is pinned to the selected revision (`dec:transport:stable-identities`). Stable compatibility follows (`rule:compatibility:one-meaning-per-identifier`). The `.det` profile means exactly (`rule:cbor:built-in-deterministic-profile`) with its cited numeric rules. See (`dec:graphql:schema-lower`).

**Table (Wire identifiers)** · `tab:transport:wire-identifier-suffix-table` This table allocates identifiers for the forms specified here, the standard route contracts specified by (`def:graphql:retrieval-source`), and the request and request-metadata layouts specified by (`def:graphql:exchange-request-form`) and (`def:admission:metadata-form`), under (`def:documents:wire-identifiers-and-editions`).

|Suffix|Meaning|Occurrence|
|------|-------|----------|
|`.name`, `.blake332`|Name carrier; exact-byte unkeyed BLAKE3 with 32 output bytes|layout label only: .name; encoded: .blake332|
|`.det`|Built-in deterministic profile|encoded|
|`.document`, `.cddl`, `.cddlquery`|Standalone frame; exact-text contract; pinned query|layout label only: .document; encoded: .cddl, .cddlquery|
|`.specifiedby`, `.contract`|Scalar and non-scalar SDL contract carriers|layout label only; contract has the specified SDL spelling|
|`.schema`, `.response`|Schema binding; faithful response form|layout label only|
|`.request`|Edition-zero GraphQL request (`def:graphql:exchange-request-form`)|layout label only|
|`.requestmetadata`|Request admission metadata component (`def:admission:metadata-form`)|layout label only|
|`.record`, `.variables`|Faithful record; variable bindings|layout label only: .variables; encoded: .record|
|`.bundle`, `.completeness`|Bundle; finite inventory declaration|layout label only: .completeness; encoded: .bundle|
|`.report`|Separate-findings report|encoded|
|`.leaf`|Insertion/reference carrier|layout label only|
|`.blob`, `.media`|Unknown-type bytes; explicitly typed file bytes|encoded|
|`.bytes`|Opt-in byte-string scalar contract|encoded|
|`.bigint`, `.decimal`|Opt-in big-integer and exact-decimal scalar contracts|encoded|
|`.inserted`, `.referenced`, `.documentleaf`|InsertedDocument, DocumentReference and Document scalar contract namespaces|encoded|
|`.byname-name`|Standard route PNName contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-version`|Standard route PNVersion contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-value`|Standard route PNRetrievedValue contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-material`|Standard route PNMaterial contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-contract`|Standard route PNContractExpectation contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-request`|Standard route PNByNameRequest contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-occurrence-status`|Standard route PNOccurrenceStatus contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-missing-status`|Standard route PNMissingStatus contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-unsupported-status`|Standard route PNUnsupportedStatus contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-occurrence-finding`|Standard route PNOccurrenceFinding contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-missing-finding`|Standard route PNMissingFinding contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-reference-finding`|Standard route PNReferenceFinding contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-check-status`|Standard route PNCheckStatus contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-contract-checks`|Standard route PNContractChecks contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-cbor`|Standard route PNCborCandidate contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-text`|Standard route PNTextCandidate contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-candidate`|Standard route PNCandidate contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-unique`|Standard route PNUnique contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-matches`|Standard route PNMatches contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-unsupported`|Standard route PNUnsupported contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-result`|Standard route PNByNameResult contract (`def:graphql:retrieval-source`)|encoded|
|`.byname-query`|Standard route PNRetrievalQuery contract (`def:graphql:retrieval-source`)|encoded|

**Definition (Wire identifier syntax and occurrence)** · `def:documents:wire-identifier-syntax-and-occurrence` Identifiers are nonempty ASCII reverse-domain labels with at least two dot-separated components. Components contain lowercase letters, digits and internal hyphens. Syntax establishes no domain control (`rule:documents:namespace-allocation`). An encoded identifier is always its full string. Kind, namespace, procedure and profile positions carry these strings; layout labels such as `.variables` do not add fields to their layouts. The library root itself is the extensions key. The SDL directive spelling is specified with its carrier below.

**Listing (Shared wire grammar)** · `listing:transport:wire-shared-cddl` The shared scope supplies identifier, edition and form productions (`def:documents:wire-identifier-syntax-and-occurrence`).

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
report-id = "io.github.siedelweber.pntransport.report"
evidence-frame-form = 0 / builtin-deterministic   ; bundles and reports only; a record is always faithful
```

**Rule (Wire CDDL reading contract)** · `rule:documents:wire-cddl-reading-contract` The CDDL blocks share one scope and use RFC 8610 notation. Each section names its entry type; when publishing a contract for that form, place its entry rule first rather than treating the support definitions' display order as a contract root. CDDL describes structure; the accompanying constraints specify identifier dispatch, retained-byte checks, deterministic spelling, GraphQL semantics and agreement between separately encoded facts. A CDDL match alone establishes none of those additional findings. A byte string controlled by `.cbor` contains exactly one encoded CBOR item, not a sequence. Reading that content uses the native domain of (`def:cbor:native-values-scalars`) and (`dec:cbor:native-complete-reading`), where a text string that is not valid UTF-8 is malformed; inspecting it for a separately requested check never permits rewriting its bytes. [CDDL controls](https://www.rfc-editor.org/rfc/rfc8610.html#section-3.8.4).

**Rule (Wire faithful default and components)** · `rule:cbor:wire-faithful-default-and-components` Faithful is the default for names used as components, declarations, bindings, records, bundles, reports and leaves. Their component encoding inherits an explicitly deterministic enclosing document when that document's profile covers the values. The two contract document kinds always declare the built-in deterministic profile. A faithful component need not use shortest heads or sorted maps; its producer's order and shape survive reading (`def:cbor:native-values-map-entries`), (`def:cbor:native-values-float-bits`). Library metadata maps in these layouts have unique keys and the listed fields only; rejecting duplicate or unrecognized metadata is a shape check, not an instruction to sort faithful data. Open consumer maps and GraphQL extensions are explicitly identified below. Library capture production has the prescribed spelling of (`rule:evidence:wire-capture-spelling`); that producer obligation does not narrow faithful reception.

## 1. Self-describing names · `sec:transport:wire-self-describing-names`

**Definition (Wire name form)** · `def:composition:wire-name-form` **Label:** `.name`; **form:** faithful as a component, deterministic under an enclosing covering profile. A standalone name carrier is `[procedure, kind, digest]`. The procedure identifier resolves the declared document reading, its byte hashing, digest length and exactly one claims-uniqueness flag; kind selects retained-blob checking or reproduction under a declared profile. A concrete typed reference `ref<A, K>` carries only the digest because its containing contract supplies A and K. The type's flag is declaration metadata, not a second assertion chosen per reference value. Identity-bearing positions require the flag true. Identity-bearing typed reference positions in library-owned forms use concrete BLAKE3-32 types claiming uniqueness; from the stable release another algorithm requires a new edition (`dec:transport:stable-identities`). (`rule:documents:self-describing-cbor-names`). See (`dec:composition:naming-carriers`), (`def:composition:naming-type-key`).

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

**Rule (Wire library reference types)** · `rule:composition:wire-library-reference-types` The aliases below specify the identity-bearing reference positions of these layouts under (`rule:documents:library-form-reference-algorithm`). Their resolved BLAKE3-32 digest has exactly 32 bytes. The aliases preserve the separate procedure, kind and uniqueness declarations of (`rule:documents:self-describing-cbor-names`). See (`dec:composition:naming-library-positions`).

**Listing (Library reference CDDL)** · `listing:transport:wire-library-reference-cddl` The CDDL block gives the concrete library reference aliases (`rule:composition:wire-library-reference-types`).

```cddl
library-blob-ref = ref<blake-id, 0>
library-cddl-ref = ref<blake-id, [1, det-id]>
library-document-ref = [0, ref<blake-id, 0>] / [1, ref<blake-id, [1, det-id]>]
library-repro-ref = ref<blake-id, [1, det-id]>
```

**Definition (Library reference policy)** · `def:composition:wire-library-reference-policy` `blake-id` declares ordinary exact-byte BLAKE3 with its first 32 output bytes and claims uniqueness. The 0/1 branch of `library-document-ref` declares blob/deterministic kind; it is not an inferred kind or an algorithm field. From the stable release, another algorithm or newly admitted deterministic-profile branch takes a new edition of the enclosing library form (`dec:transport:stable-identities`). (`rule:documents:library-form-reference-algorithm`).

**Rule (Identity reference positions)** · `rule:composition:wire-identity-reference-positions` Names carried as the subject of a check are data, not identity references: the `expected` input in a report admits either flag. Identity-bearing CDDL, SDL, operation, variable, bundle-member and report-source references require the flag true. Consumer-defined scalar reference types retain their declared algorithms. From the stable release, a library name type's reading, hash, width and flag keep one meaning under its identifier (`dec:transport:stable-identities`). (`rule:documents:library-form-reference-algorithm`), (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`), (`inv:representation:the-uniqueness-claim-is-explicit-and-honoured`).

## 2. Standalone declarations · `sec:transport:wire-standalone-declarations`

**Definition (Wire standalone form)** · `def:documents:wire-standalone-form` **Label:** `.document`; **form:** explicitly faithful or deterministic; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:documents:two-deterministic-contract-kinds`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`). The base standalone layout is a five-entry map; section 12 adds one required media-type declaration for the media kind only. Keys `0` and `1` have namespace and version roles; keys `2`, `3` and `4` mean kind, form and body. Consumer bodies can be arrays, maps, scalars or other contract-admitted CBOR shapes. The outer map is framing, not a requirement that every body be a map.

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

**Rule (Wire declaration dispatch)** · `rule:documents:wire-declaration-dispatch` Kind selects a document contract; namespace identifies its publication family; edition selects the family contract's version; form selects the byte-spelling contract. None stands in for another. For the standard kinds below, kind and namespace intentionally have the same literal value, but remain separate fields; no consumer-kind equality is implied. Their outer edition is independent of the contract version inside CDDL text. From the stable release, a new interpretation of keys cannot reuse this layout's identity (`dec:transport:stable-identities`). A reader first locates the declared form without repairing the map and then checks that form over the original entire item, including declarations. Apparent sorting is not a declaration. (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:representation:a-reader-checks-bytes-and-never-rewrites-them`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`). (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`).

**Caveat (Wire component and native scope)** · `cav:documents:wire-component-and-native-scope` Names, bindings and other components used at declared positions are not additional standalone documents and need no recursive envelope. If published independently as a document, a component uses this framing with a declared kind and body contract. Raw SDL and operation source are the expressly bound text blobs of the basis, not CBOR standalone documents. Other externally defined native bytes likewise require a declaring CBOR document or schema position; sections 11–12 supply the generic document kinds for unknown and known types respectively.

## 3. CDDL document · `sec:transport:wire-cddl-document`

**Definition (Wire CDDL document form)** · `def:documents:wire-cddl-document-form` **Label, kind and namespace:** `.cddl`; **edition:** `[0,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:cddl-structural-checking`), (`rule:cbor:runtime-descriptions`), (`rule:documents:two-deterministic-contract-kinds`), (`rule:documents:exact-cddl-text-body`), (`rule:documents:contract-head-directives`), (`rule:graphql:required-type-contracts`), (`rule:graphql:layout-and-type-meaning`), (`rule:graphql:contract-retrieval-agreement`). The body is a byte string of exact UTF-8 CDDL source. Under the library's exact-byte naming reading, its reproducible name covers the complete outer document, not a printer's output or the text body alone. Textual differences remain byte differences (`dec:cddl:source-and-rendering`). See (`dec:documents:admission-contract-layers`).

**Listing (3. CDDL document)** · `listing:transport:wire-cddl-document-cddl` The CDDL block gives the CDDL document layout under (`def:documents:wire-cddl-document-form`).

```cddl
cddl-id = "io.github.siedelweber.pntransport.cddl"
cddl-document = document<cddl-id, cddl-id, v0, builtin-deterministic, bstr>
```

**Rule (Wire CDDL head reading)** · `rule:documents:wire-cddl-head-reading` Under (`dec:cddl:directive-preservation`), recognize directives only in actual comment tokens, never in quoted literals. The head comment directives provide the contract namespace and three-part version. Require exactly one `; @pn-envelope 0`, one `; @pn-namespace "…"` and one `; @pn-version M m p` before the first CDDL rule, in that order. Accept ordinary intervening comments and blank lines; require decimal unsigned version components with no leading zero except `0`, and a namespace satisfying `label`. LF and CRLF line endings are accepted and retained. Reject duplicates, missing directives, malformed reserved directives and any later occurrence of these reserved directives. Other ordinary CDDL comments remain text. The marker identifies this directive vocabulary, not another envelope inserted around the source. The first CDDL rule is the contract's entry type; it must describe a value, with other rules providing its dependencies. Attaching the query to an SDL type does not rename that entry rule or select another production. These parsing choices provide one unambiguous reading without normalizing accepted text. See (`dec:documents:admission-directive-lexemes`).

## 4. CDDL query document · `sec:transport:wire-cddl-query-document`

**Definition (Wire CDDL query form)** · `def:documents:wire-cddl-query-form` **Label, kind and namespace:** `.cddlquery`; **edition:** `[0,0,0]`; **form:** `.det`. The body is `[contract-namespace, contract-version, document-reference]`, where `library-cddl-ref` is fixed by the library-form algorithm policy. It requests a particular stable contract using a uniqueness-claiming name type and supplies namespace/version metadata for a separate check, never a latest-version search. The SDL attachment supplies the type name; no type-name field is added. (`rule:documents:two-deterministic-contract-kinds`), (`rule:documents:cddl-query-contents`), (`rule:graphql:required-type-contracts`), (`rule:graphql:scalar-contract-carrier`), (`rule:graphql:non-scalar-contract-carrier`), (`rule:graphql:contract-discovery`), (`rule:graphql:common-by-name-route`), (`rule:graphql:contract-retrieval-agreement`).

**Listing (4. CDDL query document)** · `listing:transport:wire-cddl-query-cddl` The CDDL block gives the CDDL query document layout under (`def:documents:wire-cddl-query-form`).

```cddl
cddlquery-id = "io.github.siedelweber.pntransport.cddlquery"
query-body = [namespace: label, version: version, document: library-cddl-ref]
cddl-query = document<cddlquery-id, cddlquery-id, v0, builtin-deterministic, query-body>
```

**Rule (Wire query agreement checks)** · `rule:documents:wire-query-agreement-checks` The query's reference uses the declared reading of (`rule:composition:mechanisms-name-reading`). Its separate agreement checks compare the returned CDDL document's kind, edition and deterministic form and the head namespace/version against the three query fields. Result interpretation follows (`dec:composition:mechanisms-candidate-outcomes`). See (`def:documents:admission-query-agreement`), (`dec:graphql:schema-contract-association`).

## 5. SDL contract carriers · `sec:transport:wire-sdl-contract-carriers`

**Definition (Wire contract carrier forms)** · `def:graphql:wire-contract-carrier-forms` **Labels:** `.specifiedby` and `.contract`; **form:** a text carrier of a `.det` query document, with faithful retention of the published SDL bytes under (`dec:sdlserde:source-relationship`); **serves:** (`rule:graphql:built-in-and-introspection-meaning`), (`rule:graphql:required-type-contracts`), (`rule:graphql:scalar-contract-carrier`), (`rule:graphql:non-scalar-contract-carrier`), (`rule:graphql:contract-discovery`), (`rule:graphql:sdl-published-as-served`), (`rule:graphql:layout-and-type-meaning`), (`rule:compatibility:one-meaning-per-identifier`). The decoded carrier is exactly one `cddl-query`, including its standalone declarations. Neither a bare query body nor a URL to a mutable endpoint is accepted. Standard padded Base64 uses the RFC 4648 alphabet with no whitespace and zero unused pad bits; the literal prefix is exactly `data:application/cbor;base64,`. No percent encoding or URL-safe alphabet variant is part of this carrier. [Base64](https://www.rfc-editor.org/rfc/rfc4648.html#section-4). See (`dec:graphql:schema-carrier-meaning`), (`dec:graphql:scalar-forms-contract-attachment`).

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-carrier-cddl` The CDDL block gives the decoded directive-argument records under (`def:graphql:wire-contract-carrier-forms`).

```cddl
contract-url = tstr .regexp "data:application/cbor;base64,([A-Za-z0-9+/]{4})*([A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?"
scalar-carrier = { "url": contract-url }
nonscalar-carrier = { "query": contract-url }
```

**Rule (Wire directive carrier checking)** · `rule:graphql:wire-directive-carrier-checking` The CDDL describes the decoded directive-argument records for checking, not an additional CBOR serialization of SDL. Apply the URL constraints above, Base64-decode its suffix, and check `cddl-query` and its deterministic spelling. The scalar uses `@specifiedBy(url: String!)`. The non-scalar directive's identifier is `io.github.siedelweber.pntransport.contract`; its SDL spelling is `io_github_siedelweber_pntransport_contract`, an explicit mapping because GraphQL names cannot contain dots. It has exactly one required argument `query: String!`, with no default, and is not repeatable. Reserve that spelling for this signature and reject a conflicting definition rather than selecting a different directive by inference. Its definition in published SDL is exactly the following signature; surrounding descriptions or whitespace remain part of the consumer's SDL blob. [GraphQL directive definitions](https://spec.graphql.org/October2021/#sec-Type-System.Directives). (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`). (`dec:transport:contract-carriers`), (`rule:graphql:non-scalar-contract-carrier`).

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-directive-sdl` The GraphQL block gives the contract directive's definition under (`rule:graphql:wire-directive-carrier-checking`).

```graphql
directive @io_github_siedelweber_pntransport_contract(query: String!) on OBJECT | INTERFACE | UNION | ENUM | INPUT_OBJECT
```

**Rule (Wire type contract carrier coverage)** · `rule:graphql:wire-type-contract-carrier-coverage` Require one carrier on every named type defined by the published SDL, including opt-in library scalars. A type definition and its extensions are checked together: they must supply exactly one application, rejecting duplicates even when their decoded query bytes agree. Built-in scalars and introspection types have no carrier and retain GraphQL meaning through the fixed library forms. Scalar discovery uses `specifiedByURL` when enabled; non-scalar applications are read from the named published SDL. The machine-readable scalar carrier is the single declared deviation from the human-readable specification-link requirement, not a second schema authority. See (`dec:graphql:schema-carrier-meaning`).

## 6. Schema binding and library extensions · `sec:transport:wire-schema-binding-and-library-extensions`

**Definition (Wire schema and response forms)** · `def:graphql:wire-schema-and-response-forms` **Label:** `.schema`; **form:** faithful inside the faithful response. The binding is `[namespace, edition-label, served-sdl-reference]`; the last position has type `library-blob-ref` under the library-form algorithm policy and claims uniqueness. Namespace and edition designate the consumer's schema; the reference binds the exact SDL served, including its contract carriers. A new printing may be served with its own blob name, never substituted under this binding. Naming and encounter meaning follow (`rule:composition:mechanisms-name-reading`) and (`dec:composition:mechanisms-cohorts`). (`rule:graphql:built-in-and-introspection-meaning`), (`rule:graphql:input-coercion`), (`rule:graphql:graphql-map-keys`), (`rule:graphql:null-and-undefined`), (`rule:graphql:declared-tag-boundaries`), (`rule:graphql:graphql-error-distinctions`), (`rule:graphql:sdl-published-as-served`), (`rule:graphql:collected-response-order`), (`rule:graphql:order-apart-from-validity`), (`rule:graphql:schema-binding-in-extensions`), (`rule:graphql:separate-answer-findings`). See (`def:graphql:schema-provenance`).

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
  ? "extensions": { * consumer-key => any }
}
consumer-key = tstr .ne "io.github.siedelweber.pntransport"
```

**Rule (Wire response shape checks)** · `rule:graphql:wire-response-shape-checks` The wildcard in `extensions` admits other owners' keys, never a second occurrence of the library root. This edition defines only `schema` under that root in top-level extensions; additional library entries need a specified meaning rather than being silently accepted. No library entry is defined inside an error's extensions, whose keys exclude the library root under (`dec:transport:library-namespace-root`). A received error containing that key fails the response shape check; retain its bytes and error evidence without deleting the key or giving it a library meaning (`rule:graphql:wire-response-faithful-reading`), (`dec:evidence:records-error-evidence`). The response has only the three GraphQL top-level fields shown. CDDL's `any` is a structural bound, not permission to bypass schema completion: `data` is a response object or null, input and response objects use text keys, undefined is rejected, and tags occur only at declared scalar/document boundaries. Error locations are positive one-based integers; paths use response names and zero-based list indices. Source locations, paths and extensions have their GraphQL roles. A pre-execution failure omits `data`; propagated execution failure can make `data` null. At least `data` or nonempty `errors` occurs. Responses with only `extensions` are not completed answers.

**Rule (Wire response faithful reading)** · `rule:graphql:wire-response-faithful-reading` The response form declares faithful handling; adding another top-level form field would violate the response shape. Faithful-record framing and the reader's response contract carry that reading context. Reading preserves the received map order, including an order different from collected order; sorting for naming is forbidden. Produced response order follows (`rule:graphql:collected-response-order`), while its separate received-order finding follows (`rule:graphql:order-apart-from-validity`). Schema-binding array order fixes positions without giving CBOR map order semantic meaning.

## 7. Faithful records and variable bindings · `sec:transport:wire-faithful-record-and-variable-bindings`

**Definition (Wire faithful record and variable forms)** · `def:evidence:wire-faithful-and-variable-forms` **Labels:** `.record` and `.variables`; **record kind and namespace:** `.record`; **edition:** `[0,0,0]`; **form:** faithful only; **serves:** (`rule:composition:retained-byte-name-checking`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:graphql:schema-binding-in-extensions`), (`rule:graphql:optional-faithful-record`), (`rule:graphql:named-operation-text`), (`rule:graphql:variable-bindings`), (`rule:graphql:response-blob-identity`), (`rule:graphql:no-response-canonicalization-contract`), (`rule:graphql:external-authenticity`). Record naming follows (`dec:evidence:records-names`); the response field is a blob-named tag-24 child. The response's schema binding identifies the exact SDL served for the admitted view. The operation has an explicit selected name or null for the anonymous operation, a mandatory source blob name, and optional retained raw UTF-8 source bytes; supplied variables are bound inline or by name, and the inventory states which named material is omitted. Operation-selection meaning follows (`def:evidence:records-capture-inputs`). The record's carriage places for its inventory, beyond its bundle members, are fixed by (`rule:evidence:records-inventory-carriage`); a standalone bundle's remain its members. Capture production follows (`rule:evidence:wire-capture-spelling`); a received record in another faithful spelling is admitted under (`rule:evidence:wire-capture-spelling-reception`).

**Rule (Capture spelling)** · `rule:evidence:wire-capture-spelling` Capture spells its own record declarations, envelope, metadata, references and member wrappers under (`rule:evidence:wire-capture-framing`) and (`rule:evidence:wire-capture-list-order`). It preserves the response child including its nested insertions, retained source octets, supplied member payloads and inline values with retained encodings exactly, under (`rule:composition:named-child-carriage`), (`dec:evidence:records-capture-claims`), (`rule:evidence:wire-source-retention-and-retrieval`) and (`inv:representation:faithful-representation-retains-presentation`). A supplied reference's incidental encoding is not payload evidence: capture writes its complete name in the prescribed reference form. Its fixed inputs, including supplied material and variable order, are (`def:evidence:records-capture-inputs`); which supplied occurrence is retained follows (`rule:evidence:records-capture-carriage`). For equal fixed inputs and selected forms, completed representable captures have identical record bytes under (`inv:execution:the-settled-result-is-deterministic-for-equal-questions`); their blob names consequently agree under (`dec:evidence:records-names`). Carrier limits follow (`cav:evidence:wire-capture-extent`), and reception follows (`rule:evidence:wire-capture-spelling-reception`).

**Rule (Capture framing)** · `rule:evidence:wire-capture-framing` Capture writes its own integer, tag and length arguments with shortest heads and its own strings, arrays and maps with definite lengths. Its own integer-keyed maps use ascending numeric key order; the variables map instead keeps the supplied variables' retained order, with exact names and no coercion or default insertion. Array elements follow the form's positional order or (`rule:evidence:wire-capture-list-order`). Metadata text keeps its exact UTF-8, and optional fields follow the fixed input's presence. An inline native value without retained encoding is written recursively with shortest argument and length heads and definite lengths while preserving its kinds, ordered map entries, array order, tags, payloads and floating width and bits; simple values retain their value and floats are neither narrowed nor canonicalized. Any subtree with retained encoding keeps it verbatim. This preserves the native distinctions of (`def:cbor:native-values-map-entries`), (`def:cbor:native-values-float-bits`) and (`dec:cbor:native-integer-spelling`); supplied null is not omission. The variables map's retained order preserves the direct and recorded checking order of (`dec:operation:question-order`).

**Rule (Capture name-list order)** · `rule:evidence:wire-capture-list-order` The capture name key is the `library-document-ref` of the complete name, spelled under (`rule:evidence:wire-capture-framing`). Compare keys lexicographically as unsigned octets, a proper prefix first. The required-name roster contains each complete name once in ascending key order; the deferred subset is that roster filtered to deferred names. Members that capture adds use the same ascending key order after the retained occurrence for each name has been selected under (`rule:evidence:records-capture-carriage`). Every member's key is the reference form of its complete name: a raw-source member uses `[0, digest]` as its key although its member reference is a bare `library-blob-ref`. Neither a member's supplied reference encoding nor storage or completion order supplies its key. These orders align carried material with the finite inventory assertion; they do not reorder the unchanged response or coalesce its repeated insertions.

**Caveat (Capture extent)** · `cav:evidence:wire-capture-extent` A capture-owned item, or an inline native item without retained encoding, whose extent no definite head carries gives an unsupported carrier disposition with no complete record, under (`dec:operation:scoped-completion`), as does an unsupported inventory reference under (`cav:composition:wire-inventory-representability`). Capture does not truncate, invent chunk sizes or expose a partial encoding as a complete record. This is a carrier limit, not a judgment that the native value is invalid. Retained indefinite encodings remain intact when their enclosing capture envelope fits.

**Rule (Capture spelling and reception)** · `rule:evidence:wire-capture-spelling-reception` The capture spelling is a producer obligation, not an additional received-record admission condition. A record in another faithful spelling remains admissible subject to the form's shape, naming and inventory checks; it is not rewritten and carries no finding merely for that spelling difference (`inv:representation:a-reader-checks-bytes-and-never-rewrites-them`), (`rule:cbor:wire-faithful-default-and-components`). Permitted long heads, indefinite encodings and other metadata orders establish no defect, and the prescribed spelling asserts no capture provenance. Mode 1 with an empty deferred list likewise does not by itself contradict the inventory, although capture writes mode 0 when it defers no name (`rule:evidence:records-capture-carriage`).

**Listing (7. Faithful records and variable bindings)** · `listing:transport:wire-faithful-and-variable-cddl` The CDDL block gives the faithful record and variable-binding layouts under (`def:evidence:wire-faithful-and-variable-forms`).

```cddl
record-id = "io.github.siedelweber.pntransport.record"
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

**Rule (Wire variable binding checks)** · `rule:evidence:wire-variable-binding-checks` The variables map records supplied input values before coercion and default insertion, keyed by GraphQL variable name without `$`, with duplicate keys rejected. A missing key means omitted; `[0, null]` means explicitly supplied null. Each supplied variable independently chooses inline or by-name, permitting mixed bindings. A named variable identifies the bytes of exactly one CBOR value interpreted under that variable's schema and operation context, not an invented standalone variable schema. If its bytes are carried in the bundle they use tag 24. A reproducible variable name requires its covering profile and type contract; a blob variable name promises only retained bytes. Ordinary inline values are unnamed nesting. Variable evidence limits follow (`dec:evidence:records-variable-evidence`).

**Rule (Wire source retention and retrieval)** · `rule:evidence:wire-source-retention-and-retrieval` The optional operation source is raw UTF-8 because its name covers source text, not a CBOR string head. It therefore uses a byte string, not tag 24: tag 24 asserts an encoded CBOR item. The same applies to raw published SDL supplied by a bundle. This is distinct from an inserted named CBOR document or the named response. A source's blob name covers its exact supplied bytes; parsing or printing creates no replacement identity, and a reprinted source is another blob. An explicitly elected acquisition of missing source uses the single by-name route; no URL or alternate retrieval protocol is added here. [Encoded CBOR in tag 24](https://www.rfc-editor.org/rfc/rfc8949.html#section-3.4.5.1). (`inv:evidence:an-answer-retains-its-claimed-context`), (`inv:composition:reference-checking-is-not-implicit-traversal`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:composition:compose-documents-without-dissolving-their-boundaries`). (`rule:graphql:named-operation-text`), (`rule:graphql:optional-faithful-record`), (`dec:transport:completeness`).

**Caveat (Wire faithful record evidence limits)** · `cav:evidence:wire-faithful-evidence-limits` This layout has no signature, timestamp, producer-authentication flag or overall evidence-status field. Its evidence limits are (`dec:evidence:records-capture-claims`) and (`cav:evidence:records-authenticity`).

## 8. Bundles and completeness · `sec:transport:wire-bundles-and-completeness`

**Definition (Wire bundle and completeness forms)** · `def:composition:wire-bundle-and-completeness-forms` **Labels:** `.bundle` and `.completeness`; **standalone bundle kind and namespace:** `.bundle`; **edition:** `[0,0,0]`; **form:** faithful by default, optionally `.det` over its own framing; **serves:** (`rule:composition:retained-byte-name-checking`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:composition:name-only-reference`), (`rule:composition:explicit-following`), (`rule:composition:reference-outcomes`), (`rule:composition:completeness-and-bundles`), (`rule:composition:composition-boundary`), (`rule:graphql:optional-faithful-record`), (`rule:graphql:named-operation-text`), (`rule:graphql:variable-bindings`), (`rule:graphql:separate-answer-findings`), (`rule:graphql:external-authenticity`), (`rule:graphql:limited-evidence-claims`). A bundle carries a finite explicit inventory and a list of members, interpreted by (`def:composition:mechanisms-bundle-view`) and (`dec:composition:mechanisms-inventory-modes`). Faithful records embed its body as an unnamed component; a separately named bundle uses the standalone wrapper below.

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
bundle-document = document<bundle-id, bundle-id, v0, evidence-frame-form, bundle-body>
```

**Rule (Wire bundle member carriage)** · `rule:composition:wire-bundle-member-carriage` A bundle member with discriminator 0 carries a named encoded CBOR item under tag 24; discriminator 1 carries raw UTF-8 SDL or operation source without tag 24. Inventories and members use the library reference types that the library-form algorithm policy fixes, requiring uniqueness for identity; generic references use the blob/reproducible branches their contract declares. Every member keeps its own reading form. A candidate for a non-unique matching query is not silently inserted as an identity inventory entry. Its bytes can instead be carried and separately named with a uniqueness-claiming type, or checked without identity carriage. (`inv:composition:encapsulation-preserves-the-named-child`), (`inv:representation:the-uniqueness-claim-is-explicit-and-honoured`), (`prin:composition:compose-documents-without-dissolving-their-boundaries`). (`rule:composition:completeness-and-bundles`), (`dec:documents:library-form-reference-algorithm`).

**Caveat (Inventory representability)** · `cav:composition:wire-inventory-representability` The inventory's `library-document-ref` can express only the blob and built-in-profile references declared in (`def:composition:wire-library-reference-policy`). A required dependency with another naming procedure or profile cannot be silently re-labelled, omitted or assigned a guessed BLAKE3 digest. Capture requiring that dependency has an unsupported carrier disposition with no complete record, under (`dec:operation:scoped-completion`); the received response remains usable evidence. Broader inventory carriage would require a separately specified form under (`rule:documents:library-form-reference-algorithm`).

## 9. Separate check reports · `sec:transport:wire-separate-check-reports`

**Definition (Wire check report form)** · `def:evidence:wire-check-report-form` The `.report` kind and namespace use edition `[0,0,0]`, faithful framing by default or the declared built-in deterministic profile. Its body is an array of the finding rows below, representing the class meanings of (`rule:evidence:wire-finding-classes-and-outcomes`). Export eligibility, row order and the separation from terminal status are governed by (`dec:operation:export`), (`dec:operation:question-order`); this layout adds no terminal field. Interpretation of each class follows (`rule:graphql:separate-answer-findings`). A report diagnostic represents a witness of its settled finding, not an observation of the run; its presence, order and representation follow (`rule:evidence:wire-diagnostic-representation`), and the report's own items follow (`rule:evidence:wire-report-spelling`). Explanatory prose is not exported. The class repertoire is (`rule:evidence:wire-finding-classes-and-outcomes`), with instance limits under (`cav:evidence:wire-finding-representability`); it supplies neither a complete selection roster nor an omission marker. Edition `[0,0,0]` carries the classes of that repertoire as the revision in use defines them, under (`inv:compatibility:each-library-identifier-keeps-one-meaning`); fixing a report edition other than `[0,0,0]` is subject to (`open:evidence:wire-selection-report-coverage`).

**Listing (9. Separate check reports)** · `listing:transport:wire-check-report-cddl` The CDDL block gives the check report and finding layouts under (`def:evidence:wire-check-report-form`).

```cddl
path-step = [0, index: uint] / [1, key: bstr .cbor any] / [2] / [3]
location = [source: library-blob-ref, path: [* path-step]]
input = ["expected", name] / [role: tstr .ne "expected", reference: library-document-ref]
inputs = [* input]
diagnostic = [at: [* path-step], reason: tstr, operands: [* operand]]
operand = uint / bstr / tstr / [* path-step] / library-document-ref
diagnostics = [* diagnostic]
answer-context = [operation: operation-binding, variables: variable-bindings]
name-outcome = "match" / "hash mismatch" / "missing"
name-result = [claims-uniqueness: bool, name-outcome] / [null, "algorithm not supported"]
reference-result = [claims-uniqueness: bool, ("verified" / "missing" / "hash mismatch")] / [null, "algorithm not supported"]
finding =
    [0, location, inputs, name-result, diagnostics]
  / [1, location, inputs, ("match" / "mismatch" / "unavailable"), diagnostics]
  / [2, location, inputs, answer-context, ("valid" / "invalid" / "unavailable"), diagnostics]
  / [3, location, inputs, answer-context, ("in collected order" / "not in collected order" / "unavailable"), diagnostics]
  / [4, location, inputs, sdl-type: tstr, ("conforms" / "does not conform" / "unavailable"), diagnostics]
  / [5, location, inputs, {0: name-result, 1: ("match" / "mismatch" / "not checked")}, diagnostics]
  / [6, location, inputs, reference-result, diagnostics]
  / [7, location, inputs, ("conforms" / "does not conform" / "algorithm not supported" / "unavailable"), diagnostics]
  / [8, location, inputs,
      {0: ("match" / "mismatch" / "unavailable"),
       1: ("match" / "mismatch" / "unavailable")}, diagnostics]
  / [9, location, inputs, root: tstr,
      ("conforms" / "does not conform" / "unavailable"), diagnostics]
  / [11, location, inputs, range: [start: uint, end: uint],
      "malformed", diagnostics]
  / [12, location, inputs,
      ("consistent" / "inconsistent" / "unavailable"), diagnostics]
  / [13, location, inputs, declared-form: form / null,
      ("conforms" / "does not conform" / "unavailable"), diagnostics]
check-report = document<report-id, report-id, v0, evidence-frame-form, [* finding]>
```

**Rule (Report spelling)** · `rule:evidence:wire-report-spelling` In faithful framing the library writes the report's own layout items with shortest heads and definite lengths, integer map keys in ascending order and variable names in their retained order. An inline supplied value keeps its retained encoding where it has one; otherwise the library writes it with its retained kinds, member order and floating bits, shortest heads and definite lengths. An item that has no retained encoding and whose extent no definite head can carry is not representable in a report; export refuses the row carrying it, or the report whose own extent needs it, under (`dec:operation:export`). Under the built-in deterministic profile the profile fixes the spelling and its supported domain. Output spelling, including a selected deterministic profile, does not select or change an inline variable value's held evidence form or retained input measure under (`dec:evidence:records-variable-evidence`), (`def:execution:question-report-field-measures`); a derived encoding is not retained input encoding.

**Rule (Wire name result flags)** · `rule:evidence:wire-name-result-flags` The `expected` input is check data and admits either declared flag. Unsupported outcomes encode a null flag; other outcomes encode the resolved flag, including missing material. Their meaning is (`dec:composition:mechanisms-candidate-outcomes`); encounters follow (`dec:composition:mechanisms-cohorts`).

**Rule (Wire finding classes and outcomes)** · `rule:evidence:wire-finding-classes-and-outcomes` Classes 0–7 encode, respectively, naming, SDL association, validity, order, type/CDDL conformance, contract agreement, individual reference reading and profile conformance. Their judgments are (`tab:evidence:records-judgments`); their field bindings are specified below. Class 8 carries query head namespace and complete version agreement; class 9 inserted-child body-contract membership; class 11 replacement framing failure; class 12 record-inventory consistency; and class 13 inserted-child declared-form conformance outside the class-7 condition in (`tab:transport:wire-finding-evidence-table`). Class numbers discriminate meanings, not judgment positions. Number 10 is unallocated and reserves no meaning.

**Rule (Diagnostic representation)** · `rule:evidence:wire-diagnostic-representation` Every finding carries a diagnostics array. A row all of whose outcomes are match, verified, valid, in collected order, conforms or consistent carries an empty array. Any other row carries one diagnostic per witness that this form registers for its judgment under (`open:evidence:wire-diagnostic-vocabulary`), in the judging owner's semantic order, and no diagnostic for a witness that is not registered; a diagnostics array states nothing about a witness it does not carry. For conformance evidence supplied by Foundation and Constraints inside one finding, the semantic order is (`rule:evidence:records-conformance-evidence-order`); registered diagnostics preserve their order within that combined evidence. Each `at` path is relative to the root of the material named by the row's location. The `reason` is the registered token of the witness; a token has one meaning and one ordered operand schema. A schema is a fixed sequence of operand kinds, in which a `uint` count may precede that many operands of one kind. The operands are exactly that schema's values: offsets and counts as unsigned integers, octets as byte strings, exact valid text as text strings, positions as paths and material as library references. A source offset counts octets from zero at the start of the material named by the row's location, unless the token's schema names a document whose body it counts in; the end of input is the extent of the octets counted. A diagnostic carries no explanatory text and no implementation label. A witness whose operand this form cannot represent prevents export of that row under (`dec:operation:export`). Classes 8, 11, 12 and 13 have no registered witness tokens and carry empty diagnostics; their empty arrays imply no witness claim.

**Rule (Descriptor witness operands)** · `rule:evidence:wire-descriptor-witness-operands` The registrations in (`tab:evidence:wire-descriptor-witnesses`) represent the completed-false, collection-relation and comparator-sort witnesses that (`def:constraints:descriptor-truth-and-locations`) selects, and no other witness. Each diagnostic carries the prefix `C, U0, U1, D0, D1, O0, O1, m, I1 … Im, A, P, K`, then its table suffix. `C` is the row's `contract` input whose document body is the source the contract was read from and contains the `.pn` use. `U0,U1` delimit the descriptor operand at that use; `D0,D1` the literal that the operand resolves to through every alias, repeating `U0,U1` when the operand is that literal; `O0,O1` the array literal spelling the decisive predicate, through every alias. Each interval is half-open and counts the octets of `C`'s body from zero, every octet counted and none translated. It runs from the first octet of the node's first lexical atom to the octet after its last, as the model of (`dec:cddl:model-distinctions`) delimits the node: parentheses that the model retains around the node lie inside it, and an array label, separator, comment or whitespace outside the node does not. `m` counts the checks enclosing the decisive predicate, and `I1 … Im` are their IDs, outermost first. `A` is the path of the value the descriptor is attached to and `P` the path of the current value at the decisive predicate, both from the root of the material named by the row's location; `at` equals `P`. A descriptor position becomes a path under (`def:constraints:descriptor-paths`): a root position resolves from the attached value and any other from the current value; an ordinal becomes step `0`, a key step becomes step `1` with the retained encoded bytes of the matching key, and a tag step becomes step `2`. `K` is the decisive predicate's operator as the descriptor grammar spells it. A coordinate is carried even where it equals another. Operands come from the retained finding and the retained source, never from a printing of a model (`dec:cddl:source-and-rendering`), (`dec:transport:faithful-text-printing`); an extension's own detail is not an operand. These registrations do not apply to a contract prepared from an authored or edited model, to an interval outside `C`'s body, to a descriptor result retained inside a union arm's refusal under (`def:cbor:foundation-located-judgment`), or to a witness that needs an absent position, a map key or a position within one, or an association subject; a row carries no diagnostic for such a witness. A witness whose position exists but whose path is ambiguous under (`rule:evidence:wire-location-path-checking`), or whose interval bound, ordinal or cardinality exceeds `uint`, makes its row unexportable under (`rule:evidence:wire-diagnostic-representation`); no ordinal, scalar value, text or offset replaces the path.

**Table (Descriptor witness registrations)** · `tab:evidence:wire-descriptor-witnesses` Each token has one meaning, and its suffix operands follow the prefix of (`rule:evidence:wire-descriptor-witness-operands`) in the order given. A `path` is an operand of kind `[* path-step]` and `uint` the operand kind of (`listing:transport:wire-check-report-cddl`). A projected position is a member's path followed by the relation's projection path; a collection position is the path of the array or map that the collection selects. The decisive predicate and the relation witnesses are those of (`def:constraints:descriptor-truth-and-locations`).

|Reason token|Meaning|Suffix operands in order|
|------------|-------|------------------------|
|`descriptor.false`|A completed false whose decisive predicate is not a collection relation.|`n: uint`, then `n` paths: the positions written in the decisive predicate, in written order, resolved as the rule resolves them and descending through nested logic. A quantifier or relation within it contributes its collection positions only; a literal, a constant, a `selected-alternative` term or a `for-type` scope contributes none; a repeated position is repeated.|
|`descriptor.order`|The first adjacent projected pair that fails the selected order.|Earlier projected position: path; later projected position: path.|
|`descriptor.unique`|The first member equal to an earlier member, with the earliest such member.|That member's projected position: path; the earlier member's projected position: path.|
|`descriptor.subset`|The first left member whose class is absent on the right, for `set` subset and for the first inclusion of `set` equal.|Left projected position: path; right collection position: path.|
|`descriptor.equal-right`|For `set` equal whose first inclusion holds, the first right member whose class is absent on the left.|Right projected position: path; left collection position: path.|
|`descriptor.disjoint`|The first left member whose class occurs on the right, with the first such right member.|Left projected position: path; right projected position: path.|
|`descriptor.zip-count`|`zip-equal` whose cardinalities differ.|Left collection position: path; right collection position: path; left cardinality: uint; right cardinality: uint.|
|`descriptor.zip-value`|`zip-equal` of equal cardinalities, at its first unequal ordinal.|Ordinal: uint; left projected position: path; right projected position: path.|
|`descriptor.sort`|A comparator sort failure, which replaces the relation's truth witness; `K` and `O0,O1` name the relation.|The projected position of the first member, in the relation's retained order, whose projected value fails the comparator's sort: path.|

**Open Question (Diagnostic vocabulary)** · `open:evidence:wire-diagnostic-vocabulary` Wire registers each judgment's reason tokens and operand schemas, with vectors, once its judging owner has selected the witness. (`tab:evidence:wire-descriptor-witnesses`) registers the completed-false, collection-relation and comparator-sort witnesses of (`def:constraints:descriptor-truth-and-locations`) whose positions this form has paths for. Its other witnesses, namely invalid operands other than a comparator sort failure, malformed extents, unsupported meaning and unavailable evidence, and the selections of (`def:cbor:foundation-located-judgment`), (`def:composition:naming-evidence`), (`dec:composition:naming-unsupported-carriage`) and (`dec:documents:admission-independent-findings`), are made and wait only on this registration; a contract-source position among their operands takes the form of (`rule:evidence:wire-descriptor-witness-operands`). A witness at an absent position, at a map key or within one, or at an association subject waits on a path for that position. Static validity and order witnesses are selected under (`rule:graphql:rules-validity-witnesses`), (`tab:graphql:rules-validity-witness-positions`), (`rule:graphql:rules-merge-witness-pairs`), (`rule:graphql:rules-validity-witness-order`) and (`dec:graphql:rules-order-mismatch-witness`), and the class 3 coverage roster under (`dec:graphql:rules-order-coverage`); they wait only on their registration and required representation. Executable source faults are selected under (`dec:graphql:rules-source-fault-offset`) within its decided character domain. In a class 2 or 3 row these source witnesses and fault offsets lie in the raw executable source that the row's `operation` input names (`rule:evidence:wire-source-retention-and-retrieval`), outside the material that the row's location names, whereas (`rule:evidence:wire-diagnostic-representation`) roots every `at` path in that material and counts a source offset from it or from a named document's body. Registration must therefore count each source operand from the first octet of the raw source that holds it and say what `at` holds for a witness outside the location's material; it must also represent the operation environment of variable-dependent witnesses and the comparison root and expansion routes of merge pairs. Existing scalar operand kinds alone do not specify those schemas or supply missing position kinds. Class 3 also needs a coverage representation distinguishing local equality from non-evaluation and retaining blocked boundaries and their prerequisite evidence. All-positive rows carry empty diagnostics, so an explicit per-scope coverage export may need a separate representation decision (`dec:graphql:rules-order-coverage`). Until a coverage representation is registered, a class 3 row carries the aggregate outcome of (`tab:graphql:rules-order-coverage-outcomes`), its coverage stays local under (`dec:operation:export`), and its diagnostics state nothing about which scopes were evaluated or found equal. Dynamic positional answer witnesses are excluded from the library-produced validity finding under (`rule:graphql:rules-validity-witnesses`); they supply no diagnostic, list, enumeration, count or digest to this form, unlike assigned static or order witnesses whose diagnostic representation is unspecified. Their roster and order remain unspecified under (`open:graphql:rules-answer-finding-witnesses`), without blocking completion of the finding or supplying an unavailable outcome. Source-free executable role order remains under (`open:graphql:rules-model-witness-roles`), and Unicode-dependent fault offsets remain undecided under (`dec:graphql:rules-source-fault-offset`). SDL and CDDL source-fault offsets are selected under (`dec:sdlserde:source-fault-offset`) and (`dec:cddl:source-fault-offset`). Framing faults and profile nonconformance wait on (`open:cbor:native-fault-witnesses`), SDL and CDDL source-fault expectations on (`open:sdlserde:source-fault-witness`) and (`open:cddl:source-fault-witness`), and SDL association disagreement on (`open:graphql:schema-association-witness`). The class 1 expected schema designation has no input representation. Until a witness is registered, its row carries no diagnostic for it under (`rule:evidence:wire-diagnostic-representation`).

**Rule (Wire location path checking)** · `rule:evidence:wire-location-path-checking` Locations identify retained material by its actual blob name and a path into that material. Path step `0` selects an array index; `1` selects the value of the map entry whose key's exact encoded CBOR bytes are retained in the byte string, and no step selects a key itself; `2` enters a tag's content; `3`, applied to a tag-24 item, selects the single encoded item in its byte-string content. Empty path selects the root. Walking such a path never resolves a reference. A location names the innermost material with its own blob name that contains the located position. Where that material occurs at more than one position of the finding's subject, a location cannot represent the occurrence, and export refuses the row under (`dec:operation:export`). The same holds where the finding's subject is a supplied roster member and another supplied member of the examination has the same blob name. Diagnostics represent the judging owner's selected witness under (`rule:evidence:wire-diagnostic-representation`), without claiming consumer domain truth. A malformed-framing finding locates the root of the named material; its fault offset is a diagnostic operand once (`open:cbor:native-fault-witnesses`) selects it, never a parser's detection position. Map-key comparison follows the enclosing contract, not pointer identity or host hash-table order. Where duplicate or equivalent keys make the selected occurrence ambiguous, this path grammar cannot represent that occurrence; export refuses that coordinate under (`dec:operation:export`) rather than choosing a member. Class 11 further requires the checked material's own blob name and an empty path; an instance lacking that binding is refused rather than located in an ancestor. This carrier restriction fixes the material from which a fault offset counts once (`open:cbor:native-fault-witnesses`) selects it, and does not change the local finding's designated occurrence. Its origin range remains role-bound evidence; unbacked ranges and bounds outside `uint` are unrepresentable.

**Rule (Wire finding inputs and context)** · `rule:evidence:wire-finding-inputs-and-context` Each row encodes named inputs by role and exact name; classes 2 and 3 additionally encode answer-context. Every variable binding of an emitted row's answer context is established under (`dec:graphql:rules-answer-variable-context`); no supplied binding is omitted, no duplicate is chosen and no absence is substituted to form that context. A settled failure to establish a unique binding for the variables container or any supplied variable entry blocks both answer judgments under (`rule:evidence:records-selection-emission`), rather than producing a row with an unavailable outcome or a partial context. A record is identified by role `context`. Roles occur at most once except distinct `contract` inputs. These bindings represent the evidence association of (`dec:evidence:records-direct`), (`dec:evidence:records-presence`) and (`dec:evidence:records-surface`). In a report, answer-context omits the operation binding's source bytes, which the `operation` input names, and binds each variable as the examined evidence binds it; a variable supplied directly to examination is bound inline. Each represented inline variable binding retains its original pre-coercion occurrence, evidence form and completed producer measure under (`dec:evidence:records-variable-evidence`); these remain held evidence for export, not added report fields. Its measure follows (`def:execution:question-report-field-measures`), and a reference binding does not inline or measure the referenced target.

**Rule (Finding input roster)** · `rule:evidence:wire-finding-input-roster` The inputs array contains exactly the roles that (`tab:transport:wire-finding-evidence-table`) names for the row's class, each named variable and contract the judgment used, and a `context` input when the examined evidence is a record; it contains no incidental retained material. A contract or query input, including `root-contract`, uses the deterministic branch of `library-document-ref`, a variable input the kind its binding carries, and every other input the blob branch. Entries are ordered by unsigned lexicographic comparison of the UTF-8 bytes of their role strings; entries sharing the contract role are ordered by the encoded bytes of their reference. Identical role/reference entries occur once. This order does not change diagnostic or finding order. The `expected` input is the check-data `name` alternative of `input`.

**Rule (Finding held fields)** · `rule:evidence:wire-finding-held-fields` The held field roles of a finding row are exactly the following, where its class carries them under (`listing:transport:wire-check-report-cddl`): the location's complete source key and retained path components; each named input's complete key and the NAME part of a variable role; the established resolved claims-uniqueness Boolean or absent flag of a name-result or reference-result; the answer context's selected operation name or absence and complete operation-source key, and each variable binding's variable name, inline/blob/reproducible choice and inline variable value or complete reference key; class 4's exact SDL type name; class 9's exact root name; class 11's range bounds; class 13's established form discriminator and profile label or absent declaration; and each diagnostic's at path and registered operand values. Answer context carries no operation-source bytes under (`rule:evidence:wire-finding-inputs-and-context`). Fixed input role labels and the variable/ prefix, class discriminants, field keys, container framing, registered diagnostic reason-token spellings and outcome spellings are layout constants, not additional held roles. An established resolved claims-uniqueness Boolean and a variable binding's inline/blob/reproducible choice are held choices, not outcome spellings. Their measures and those of all other held roles follow (`def:execution:question-report-field-measures`); references do not inline the material they identify, and distinct prescribed roles remain distinct when their values agree. An inline variable value retains its actual evidence rather than the material named by a reference; its presence does not authorize an encoder-selected measurement representation. This roster exhaustively assigns held field roles; an inline variable value's extent follows (`def:execution:question-report-field-measures`) like the other roles, from its retained evidence under (`dec:evidence:records-variable-evidence`) independently of encoding choices (`inv:execution:accounting-depends-only-on-the-accounted-question`).

**Table (9. Separate check reports)** · `tab:transport:wire-finding-evidence-table` The table gives each finding class's required evidence and limited result under (`rule:evidence:wire-finding-inputs-and-context`).

|Class|Required evidence and limited result|
|-----|------------------------------------|
|`0` bytes|`expected` is the name being tested; the location identifies actual retained bytes. For missing material the location points to the requesting binding instead. Interpretation follows (`dec:composition:mechanisms-candidate-outcomes`).|
|`1` schema|`response` and `sdl`; locate the response's schema binding. Compare the named published SDL with that binding, including a separately supplied expected schema designation if that is part of the check. A namespace label is not proof of ownership.|
|`2` validity|`response`, `operation` and `sdl`, with operation identity matching `answer-context`; named variables and necessary `contract` inputs are identified individually. Check GraphQL validity with the selected operation and supplied variables, without execution. Locate the root of the examined response for every outcome under (`dec:graphql:rules-answer-finding-locations`).|
|`3` order|The same response, operation, schema and `answer-context` as class `2`, including variable and runtime-type evidence needed for field collection. Interpretation and validity pairing follow (`dec:evidence:records-order-finding`). Locate the root of the examined response for every outcome, including partial coverage, under (`dec:graphql:rules-answer-finding-locations`).|
|`4` value|`sdl`, `query` and `contract`; locate one SDL-defined-type value and bind the selected type through its SDL contract application. Report constraint failure independently of GraphQL validity. Built-in scalars and introspection types do not acquire CDDL queries here.|
|`5` contract|`query` and `contract`; locate the fetched contract when one was examined, and otherwise the query binding. Key `0` checks the requested name and key `1` checks both head namespace and three-part version. Missing material leaves key `1` not checked.|
|`6` reference|`expected` is the requested name as checking data; locate the candidate's retained bytes when a candidate was examined, and otherwise that occurrence. Interpretation follows (`dec:composition:mechanisms-candidate-outcomes`) and (`dec:composition:mechanisms-cohorts`).|
|`7` profile|`expected` is the reproducible name whose profile is tested; `contract` identifies the covering type contract when needed. Locate actual retained bytes, or the requesting name or query binding for established absence, whose profile conclusion is unavailable. A byte match can coexist with `does not conform`. An unsupported tested profile is carried as `algorithm not supported`, expressing local unavailability; `unavailable` carries other established inability to judge. A child's declared-form proposition uses class 7 exactly when its reproducible name's profile is the child's own declared deterministic profile; every other child's declared-form proposition uses class 13.|
|`8` metadata|`query` and `contract` are deterministic references; the latter is the requested contract even when absent. Locate the examined contract root, or the requesting query binding for established absence, where both components are `unavailable`. Key `0` compares namespace and key `1` the complete three-part version: each is `match`, `mismatch` or `unavailable` for established equality, inequality or inability to compare. The query supplies the expected components. No aggregate disposition is derived here, and no name agreement or class-5 kind, edition, form or head-syntax pass is asserted.|
|`9` body membership|Used `contract` inputs and `root-contract`, which uses the deterministic branch and equals one of those contract entries; `root` is the exact selected CDDL rule name within that contract. Locate the complete actual inserted child at its selected contract root, not its first failed member or the enclosing SDL field. `conforms`, `does not conform` and `unavailable` carry established membership, nonmembership or inability to judge. A root without this named-rule binding, or required interpretation not identifiable losslessly by these inputs, is unrepresentable. Applicable descriptor diagnostics follow (`rule:evidence:wire-descriptor-witness-operands`) and (`rule:evidence:records-conformance-evidence-order`), without widening their registration scope.|
|`11` framing|`expected` is the selected blocked reading's complete name as check data; `origin` is a blob reference to the retained source containing the checked bytes. Locate the checked material's root under (`rule:evidence:wire-location-path-checking`). The half-open `range` in origin has start no greater than end, is backed, and contains exactly the bytes named by the location; for a whole standalone source it is zero to its extent. The sole outcome `malformed` is the established framing failure replacing the selected reading under (`rule:composition:mechanisms-name-reading`), not an unavailable or successful framing judgment. The range is evidence, not the occurrence or a diagnostic fault offset.|
|`12` inventory|Mandatory blob `context` identifies the examined record; include blob `sdl` and `operation` when used to recognize answer-level insertions, and used contracts and named variables under the roster rule. Locate the actual completeness declaration occurrence in the embedded bundle. Context supplies the declaration and the three carriage places of (`rule:evidence:records-inventory-carriage`), not a copied roster. `consistent` means established consistency of the finite assertion; `inconsistent` an established contradiction; `unavailable` means consistency cannot be established and no contradiction establishes inconsistency. Missing interpretation leaves insertion carriage unestablished, not absent. This is one declaration proposition, not target verification, admission or transitive completeness.|
|`13` declared form|Locate the actual inserted-child encoding root, through containing material when unnamed. Bind its own retained `declared-form`, located without repair under (`rule:documents:wire-declaration-dispatch`), not the position's declaration. Used contracts identify required covering typing; class 13 has no `expected` input. The shared `form` value identifies faithful or the exact deterministic profile; null denotes no established declaration, not faithful. `conforms`, `does not conform` and `unavailable` carry the established declared-form judgments. Settled declaration-prerequisite failures give unavailable under (`dec:graphql:scalar-forms-document-checks`), the only outcome a null `declared-form` takes; unestablished boundaries and unfinished work follow (`rule:evidence:records-absent-subjects`). An established declaration outside `form` is refused, not repaired or replaced by null.|

**Rule (Wire finding associations and consistency)** · `rule:evidence:wire-finding-associations-and-consistency` A named variable role is `variable/` followed by its GraphQL variable name. Value/CDDL rows carry the SDL type name, query and contract references for (`dec:evidence:records-conformance-subject`). Identity-bearing input fields use (`rule:composition:wire-identity-reference-positions`).

**Caveat (Finding representability)** · `cav:evidence:wire-finding-representability` These rows carry the named subjects, contexts and coordinates they describe. A diagnostic supplies only the witness operands admitted by (`rule:evidence:wire-diagnostic-representation`); it does not supply additional runtime-type evidence, custom conversion support or source provenance by explanatory text. A finding depending on such a binding is exportable only when its required evidence can be identified without loss by the selected row and named inputs; otherwise representability follows (`dec:operation:export`). The record form is not enlarged to manufacture that evidence. A route contract-check finding is exported as class 5 only when its kind, edition, form and head-syntax statuses are PASS and its namespace and version statuses are each PASS, FAIL or NOT_EVALUATED. It maps to match when both pass, to mismatch when either fails, and to not checked otherwise. Any other combination is not representable by class 5 and is refused rather than collapsed. A selected proposition for which no class in (`rule:evidence:wire-finding-classes-and-outcomes`) carries that meaning has its row refused under (`dec:operation:export`), and the export carries the other representable rows; no class is repurposed to carry it. In particular, class 5 carries combined name and head agreement, not the metadata-only proposition selected under (`tab:evidence:records-selection-propositions`), which class 8 carries without asserting class 5's prerequisite passes; no aggregate finding is formed to fill class 5. The rows present state only their own claims about their identified subjects and evidence; they do not establish that every selected proposition is represented or that an absent proposition passed. The report contains no omission marker or complete selection roster from which a reader could distinguish an unselected proposition, unfinished work and a finding whose encoding was refused. An empty report therefore establishes no successful judgment, and received rows remain claims until their evidence is checked (`dec:evidence:records-findings-export`). The typed-admission mapping and omission marker remain open under (`open:evidence:wire-selection-report-coverage`).

**Open Question (Selection report coverage)** · `open:evidence:wire-selection-report-coverage` The general typed-admission proposition and the explicit candidate-membership proposition of (`tab:evidence:records-selection-propositions`) have no report class; the first's mapping depends on the scope and definition-identity decisions of (`open:documents:admission-definition-carrier`), and the second's is undecided. A common row identity remains undecided, as does a marker by which a reader of exported bytes can identify that a selected proposition was omitted at a designated occurrence without learning its outcome. The mapping and marker must identify the proposition and occurrence without substituting a different judgment or implying an outcome from absence. Under (`cav:evidence:wire-finding-representability`) and (`dec:evidence:records-findings-export`), an unrepresentable row is refused, the refusal is retained in the export's own result beside the finding's coordinate, without modifying the examined snapshot, and the other representable rows are exported; the exported bytes do not promise complete selection coverage. Edition `[0,0,0]` uses the repertoire of (`def:evidence:wire-check-report-form`) as the revision in use defines it, including classes 8, 9, 11, 12 and 13, under (`inv:compatibility:each-library-identifier-keeps-one-meaning`); no report edition other than `[0,0,0]` is fixed until the typed-admission mapping and the omission marker are decided.

## 10. Insertion and reference · `sec:transport:wire-insertion-and-reference`

**Definition (Wire insertion and reference form)** · `def:composition:wire-insertion-and-reference-form` The `.leaf` carrier distinguishes insertion from reference using a tag separate from tag 24's byte-carriage role (`rule:graphql:insertion-reference-discriminator`). The grammar uses provisional numbers 53441 (0xd0c1) and 53442 (0xd0c2) for insertion and reference respectively under (`rule:graphql:insertion-reference-discriminator`). They carry no public meaning. A provisional number is taken only from values the registry shows unassigned on the day it is read; (`obs:composition:wire-leaf-tag-registry`) records that reading for both. Registration replaces or confirms them; final interchange depends on (`open:composition:wire-leaf-registration`). The scalar's contract chooses the admitted alternatives and parameters.

**Listing (10. Insertion and reference)** · `listing:transport:wire-document-leaf-cddl` The CDDL block gives the insertion, reference and document-leaf layouts under (`def:composition:wire-insertion-and-reference-form`).

```cddl
inserted<A, K, D> = #6.53441(
    [0, value: D]
  / [1, digest: ref<A, K>, bytes: #6.24(bstr .cbor D)]
)
referenced<A, K, D> = #6.53442(ref<A, K>)
document-leaf<A, K, D> = inserted<A, K, D> / referenced<A, K, D>
```

**Rule (Wire leaf carriage and position checks)** · `rule:composition:wire-leaf-carriage-and-position-checks` Insertion choice `0` is an unnamed document value in ordinary nesting, with no tag 24 or invented name. Choice `1` carries a typed reference, the digest alone, beside the exact encoded child bytes in tag 24. The child declares its own form; a canonical parent never changes those bytes. A reference tag's entire content is the digest, with no algorithm, name kind, expected document kind, namespace or fetch URL alongside it. The position's scalar CDDL declares the naming procedure, name kind and expected child meaning through `A`, `K` and `D`, and admits insertion, reference or both. Tag checking at a document-scalar position does not make generic tags valid at other GraphQL positions, and inputs containing these tags travel through CBOR variables. See (`dec:composition:naming-children`), (`dec:composition:foundation-reference-type-provider`), (`def:composition:foundation-subject-identity`).

**Observation (Leaf tag registry)** · `obs:composition:wire-leaf-tag-registry` On 2026-12-17 the IANA CBOR tags registry, last updated 2026-12-11, showed the first-come-first-served values 51998–55002 unassigned, among them 53441 and 53442. [CBOR tags registry](https://www.iana.org/assignments/cbor-tags/).

## 11. Base blob document · `sec:transport:wire-blob-document`

**Definition (Wire blob document form)** · `def:documents:wire-blob-document-form` **Label, kind and namespace:** `io.github.siedelweber.pntransport.blob` (`.blob`); **edition:** `[0,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:cddl-structural-checking`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`), (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:blob-document`). The blob document always means bytes of unknown type. Consumers with their own meaning use their own kinds; otherwise they use section 12's media document when the type is known and this blob document when it is not. The blob kind has no media-type declaration, optional or otherwise, and does not imply `application/octet-stream`. See (`dec:documents:admission-file-body`).

**Listing (11. Base blob document)** · `listing:transport:wire-blob-document-cddl` The CDDL block gives the blob document layout under (`def:documents:wire-blob-document-form`).

```cddl
blob-id = "io.github.siedelweber.pntransport.blob"
blob-document = document<blob-id, blob-id, v0, builtin-deterministic, bstr>
```

**Rule (Wire blob kind dispatch)** · `rule:documents:wire-blob-kind-dispatch` The entry type is `blob-document`. It uses exactly section 2's five fields: the library's namespace, edition, kind and deterministic-profile declaration, followed by the exact file bytes as the byte-string body at key `4`. No key `5` is admitted for this kind. Its shape is already admitted by `standalone`; its kind-specific check requires `.det`, its own edition and a byte-string body. (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`). (`rule:documents:blob-document`).

**Rule (Wire blob exact body carriage)** · `rule:documents:wire-blob-exact-body-carriage` The body's bytes are unchanged, including an empty file, non-text bytes, line endings and any external binary grammar. They are not parsed, normalized, transcoded or placed under tag 24 merely because they happen to encode CBOR. Deterministic encoding fixes the surrounding declarations, map and byte-string head; it does not canonicalize the file. If the named blob document is inserted elsewhere, tag 24 carries the entire encoded CBOR document, preserving its own name and form. (`inv:representation:reproducible-spelling-preserves-the-admitted-typed-value`), (`inv:composition:encapsulation-preserves-the-named-child`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:composition:compose-documents-without-dissolving-their-boundaries`). (`rule:documents:blob-document`), (`dec:transport:insertion-and-reference`).

**Rule (Wire blob document naming)** · `rule:documents:wire-blob-document-naming` An exact-byte reproducible naming reading of a blob document covers the complete deterministic document: namespace, edition, kind, profile declaration and byte-string body. It is a stable reference to the file together with its declaration as bytes of unknown type. A blob name is instead a name kind over bytes alone and promises no reproduction from a value: it can name the raw file bytes, or any other chosen bytes, including the complete encoded document. A blob name over the raw file is not the blob document's reproducible name; changing declarations changes the document's named bytes even when the file is unchanged. The CDDL document remains its own specific kind of this exact-byte-body pattern, with its own contract checks; it is not replaced by a blob or media document. Complete-byte coverage in this paragraph describes the exact-byte naming reading; other declared naming readings are permitted. Name-check meaning follows (`rule:composition:mechanisms-name-reading`).

## 12. Media document · `sec:transport:wire-media-document`

**Definition (Wire media document form)** · `def:documents:wire-media-document-form` **Label, kind and namespace:** `io.github.siedelweber.pntransport.media` (`.media`); **edition:** `[0,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:cddl-structural-checking`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`), (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:media-document`). The media document holds exact file bytes with a required, explicitly supplied RFC 6838 media type. Consumers with their own meaning use their own kinds; anything else whose type is known uses this kind. The type is neither optional nor inferred. An explicit `application/octet-stream` declaration belongs here; it is not the blob kind's unknown-type declaration. See (`dec:documents:admission-file-body`).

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

**Rule (Wire media kind dispatch)** · `rule:documents:wire-media-kind-dispatch` The entry type is `media-document`. CDDL unwrapping reuses section 2's five fields without nesting another map: key `4` is still the exact file bytes as a byte string, and required key `5` is the media-type declaration. The choice extension admits this six-entry kind wherever `standalone` is used; it does not admit key `5` for the blob kind or any other kind. Because the base `standalone` choice also matches a five-entry map that declares the media kind, kind dispatch applies `media-document` to that kind and refuses a missing key `5`; membership in `standalone` alone does not. The media kind always declares `.det` and its own edition. [CDDL unwrapping](https://www.rfc-editor.org/rfc/rfc8610.html#section-3.7). (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:documents:declaration-roles-do-not-collapse-into-one-another`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`). (`rule:documents:media-document`).

**Rule (Wire media type checking)** · `rule:documents:wire-media-type-checking` The declaration is a nonempty text carrier for the media type required by (`rule:documents:media-document`); its precise grammar and supported roster are governed by (`open:documents:admission-media-evidence`). CDDL constrains the string carrier and does not settle those semantic checks. Retain the supplied string exactly, without case folding, parameter reordering or a substituted alias. A missing declaration, an empty string and null are all rejected. The declaration states what the producer calls the file; it does not prove that the bytes satisfy that media type. [RFC 6838 naming](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.2) and [parameters](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.3).

**Rule (Wire media body and naming)** · `rule:documents:wire-media-body-and-naming` The body preserves the file's exact bytes, without parsing, normalization, transcoding or content-based type inference. Under an exact-byte naming reading, a reproducible name covers the complete deterministic document, including the required media type and the body. Changing the declaration changes the named document bytes even when the file is unchanged. A raw-file blob name covers only the file bytes and is not this reproducible document name. Named insertion uses tag 24 around the entire encoded media document, not around the arbitrary file bytes alone. Complete-byte coverage in this paragraph describes the exact-byte naming reading; other declared naming readings are permitted. Name-check meaning follows (`rule:composition:mechanisms-name-reading`).

## Scalar source and qualification · `sec:transport:wire-scalar-source-and-qualification`

**Definition (Bytes contract source)** · `def:graphql:wire-bytes-contract` The opt-in Bytes scalar has namespace `io.github.siedelweber.pntransport.bytes` and version `[0,0,0]`. Its exact source is the four LF-terminated lines below, without a BOM. Publish it as a `cddl-document`, name that complete deterministic document, and place the resulting digest in its `cddl-query`; the scalar carrier contains the complete deterministic query. This supplies the explicit byte-string meaning required by (`rule:graphql:opt-in-scalar-contracts`), without converting text or tagged values into byte strings. See (`def:graphql:scalar-forms-rich-meaning`), (`dec:graphql:scalar-forms-publication`).

**Listing (Bytes source)** · `listing:graphql:wire-bytes-source` The first rule is the value entry under (`def:graphql:wire-bytes-contract`).

```cddl
; @pn-envelope 0
; @pn-namespace "io.github.siedelweber.pntransport.bytes"
; @pn-version 0 0 0
Bytes = bstr
```

**Example (Bytes document and query bytes)** · `ex:graphql:wire-bytes-document-query` The following layout octets are computed from (`def:graphql:wire-bytes-contract`), (`def:documents:wire-cddl-document-form`) and (`def:documents:wire-cddl-query-form`) by concatenating UTF-8 source bytes with definite CBOR heads, ascending integer map keys, zero version triples and fixed identifier strings; this is a computed layout example, not independently checked fixture evidence. The source has 108 source octets, the complete contract document has 241 octets, and the query has 221 octets. No leaf tag occurs in either item.

**Listing (Bytes document and query octets)** · `listing:graphql:wire-bytes-document-query-octets` The layout octets of (`ex:graphql:wire-bytes-document-query`) in hexadecimal: the complete contract document first, then the query prefix.

```text
Contract document (all octets shown):
a5 00 78 26 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65
72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 01 83 00 00 00 02
78 26 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e
70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 03 82 01 78 25 69 6f 2e
67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74 72 61
6e 73 70 6f 72 74 2e 64 65 74 04 58 6c 3b 20 40 70 6e 2d 65 6e 76 65 6c
6f 70 65 20 30 0a 3b 20 40 70 6e 2d 6e 61 6d 65 73 70 61 63 65 20 22 69
6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e 74
72 61 6e 73 70 6f 72 74 2e 62 79 74 65 73 22 0a 3b 20 40 70 6e 2d 76 65
72 73 69 6f 6e 20 30 20 30 20 30 0a 42 79 74 65 73 20 3d 20 62 73 74 72
0a

Query prefix (all layout octets shown):
a5 00 78 2b 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65
72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 71 75 65 72 79 01
83 00 00 00 02 78 2b 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77
65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 63 64 64 6c 71 75 65
72 79 03 82 01 78 25 69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77
65 62 65 72 2e 70 6e 74 72 61 6e 73 70 6f 72 74 2e 64 65 74 04 83 78 27
69 6f 2e 67 69 74 68 75 62 2e 73 69 65 64 65 6c 77 65 62 65 72 2e 70 6e
74 72 61 6e 73 70 6f 72 74 2e 62 79 74 65 73 83 00 00 00 58 20
Then: contract_digest, exactly 32 octets; no suffix octets.
```

**Caveat (Bytes query digest field)** · `cav:graphql:wire-bytes-query-digest` The query's `contract_digest` field is the first 32 output bytes of unkeyed BLAKE3 over the complete contract document of (`listing:graphql:wire-bytes-document-query-octets`); no digest value is printed or assumed here. The `58 20` ending the query prefix is that field's byte-string head; the field is the digest-only library CDDL reference, not a standalone name tuple. Generating the digest, decoding both items independently and linking the carrier remain obligations of (`verif:transport:wire-form-controls`).

**Definition (BigInt contract source)** · `def:graphql:wire-bigint-contract` The opt-in BigInt scalar has namespace `io.github.siedelweber.pntransport.bigint` and version `[0,0,0]`. Its exact source is the four LF-terminated lines below, without a BOM. Publish and carry it through the same complete document/query construction as (`def:graphql:wire-bytes-contract`). Its tagged integer category follows (`rule:cbor:tags-and-typed-big-integers`); deterministic spelling is an additional check under the covering profile, not a restriction imposed on faithful scalar carriage (`rule:cbor:declared-reproducibility`). See (`def:graphql:scalar-forms-rich-meaning`), (`dec:graphql:scalar-forms-rich-spelling`).

**Listing (BigInt source)** · `listing:graphql:wire-bigint-source` The first rule is the value entry under (`def:graphql:wire-bigint-contract`).

```cddl
; @pn-envelope 0
; @pn-namespace "io.github.siedelweber.pntransport.bigint"
; @pn-version 0 0 0
BigInt = #6.2(bstr) / #6.3(bstr)
```

**Definition (Decimal contract source)** · `def:graphql:wire-decimal-contract` The opt-in Decimal scalar has namespace `io.github.siedelweber.pntransport.decimal` and version `[0,0,0]`. Its exact source is the four LF-terminated lines below, without a BOM; publication uses (`def:graphql:wire-bytes-contract`). Preserve tag 4 and its exact exponent/coefficient pair under (`def:cbor:native-values-exact-numbers`) and (`dec:cbor:native-values-tag-spelling`). Under a covering deterministic profile, the coefficient's integer union follows (`rule:cbor:numeric-unions`) and its tagged alternatives follow (`rule:cbor:tags-and-typed-big-integers`); no binary float or rescaled pair substitutes for the admitted value. See (`def:graphql:scalar-forms-rich-meaning`), (`dec:graphql:scalar-forms-rich-spelling`).

**Listing (Decimal source)** · `listing:graphql:wire-decimal-source` The first rule is the value entry under (`def:graphql:wire-decimal-contract`).

```cddl
; @pn-envelope 0
; @pn-namespace "io.github.siedelweber.pntransport.decimal"
; @pn-version 0 0 0
Decimal = #6.4([exponent: int, coefficient: int / #6.2(bstr) / #6.3(bstr)])
```

**Definition (Document scalar source recipes)** · `def:graphql:wire-document-scalar-contracts` The opt-in InsertedDocument, DocumentReference and Document roles required by (`rule:graphql:opt-in-scalar-contracts`) use namespaces formed from the allocated suffixes below and version `[0,0,0]`. Form each exact source from the three LF-terminated head lines of (`def:graphql:wire-bytes-contract`), replacing its namespace with the full selected namespace, then the role's literal entry line of (`tab:graphql:wire-document-scalar-entries`) and the lines of (`listing:graphql:wire-document-scalar-tail`), each line terminated by one LF with no BOM, blank separator or trailing space. Publication uses the same complete CDDL document and query chain. The roles specialize (`def:composition:wire-insertion-and-reference-form`) to library blob references and the standalone document domain; In `referenced`, `D` declares the expected followed meaning; it adds no bytes to the reference and does not evaluate its target. Admission and kind-specific semantics remain (`rule:documents:wire-declaration-dispatch`) and (`rule:documents:wire-media-kind-dispatch`). Public source publication waits on (`open:composition:wire-leaf-registration`). See (`def:graphql:scalar-forms-document-roles`), (`dec:graphql:scalar-forms-document-checks`).

**Table (Document scalar entry lines)** · `tab:graphql:wire-document-scalar-entries` Each role's suffix and literal entry line under (`def:graphql:wire-document-scalar-contracts`).

|Role|Suffix|Entry line|
|----|------|----------|
|InsertedDocument|`.inserted`|`InsertedDocument = inserted<blake-id, 0, standalone>`|
|DocumentReference|`.referenced`|`DocumentReference = referenced<blake-id, 0, standalone>`|
|Document|`.documentleaf`|`Document = inserted<blake-id, 0, standalone> / referenced<blake-id, 0, standalone>`|

**Listing (Document scalar source tail)** · `listing:graphql:wire-document-scalar-tail` These literal lines specialize the wire forms; the digest width follows (`rule:composition:wire-library-reference-types`).

```cddl
inserted<A, K, D> = #6.53441([0, value: D] / [1, digest: ref<A, K>, bytes: #6.24(bstr .cbor D)])
referenced<A, K, D> = #6.53442(ref<A, K>)
ref<A, K> = bstr .size 32
blake-id = "io.github.siedelweber.pntransport.blake332"
standalone = document<label, label, version, form, any> / media-document
document<K, N, E, F, Body> = {0: N, 1: E, 2: K, 3: F, 4: Body}
media-core = document<media-id, media-id, v0, builtin-deterministic, bstr>
media-document = { ~media-core, 5: tstr .ne "" }
label = tstr .regexp "[a-z0-9]([a-z0-9-]*[a-z0-9])?(\\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+"
version = [major: uint, minor: uint, patch: uint]
v0 = [0, 0, 0]
form = 0 / [1, profile: label]
builtin-deterministic = [1, det-id]
media-id = "io.github.siedelweber.pntransport.media"
det-id = "io.github.siedelweber.pntransport.det"
```

**Decision (Wire operation questions)** · `dec:transport:wire-question-selection` Carrier uses select the Contract/document-definition preparation, Construct artifact, Read artifact, Schema graph/checking/service binding, Capture, Findings/export and Delivery rows of (`tab:execution:question-inclusion`), with questions defined by (`tab:execution:question-catalogue`) and complete purposes by (`tab:operation:entries`). Independently requested position binding selects Q9. These purpose selections describe accounted questions. Independently requested held-value operations require facility classification, complete bounds and fitting signatures under (`def:execution:plain-held-value-operations`), (`rule:execution:plain-value-extent`) and (`open:cbor:held-value-operations`); possession does not exempt interpretation, naming, following or delivery. See (`open:cbor:foundation-held-value-qualification`), (`open:execution:question-schema-declarations`).

**Open Question (Leaf tag registration)** · `open:composition:wire-leaf-registration` The publication owner must obtain the recorded grant and public registration required by (`rule:graphql:insertion-reference-discriminator`), then bind the assigned insertion/reference tags into the leaf grammar and byte vectors. Stable publication and interoperable leaf contracts wait for that assignment. Registration replaces or confirms the provisional values of (`def:composition:wire-insertion-and-reference-form`). A replaced insertion value changes every source containing it: the twenty-two route contracts of (`tab:graphql:retrieval-identifiers`) and the three document scalar contracts of (`def:graphql:wire-document-scalar-contracts`). A replaced reference value changes the three document scalar contracts. Each changed source changes its contract name and every served SDL carrying it; a confirmed value changes nothing. No name computed before registration is stable. See (`obs:composition:wire-leaf-tag-registry`).

**Caveat (Media declaration qualification)** · `cav:documents:wire-media-declaration-qualification` The required field and exact retention are fixed here; the precise grammar, supported media roster and parser qualification belong to (`open:documents:admission-media-evidence`). This carrier does not establish completed media-declaration validation before that qualification.

**Verification (Wire form controls)** · `verif:transport:wire-form-controls` Generate and independently decode positive byte vectors for every entry type and all alternatives, including complete CDDL documents, queries and actual digest-linked SDL carriers. Retain independently reviewed expected bytes, preimages, identifiers, editions and refusal neighbours under (`cav:testing:independent-oracle`); an encoder's own output is not its oracle. Check exact source and named-child retention; distinguish structural acceptance from name, profile, head-agreement and historical findings. Exercise duplicate metadata, unknown editions, wrong digest widths, incompatible query heads, noncanonical deterministic encodings, altered tag-24 payloads, ambiguous paths, unsupported report coordinates, absent and null variables, empty reports and contradictory inventory modes. Check response root-null versus absent data, one-based error locations, aliases and order separately from validity. Check media declarations and unknown-type blob refusal of media fields. These are qualification obligations, not passing results (`crit:practice:finished-set`), (`rule:practice:completion-record`). A fixture chain of the standard route counts toward the carrier controls wherever it contains the carrier under test; a carrier the route does not exercise needs a vector of its own (`verif:graphql:retrieval-controls`). Qualify capture spelling under (`rule:evidence:wire-capture-spelling`) with independently derived bytes for supplied variable order, interleaved raw-source and encoded-member complete-name keys, required and deferred subsets, multiple supplied encodings associated with one name, and a false supplied name claim retained as evidence. Exercise mode 0 with nothing deferred, a present and an absent retained operation source, an ineligible earlier occurrence passed over beside a failing first eligible occurrence kept, a chosen encoded occurrence that is not one item, including one whose only fault is a text string that is not valid UTF-8 (`rule:evidence:records-capture-carriage`), retained long and indefinite encodings, repeated response insertions, native map order and floating bits, and definite-extent refusal. Neighbours with name-sorted variables, members keyed by their bare references, a long capture-owned head or mode 1 with an empty deferred list differ from prescribed capture production and are admitted on reception without a finding. Exercise every alternative of classes 8, 9, 11, 12 and 13 and their refusal neighbours: mixed metadata component outcomes without class-5 prerequisite claims; a deterministic-only root-contract binding and an unrepresentable unnamed root; framing origin ranges, missing own-blob bindings and oversized bounds; record inventory contradictions at each carriage place and unavailable insertion evidence; blob-named deterministic children, unnamed and faithful children, matching and differing name/declaration profiles, and settled missing-declaration prerequisites. Include a class-8 absence location with a compared component, a class-13 null declaration with an outcome other than `unavailable`, a class-13 `expected` input, a `root-contract` equal to no `contract` input and a class-11 `source` role in place of `origin`. Check class-7 absence at the requesting binding, ambiguous and repeated-material locations, and required registered descriptor operands. Compare held field extents under (`def:execution:question-report-field-measures`) independently of representability and encoded heads; no class-number ordering replaces finding coordinates.

**Verification (Descriptor witness vectors)** · `verif:evidence:wire-descriptor-witness-vectors` Generate report rows from fixed contract source and material, with expected operands derived independently of any exporter (`cav:testing:independent-oracle`): a false `eq` inside `each`; a `false` constant with no input path; a false `or`, `not` and `iff`, each its own decisive predicate; a check inside a check; a descriptor reached through an alias, so that use and definition intervals differ, and one written inline, so that they coincide; a parenthesized operand and a labelled array element; each relation token, with `set` equal failing in each direction and `zip-equal` failing by count and by value; and a sort failure at a tuple-valued member. Refusal vectors cover a witness at one of two entries sharing one encoded key and one at equivalent keys. Check that `present` false, a relation over map keys and an absent projection carry no diagnostic (`rule:evidence:wire-descriptor-witness-operands`). No vector is asserted as passing here.

**Caveat (Example evidence)** · `cav:transport:wire-example-evidence` All CDDL layouts and the SDL signature are specified by hand; they are normative descriptions, not generated instance vectors. The Bytes source is hand-derived; inventory examples belong to (`ex:composition:mechanisms-inventory-modes`). The computed layout octets in (`ex:graphql:wire-bytes-document-query`) have no generated digest or independent fixture check; no complete independently checked byte-and-digest vector is claimed here. The generation and independent checking in (`verif:transport:wire-form-controls`) must establish those concrete cases before they serve as implementation evidence.
