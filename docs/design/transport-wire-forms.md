# Wire forms for pn-transport · `spec:transport:wire-forms`

## Scope and reading contract · `sec:transport:wire-scope-and-reading-contract`

**Document (Wire scope)** · `guide:transport:wire-scope` This record specifies twelve library forms, their layouts, identifiers and initial editions under [the vision](../concept/transport-vision.md), [the principles](../concept/transport-principles.md), [the invariants](../concept/transport-invariants.md) and the [layer rules](../../adr/README.md), including the blob and media documents. The layouts are specified here; their hand-derived byte examples await implementation verification and establish no implementation conformance. The initial operation set is fixed by (`dec:transport:initial-operations`): queries, mutations and consumer-enabled introspection are initial, subscriptions deferred. Allowance units, charges, defaults and exhaustion encoding belong to the separate accounting specification.

**Rule (Wire CDDL reading contract)** · `rule:documents:wire-cddl-reading-contract` The CDDL blocks share one scope and use RFC 8610 notation. Each section names its entry type; when publishing a contract for that form, place its entry rule first rather than treating the support definitions' display order as a contract root. CDDL describes structure; the accompanying constraints specify identifier dispatch, retained-byte checks, deterministic spelling, GraphQL semantics and agreement between separately encoded facts. A CDDL match alone establishes none of those additional findings. A byte string controlled by `.cbor` contains exactly one encoded CBOR item, not a sequence; inspecting it for a separately requested check never permits rewriting its bytes. [CDDL controls](https://www.rfc-editor.org/rfc/rfc8610.html#section-3.8.4).

**Definition (Wire identifiers and editions)** · `def:documents:wire-identifiers-and-editions` The library root is `io.github.siedelweber.pntransport`. Each suffix in this table is one label appended to that root, including the preceding dot. These are form identifiers, not repository statement labels. Initial standalone library document editions are `[1, 0, 0]`; the three components are format coordinates, not a promise of patch or minor compatibility. A change of meaning takes a new identifier or edition under (`rule:compatibility:one-meaning-per-identifier`).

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
|`.response`|Faithful GraphQL response reading form used here|
|`.durable`|Durable record kind and namespace|
|`.variables`|Inline/by-name variable-binding layout|
|`.bundle`|Bundle layout and standalone bundle kind and namespace|
|`.completeness`|Finite material-inventory declaration|
|`.report`|Separate-findings report kind and namespace|
|`.leaf`|Insertion/reference discriminator and carriage|
|`.blob`|Base blob document kind and namespace|
|`.media`|Media document kind and namespace|

**Definition (Wire identifier syntax and occurrence)** · `def:documents:wire-identifier-syntax-and-occurrence` In the CDDL, `label` is a nonempty ASCII reverse-domain identifier, with at least two dot-separated nonempty labels; each label contains lowercase letters, digits or hyphens, with neither a leading nor trailing hyphen. Consumer labels are rooted in domains they control. This syntax does not prove control or prevent misuse. The single-label suffix allocation above is confined to the library's root. Where a layout carries an identifier it carries the full string: the root as the extensions key, `.blake332` as an algorithm, `.det` as a profile, and `.cddl`, `.cddlquery`, `.durable`, `.bundle`, `.report`, `.blob` and `.media` as kind and namespace. The `.contract` directive appears in SDL under the spelling section 5 gives, and the other suffixes identify layouts without occurring in bytes. No abbreviation table or implied algorithm is part of the encoding.

**Listing (Scope and reading contract)** · `listing:transport:wire-shared-cddl` The CDDL block gives the shared identifier, version and form definitions under (`def:documents:wire-identifier-syntax-and-occurrence`).

```cddl
label = tstr .regexp "[a-z0-9]([a-z0-9-]*[a-z0-9])?(\\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+"
version = [major: uint, minor: uint, patch: uint]
v1 = [1, 0, 0]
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
U = 78 29 R 2e 64 75 72 61 62 6c 65          ; root.durable: 41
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

**Definition (Wire name form)** · `def:composition:wire-name-form` **Label:** `.name`; **form:** faithful as a component, deterministic under an enclosing declared profile; **serves:** (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:minimal-hashing-contract`), (`rule:composition:hash-test-vectors`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:name-only-reference`), (`rule:compatibility:one-meaning-per-identifier`). An array keeps three roles visibly separate without a fixed digest-width field or a second expected-document-kind declaration. The name kind is integer `0` for a blob, or `[1, profile-identifier]` for reproducibility. The latter is a promise to check, not proof that the supplied bytes conform to the profile.

**Listing (1. Self-describing names)** · `listing:transport:wire-name-cddl` The CDDL block gives the name layouts under (`def:composition:wire-name-form`).

```cddl
name-kind = 0 / [1, profile: label]
name = [algorithm: label, kind: name-kind, digest: bstr]
blob-name = [algorithm: label, 0, digest: bstr]
reproducible-name = [algorithm: label, [1, profile: label], digest: bstr]
cddl-name = [algorithm: label, [1, det-id], digest: bstr]
```

**Rule (Wire name dispatch and checking)** · `rule:composition:wire-name-dispatch-and-checking` Dispatch the algorithm identifier before checking its required digest length. `.blake332` means ordinary unkeyed BLAKE3 over exactly the named bytes, with a 32-byte output; neither keyed nor derive-key mode is this identifier. No domain separator, envelope prefix, hex conversion or normalization is added to the hash input. Other algorithm identifiers belong to the supplying consumer's namespace and declare their own fixed lengths and vectors. Unsupported algorithms or profiles produce “algorithm not supported”; a familiar width is never a fallback. Digest length disagreement under a known identifier is malformed input, not a hash mismatch. Byte matching and profile conformance remain separate findings. Two names with equal digests and different algorithms or name kinds are not interchangeable promises.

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

**Rule (Wire declaration dispatch)** · `rule:documents:wire-declaration-dispatch` Kind selects a document contract; namespace identifies its publication family; edition selects the family contract's version; form selects the byte-spelling contract. None stands in for another. For the standard kinds below, kind and namespace intentionally have the same literal value, but remain separate fields; no consumer-kind equality is implied. Their outer edition is independent of the contract version inside CDDL text. A new interpretation of keys cannot reuse this layout's identity. A reader first locates the declared form without repairing the map and then checks that form over the original entire item, including declarations. Apparent sorting is not a declaration.

**Caveat (Wire component and native scope)** · `cav:documents:wire-component-and-native-scope` Names, bindings and other components used at declared positions are not additional standalone documents and need no recursive envelope. If published independently as a document, a component uses this framing with a declared kind and body contract. Raw SDL and operation source are the expressly bound text blobs of the basis, not CBOR standalone documents. Other externally defined native bytes likewise require a declaring CBOR document or schema position; sections 11–12 supply the generic document kinds for unknown and known types respectively.

**Example (Wire standalone example)** · `ex:documents:wire-standalone-example` **Hand-derived hex:** this 40-byte standalone example uses the illustrative kind and namespace `org.example.x`, edition `[1,0,0]`, faithful form `0` and integer body `0`. `a5` gives five pairs; the two occurrences of `X` occupy 14 bytes each. Its convenient key order does not make it deterministic.

**Listing (2. Standalone declarations)** · `listing:transport:wire-standalone-example-hex` The text block gives the complete standalone example under (`ex:documents:wire-standalone-example`).

```text
a5 00 X 01 83 01 00 00 02 X 03 00 04 00
```

## 3. CDDL document · `sec:transport:wire-cddl-document`

**Definition (Wire CDDL document form)** · `def:documents:wire-cddl-document-form` **Label, kind and namespace:** `.cddl`; **edition:** `[1,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:cddl-structural-checking`), (`rule:cbor:runtime-descriptions`), (`rule:documents:two-deterministic-contract-kinds`), (`rule:documents:exact-cddl-text-body`), (`rule:documents:contract-head-directives`), (`rule:graphql:required-type-contracts`), (`rule:graphql:layout-and-type-meaning`), (`rule:graphql:contract-retrieval-agreement`). The body is a byte string of exact UTF-8 CDDL source. Its reproducible name covers the complete outer document, not a printer's output or the text body alone. Textual differences remain byte differences.

**Listing (3. CDDL document)** · `listing:transport:wire-cddl-document-cddl` The CDDL block gives the CDDL document layout under (`def:documents:wire-cddl-document-form`).

```cddl
cddl-id = "io.github.siedelweber.pntransport.cddl"
cddl-document = document<cddl-id, cddl-id, v1, builtin-deterministic, bstr>
```

**Rule (Wire CDDL head reading)** · `rule:documents:wire-cddl-head-reading` The head comment directives provide the contract namespace and three-part version. Require exactly one `; @pn-envelope 1`, one `; @pn-namespace "…"` and one `; @pn-version M m p` before the first CDDL rule, in that order. Accept ordinary intervening comments and blank lines; require decimal unsigned version components with no leading zero except `0`, and a namespace satisfying `label`. LF and CRLF line endings are accepted and retained. Reject duplicates, missing directives, malformed reserved directives and any later occurrence of these reserved directives. Other ordinary CDDL comments remain text; this does not import the existing assigned-theory instance-rule machinery. The marker identifies this directive vocabulary, not another envelope inserted around the source. The first CDDL rule is the contract's entry type; it must describe a value, with other rules providing its dependencies. Attaching the query to an SDL type does not rename that entry rule or select another production. These parsing choices provide one unambiguous reading without normalizing accepted text.

**Example (Wire CDDL document example)** · `ex:documents:wire-cddl-document-example` **Hand-derived hex:** `S` below contains four LF-terminated lines, of 17, 32, 20 and 9 bytes: 78 bytes in total, so its body head is `58 4e`. The contract is `org.example.x`, version `[1,0,0]`, with CDDL `x = uint`. The complete `CD` example is 211 bytes. Its own namespace and edition belong to the library document; the contract's namespace and version occur only in `S`.

**Listing (3. CDDL document)** · `listing:transport:wire-cddl-document-example-hex` The text block gives the example contract source and its complete document under (`ex:documents:wire-cddl-document-example`).

```text
S = 3b 20 40 70 6e 2d 65 6e 76 65 6c 6f 70 65 20 31 0a
    3b 20 40 70 6e 2d 6e 61 6d 65 73 70 61 63 65 20 22
    6f 72 67 2e 65 78 61 6d 70 6c 65 2e 78 22 0a
    3b 20 40 70 6e 2d 76 65 72 73 69 6f 6e 20 31 20 30 20 30 0a
    78 20 3d 20 75 69 6e 74 0a
CD = a5 00 C 01 83 01 00 00 02 C 03 82 01 P 04 58 4e S
```

## 4. CDDL query document · `sec:transport:wire-cddl-query-document`

**Definition (Wire CDDL query form)** · `def:documents:wire-cddl-query-form` **Label, kind and namespace:** `.cddlquery`; **edition:** `[1,0,0]`; **form:** `.det`; **serves:** (`rule:documents:two-deterministic-contract-kinds`), (`rule:documents:cddl-query-contents`), (`rule:graphql:required-type-contracts`), (`rule:graphql:scalar-contract-carrier`), (`rule:graphql:non-scalar-contract-carrier`), (`rule:graphql:contract-discovery`), (`rule:graphql:common-by-name-route`), (`rule:graphql:contract-retrieval-agreement`). The body is `[contract-namespace, contract-version, cddl-document-name]`. It contains no SDL type name. A query document requests an exact document and supplies metadata to check after retrieval; it does not mean “latest version” or authorize a namespace search.

**Listing (4. CDDL query document)** · `listing:transport:wire-cddl-query-cddl` The CDDL block gives the CDDL query document layout under (`def:documents:wire-cddl-query-form`).

```cddl
cddlquery-id = "io.github.siedelweber.pntransport.cddlquery"
query-body = [namespace: label, version: version, document: cddl-name]
cddl-query = document<cddlquery-id, cddlquery-id, v1, builtin-deterministic, query-body>
```

**Rule (Wire query agreement checks)** · `rule:documents:wire-query-agreement-checks` The name's profile is `.det`, matching the required form of this edition of the CDDL document. The selected algorithm remains consumer-selectable. Parse a name's generic structure and dispatch its identifiers before imposing the kind-specific profile constraint: an unknown algorithm or profile retains “algorithm not supported”, while a known but inappropriate profile fails the query contract. Check the returned exact bytes against that name before handing them on, check the CDDL document's own kind, edition and deterministic form, then compare its head directives with the query body. Keep byte matching, profile conformance and directive agreement distinguishable. A matching name with mismatched namespace or version is not a matching contract.

**Example (Wire CDDL query example)** · `ex:documents:wire-cddl-query-example` **Hand-derived hex:** `CQ` below is the complete 280-byte query example: the declaration through key `4` occupies 141 bytes, and the body occupies `1 + 14 + 4 + 120 = 139`. Its name `NC` is a synthetic reference, not a claim that `CD` hashes to zero. A test may check its shape and metadata without pretending the name check succeeds.

**Listing (4. CDDL query document)** · `listing:transport:wire-cddl-query-example-hex` The text block gives the complete query document example under (`ex:documents:wire-cddl-query-example`).

```text
CQ = a5 00 Q 01 83 01 00 00 02 Q 03 82 01 P 04
     83 X 83 01 00 00 NC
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

**Example (Wire contract carrier example)** · `ex:graphql:wire-contract-carrier-example` **Hand-derived carrier example:** use the complete `CQ` hex from section 4 as the decoded bytes. The URL is the 29 ASCII prefix bytes below followed by standard Base64 of those exact 280 bytes. The Base64 suffix has `4 × ceil(280 / 3) = 376` ASCII bytes and ends in `==`; the URL has 405 bytes. The first three query bytes are `a5 00 78`, whose six-bit indices are `41,16,1,56`, giving `pQB4`. The last byte is `00`, giving `AA==`. The complete hand-derived Base64 text follows in four-character groups for inspection; concatenate the groups without spaces or newlines. In SDL place the complete prefixed URL in the `url` argument for a scalar or the `query` argument for an object, using an ordinary quoted GraphQL string; no escaping is needed for this alphabet. This carrier uses the synthetic contract name in `CQ`, so it is not evidence of successful contract retrieval.

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-carrier-octets` The text block gives the complete carrier URL octets under (`ex:graphql:wire-contract-carrier-example`).

```text
64 61 74 61 3a 61 70 70 6c 69 63 61 74 69 6f 6e
2f 63 62 6f 72 3b 62 61 73 65 36 34 2c
; followed by these complete 376 suffix octets, grouped in Base64 quanta:
70 51 42 34  4b 32 6c 76  4c 6d 64 70  64 47 68 31
59 69 35 7a  61 57 56 6b  5a 57 78 33  5a 57 4a 6c
63 69 35 77  62 6e 52 79  59 57 35 7a  63 47 39 79
64 43 35 6a  5a 47 52 73  63 58 56 6c  63 6e 6b 42
67 77 45 41  41 41 4a 34  4b 32 6c 76  4c 6d 64 70
64 47 68 31  59 69 35 7a  61 57 56 6b  5a 57 78 33
5a 57 4a 6c  63 69 35 77  62 6e 52 79  59 57 35 7a
63 47 39 79  64 43 35 6a  5a 47 52 73  63 58 56 6c
63 6e 6b 44  67 67 46 34  4a 57 6c 76  4c 6d 64 70
64 47 68 31  59 69 35 7a  61 57 56 6b  5a 57 78 33
5a 57 4a 6c  63 69 35 77  62 6e 52 79  59 57 35 7a
63 47 39 79  64 43 35 6b  5a 58 51 45  67 32 31 76
63 6d 63 75  5a 58 68 68  62 58 42 73  5a 53 35 34
67 77 45 41  41 49 4e 34  4b 6d 6c 76  4c 6d 64 70
64 47 68 31  59 69 35 7a  61 57 56 6b  5a 57 78 33
5a 57 4a 6c  63 69 35 77  62 6e 52 79  59 57 35 7a
63 47 39 79  64 43 35 69  62 47 46 72  5a 54 4d 7a
4d 6f 49 42  65 43 56 70  62 79 35 6e  61 58 52 6f
64 57 49 75  63 32 6c 6c  5a 47 56 73  64 32 56 69
5a 58 49 75  63 47 35 30  63 6d 46 75  63 33 42 76
63 6e 51 75  5a 47 56 30  57 43 41 41
41 41 41 41  41 41 41 41  41 41 41 41  41 41 41 41  41 41 41 41
41 41 41 41  41 41 41 41  41 41 41 41  41 41 41 41  41 41 41 41
41 41 3d 3d
```

**Listing (5. SDL contract carriers)** · `listing:transport:wire-contract-carrier-base64` The text block gives the carrier's Base64 text in four-character groups under (`ex:graphql:wire-contract-carrier-example`).

```text
pQB4 K2lv Lmdp dGh1 Yi5z aWVk ZWx3 ZWJl ci5w bnRy YW5z cG9y
dC5j ZGRs cXVl cnkB gwEA AAJ4 K2lv Lmdp dGh1 Yi5z aWVk ZWx3
ZWJl ci5w bnRy YW5z cG9y dC5j ZGRs cXVl cnkD ggF4 JWlv Lmdp
dGh1 Yi5z aWVk ZWx3 ZWJl ci5w bnRy YW5z cG9y dC5k ZXQE g21v
cmcu ZXhh bXBs ZS54 gwEA AIN4 Kmlv Lmdp dGh1 Yi5z aWVk ZWx3
ZWJl ci5w bnRy YW5z cG9y dC5i bGFr ZTMz MoIB eCVp by5n aXRo
dWIu c2ll ZGVs d2Vi ZXIu cG50 cmFu c3Bv cnQu ZGV0 WCAA
AAAA AAAA AAAA AAAA AAAA AAAA AAAA AAAA AAAA AAAA AA==
```

## 6. Schema binding and library extensions · `sec:transport:wire-schema-binding-and-library-extensions`

**Definition (Wire schema and response forms)** · `def:graphql:wire-schema-and-response-forms` **Label:** `.schema`; **form:** faithful inside the faithful `.response` form; **serves:** (`rule:graphql:built-in-and-introspection-meaning`), (`rule:graphql:input-coercion`), (`rule:graphql:graphql-map-keys`), (`rule:graphql:null-and-undefined`), (`rule:graphql:declared-tag-boundaries`), (`rule:graphql:graphql-error-distinctions`), (`rule:graphql:published-sdl-authority`), (`rule:graphql:collected-response-order`), (`rule:graphql:order-apart-from-validity`), (`rule:graphql:schema-binding-in-extensions`), (`rule:graphql:separate-answer-findings`). The schema binding is `[namespace, edition-label, sdl-blob-name]`. Its edition is nonempty consumer text, not the library document edition and not an encoding profile. A schema label is an intended meaning designation; the blob name pins exact published SDL, including its type-contract carriers. No engine printer may replace those source bytes.

**Listing (6. Schema binding and library extensions)** · `listing:transport:wire-schema-and-response-cddl` The CDDL block gives the schema binding, library extensions and response layouts under (`def:graphql:wire-schema-and-response-forms`).

```cddl
schema-binding = [namespace: label, edition: tstr .ne "", sdl: blob-name]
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

**Rule (Wire response faithful reading)** · `rule:graphql:wire-response-faithful-reading` Form `.response` itself declares faithful handling; adding another top-level form field would violate the response shape. Durable framing and the reader's response contract carry that reading context. Its maps retain collected order; sorting for naming is forbidden. Schema-binding array order fixes positions without giving CBOR map order semantic meaning.

**Example (Wire schema and response example)** · `ex:graphql:wire-schema-and-response-example` **Hand-derived hex:** `SB` binds illustrative schema `org.example.x`, edition text `"1"`, and `NS`, occupying 97 bytes. `RE` is a complete 159-byte structural response with empty `data` and the binding in `extensions`. This is a layout example, not a claim that an empty answer satisfies a particular operation or that the synthetic SDL name checks.

**Listing (6. Schema binding and library extensions)** · `listing:transport:wire-schema-and-response-example-hex` The text block gives the schema binding and response examples under (`ex:graphql:wire-schema-and-response-example`).

```text
SB = 83 X 61 31 NS
RE = a2
     64 64 61 74 61 a0                         ; "data": {}
     6a 65 78 74 65 6e 73 69 6f 6e 73         ; "extensions"
     a1 78 21 R                               ; { root:
     a1 66 73 63 68 65 6d 61 SB               ; { "schema": SB } }
```

## 7. Durable record and variable bindings · `sec:transport:wire-durable-record-and-variable-bindings`

**Definition (Wire durable and variable forms)** · `def:evidence:wire-durable-and-variable-forms` **Labels:** `.durable` and `.variables`; **durable kind and namespace:** `.durable`; **edition:** `[1,0,0]`; **form:** faithful by default, optionally `.det` for the outer record where its typed values are covered; **serves:** (`rule:composition:retained-byte-name-checking`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:graphql:schema-binding-in-extensions`), (`rule:graphql:optional-durable-record`), (`rule:graphql:named-operation-text`), (`rule:graphql:variable-bindings`), (`rule:graphql:response-blob-identity`), (`rule:graphql:no-response-canonicalization-contract`), (`rule:graphql:external-authenticity`). The response is always a blob-named tag-24 child. Deterministic outer framing does not create a reproducible response name. The operation has an explicit selected name or null for the anonymous operation, a mandatory source blob name, and optional retained raw UTF-8 source bytes. Null is not a substitute for omitting a required operation selection in a multi-operation source.

**Listing (7. Durable record and variable bindings)** · `listing:transport:wire-durable-and-variable-cddl` The CDDL block gives the durable record and variable-binding layouts under (`def:evidence:wire-durable-and-variable-forms`).

```cddl
durable-id = "io.github.siedelweber.pntransport.durable"
record-form = 0 / builtin-deterministic
named-cbor = [name: name, bytes: #6.24(bstr .cbor any)]
named-response = [name: blob-name, bytes: #6.24(bstr .cbor response)]
operation-binding = {
  0: tstr / null,       ; selected GraphQL operation name
  1: blob-name,         ; identity of exact source bytes
  ? 2: bstr            ; optional exact UTF-8 source, not CBOR text framing
}
variable-binding = [0, value: any] / [1, value-name: name]
variable-bindings = { * tstr => variable-binding }
durable-body = {
  0: named-response,
  1: operation-binding,
  2: variable-bindings,
  3: bundle-body
}
durable-record = document<durable-id, durable-id, v1, record-form, durable-body>
```

**Rule (Wire variable binding checks)** · `rule:evidence:wire-variable-binding-checks` The variables map records supplied input values before coercion and default insertion, keyed by GraphQL variable name without `$`. A missing key means omitted; `[0, null]` means explicitly supplied null. Each supplied variable independently chooses inline or by-name, permitting mixed bindings. A named variable identifies the bytes of exactly one CBOR value interpreted under that variable's schema and operation context, not an invented standalone variable schema. If its bytes are carried in the bundle they use tag 24. A reproducible variable name requires its covering profile and type contract; a blob variable name promises only retained bytes. Ordinary inline values are unnamed nesting. Naming does not hide guessable values from candidate testing.

**Rule (Wire source retention and retrieval)** · `rule:evidence:wire-source-retention-and-retrieval` The optional operation source is raw UTF-8 because its name covers source text, not a CBOR string head. It therefore uses a byte string, not tag 24: tag 24 asserts an encoded CBOR item. The same applies to raw published SDL supplied by a bundle. This is distinct from an inserted named CBOR document or the named response. Retain and hash the exact bytes before source parsing; a reprinted source is another blob. Missing source is fetched through the single by-name route; no URL or alternate retrieval protocol is added here. [Encoded CBOR in tag 24](https://www.rfc-editor.org/rfc/rfc8949.html#section-3.4.5.1).

**Caveat (Wire durable evidence limits)** · `cav:evidence:wire-durable-evidence-limits` There is no signature, timestamp, producer-authentication flag or overall evidence status in the record. A consumer signature can surround its own named tag-24 carriage of the record. Nor does an empty evidence bundle mean the record is fully checked; the explicit inventory in section 8 states its limited material claim.

**Example (Wire durable and variable example)** · `ex:evidence:wire-durable-and-variable-example` **Hand-derived hex:** `VB` illustrates one explicit-null variable and one named variable; `61 78` and `61 79` are `x` and `y`, and `82 00 f6` keeps null distinct from omission. It is not the variables map used in `DR`, which has no supplied variables. `OP` binds the anonymous source `{__typename}`: 12 UTF-8 bytes under head `4c`. Its digest `NO` is synthetic. `DR` is the complete faithful record expression; `d8 18 58 9f RE` carries the 159 response bytes without decoding or re-encoding them. `DB` is the exact bundle expression defined in section 8, not a fetch.

**Listing (7. Durable record and variable bindings)** · `listing:transport:wire-durable-and-variable-example-hex` The text block gives the variable, operation and durable record examples under (`ex:evidence:wire-durable-and-variable-example`).

```text
VB = a2 61 78 82 00 f6 61 79 82 01 NO
OP = a3 00 f6 01 NO 02 4c 7b 5f 5f 74 79 70 65 6e 61 6d 65 7d
DR = a5 00 U 01 83 01 00 00 02 U 03 00 04
     a4 00 82 NR d8 18 58 9f RE
        01 OP
        02 a0
        03 DB
```

## 8. Bundles and completeness · `sec:transport:wire-bundles-and-completeness`

**Definition (Wire bundle and completeness forms)** · `def:composition:wire-bundle-and-completeness-forms` **Labels:** `.bundle` and `.completeness`; **standalone bundle kind and namespace:** `.bundle`; **edition:** `[1,0,0]`; **form:** faithful by default, optionally `.det` over its own framing; **serves:** (`rule:composition:retained-byte-name-checking`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:composition:name-only-reference`), (`rule:composition:explicit-following`), (`rule:composition:reference-outcomes`), (`rule:composition:completeness-and-bundles`), (`rule:composition:composition-boundary`), (`rule:graphql:optional-durable-record`), (`rule:graphql:named-operation-text`), (`rule:graphql:variable-bindings`), (`rule:graphql:separate-answer-findings`), (`rule:graphql:external-authenticity`), (`rule:graphql:limited-evidence-claims`). A bundle carries a finite explicit inventory and a list of members. It supplies bytes, not storage policy or an implicit traversal request. Durable records embed its body as an unnamed component; a separately named bundle uses the standalone wrapper below.

**Listing (8. Bundles and completeness)** · `listing:transport:wire-bundle-cddl` The CDDL block gives the bundle and completeness layouts under (`def:composition:wire-bundle-and-completeness-forms`).

```cddl
bundle-id = "io.github.siedelweber.pntransport.bundle"
completeness = {
  0: 0 / 1,           ; 0: present for this inventory; 1: later retrieval needed
  1: [* name],        ; required material in this declared finite scope
  2: [* name]         ; subset declared to need later retrieval
}
bundle-member =
    [0, name: name, bytes: #6.24(bstr .cbor any)]
  / [1, name: blob-name, source: bstr]
bundle-body = {
  0: completeness,
  1: [* bundle-member]
}
bundle-document = document<bundle-id, bundle-id, v1, record-form, bundle-body>
```

**Rule (Wire bundle member carriage)** · `rule:composition:wire-bundle-member-carriage` Member discriminator `0` carries a named CBOR item; `1` carries raw UTF-8 SDL or operation source. That second choice is for the explicitly text-bound sources, not an admission of arbitrary native binary documents. Its role is selected by the binding requesting the name, so it adds no second expected-document-kind claim to a reference. A byte-string source has no tag 24 because it is not an encoded CBOR item. A named CBOR member always does, including a named variable value or another bundle. All members retain their own name and reading form.

**Rule (Wire inventory consistency)** · `rule:composition:wire-inventory-consistency` The inventory is a claim about the listed finite scope, not a claim to have discovered or checked every transitive reference in a graph. No duplicate names are permitted within either inventory list or the member list; compare all algorithm/kind/profile/digest fields, not just digest bytes. The deferred list is a subset of the required list. Mode `0` requires an empty deferred list; mode `1` requires at least one deferred name. Each required name outside the deferred list is claimed present in a bundle member or an explicitly named inline binding in the containing record. Members outside the inventory may accompany it as additional material, but their presence asserts no check result. A producer cannot list a name as both present and deferred in the same scope.

**Rule (Wire durable inventory coverage)** · `rule:composition:wire-durable-inventory-coverage` For a durable record the inventory at least includes its named dependencies: schema SDL, operation source, named variables, and references at declared positions found in the carried response. The inline response itself is carried directly rather than deferred. Further contract and child-reference dependencies can extend the inventory as explicit inspection proceeds; until that work establishes closure, “present” means only present for the declared scope, never transitively complete evidence. Checking inventory coverage and inspecting a carried item do not fetch further names. Missing bytes, mismatches and unsupported identifiers receive their own findings; they do not get repaired by altering the producer's completeness declaration. Bytes that are present have not thereby been checked.

**Example (Wire bundle and inventory examples)** · `ex:composition:wire-bundle-and-inventory-examples` **Hand-derived hex:** `EC` says that the declared scope is one SDL name, `NS`, and it requires later retrieval. `EB` supplies no members. `a3` carries the three completeness fields, `81` each one-name list, and `80` an empty member array. For comparison, `a3 00 00 01 80 02 80` declares present material for an empty inventory only. `BD` is a complete standalone faithful bundle. `DB` is the durable example's bundle body: its inventory lists both `NS` and `NO`, but only `NS` is deferred because the operation bytes are inline in `OP`. `BM` demonstrates a named CBOR member carrying the response; `BS` demonstrates raw source carriage. The synthetic names in these examples are not positive hash findings.

**Listing (8. Bundles and completeness)** · `listing:transport:wire-bundle-example-hex` The text block gives the inventory, bundle and member examples under (`ex:composition:wire-bundle-and-inventory-examples`).

```text
EC = a3 00 01 01 81 NS 02 81 NS
EB = a2 00 EC 01 80
BD = a5 00 B 01 83 01 00 00 02 B 03 00 04 EB
DB = a2 00 a3 00 01 01 82 NS NO 02 81 NS 01 80
BM = 83 00 NR d8 18 58 9f RE
BS = 83 01 NO 4c 7b 5f 5f 74 79 70 65 6e 61 6d 65 7d
```

## 9. Separate check reports · `sec:transport:wire-separate-check-reports`

**Definition (Wire check report form)** · `def:evidence:wire-check-report-form` **Label, kind and namespace:** `.report`; **edition:** `[1,0,0]`; **form:** faithful by default, optionally `.det` over report framing; **serves:** (`rule:cbor:cddl-structural-checking`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:reference-outcomes`), (`rule:graphql:contract-retrieval-agreement`), (`rule:graphql:engine-independent-answer-checking`), (`rule:graphql:order-apart-from-validity`), (`rule:graphql:separate-answer-findings`), (`rule:graphql:external-authenticity`), (`rule:graphql:limited-evidence-claims`). A report body is an ordered array of findings. It has no aggregate status and no implication from absence. An empty array records no findings. A report interrupted during checking may retain completed findings but is not a complete-answer claim; the distinct exhaustion carrier is deliberately left to accounting, not encoded as another reference outcome.

**Listing (9. Separate check reports)** · `listing:transport:wire-check-report-cddl` The CDDL block gives the check report and finding layouts under (`def:evidence:wire-check-report-form`).

```cddl
report-id = "io.github.siedelweber.pntransport.report"
path-step = [0, index: uint] / [1, key: bstr .cbor any] / [2] / [3]
location = [source: blob-name, path: [* path-step]]
input = [role: tstr, identity: name]
inputs = [* input]
diagnostic = [at: [* path-step], constraint: tstr, detail: tstr]
diagnostics = [* diagnostic]
answer-context = [operation: operation-binding, variables: variable-bindings]
byte-result = "match" / "hash mismatch" / "missing" / "algorithm not supported"
reference-result = "verified" / "missing" / "hash mismatch" / "algorithm not supported"
finding =
    [0, location, inputs, byte-result, ? diagnostics]
  / [1, location, inputs, ("match" / "mismatch" / "unavailable"), ? diagnostics]
  / [2, location, inputs, answer-context, ("valid" / "invalid" / "unavailable"), ? diagnostics]
  / [3, location, inputs, answer-context, ("in collected order" / "not in collected order" / "unavailable"), ? diagnostics]
  / [4, location, inputs, sdl-type: tstr, ("conforms" / "does not conform" / "unavailable"), ? diagnostics]
  / [5, location, inputs, {0: byte-result, 1: ("match" / "mismatch" / "not checked")}, ? diagnostics]
  / [6, location, inputs, reference-result, ? diagnostics]
  / [7, location, inputs, ("conforms" / "does not conform" / "algorithm not supported" / "unavailable"), ? diagnostics]
check-report = document<report-id, report-id, v1, record-form, [* finding]>
```

**Rule (Wire finding classes and outcomes)** · `rule:evidence:wire-finding-classes-and-outcomes` Class `0` is bytes versus name, `1` schema binding versus fetched SDL, `2` GraphQL validity, `3` collected order, `4` an SDL-defined-type value versus its CDDL contract, `5` fetched contract versus query document, `6` one reference, and `7` profile conformance. The last class keeps (`rule:composition:reproducible-name-checking`)'s byte-match/profile distinction expressible. A class-5 result separates key `0`'s name check from key `1`'s namespace/version agreement; a successful digest does not fill the latter. It uses `not checked` when material or prerequisites prevented directive checking. Reference class `6` has exactly the four decided outcomes; no `unavailable`, `not checked` or exhaustion fifth outcome is added to it.

**Rule (Wire location path checking)** · `rule:evidence:wire-location-path-checking` Locations identify retained material by its actual blob name and a path into that material. Path step `0` selects an array index; `1` selects a map key whose exact encoded CBOR bytes are retained in the byte string; `2` enters a tag's content; `3` enters the single encoded item inside a tag-24 byte string. Empty path selects the root. Walking such a path never resolves a reference. Diagnostics specify a failed constraint and position without claiming consumer domain truth. If malformed bytes cannot support a structural path, use the root and state the byte offset in the diagnostic detail. Map-key comparison follows the enclosing contract, not pointer identity or a host hash-table's order.

**Rule (Wire finding inputs and context)** · `rule:evidence:wire-finding-inputs-and-context` Every finding lists its named inputs by role and exact name; classes `2` and `3` also carry the selected operation and variable bindings in `answer-context`. This permits checking a transient answer without requiring consumer-chosen durable mode. If checking a durable record, also identify it with role `context` and require these bindings to agree with its retained bindings; they do not amend that record. The following role requirements are semantic checks in addition to CDDL. An input may be referenced without being bundled, but a successful finding claims that the checker actually used the required bytes. Roles are local to the finding and occur at most once except `contract`, which may repeat for distinct contracts. A malformed, unsupported or absent input is not replaced by a current schema or a rerun of resolvers. No report field certifies authenticity or that the reported checks themselves were honestly performed.

**Table (9. Separate check reports)** · `tab:transport:wire-finding-evidence-table` The table gives each finding class's required evidence and limited result under (`rule:evidence:wire-finding-inputs-and-context`).

|Class|Required evidence and limited result|
|-----|------------------------------------|
|`0` bytes|`expected` is the name being tested; the location identifies actual retained bytes. For missing material the location points to the requesting binding instead. A match does not assert deterministic conformance.|
|`1` schema|`response` and `sdl`; locate the response's schema binding. Compare the named published SDL with that binding, including a separately supplied expected schema designation if that is part of the check. A namespace label is not proof of ownership.|
|`2` validity|`response`, `operation` and `sdl`, with operation identity matching `answer-context`; named variables and necessary `contract` inputs are identified individually. Check GraphQL validity with the selected operation and supplied variables, without execution.|
|`3` order|The same response, operation, schema and `answer-context` as class `2`, including variable and runtime-type evidence needed for field collection. Emit a positive or negative order finding only for an otherwise valid answer; pair it with the validity finding for those same inputs to display “valid, in collected order” or “valid, not in collected order”. Lack of evidence yields `unavailable`, not a guessed order.|
|`4` value|`sdl`, `query` and `contract`; locate one SDL-defined-type value and bind the selected type through its SDL contract application. Report constraint failure independently of GraphQL validity. Built-in scalars and introspection types do not acquire CDDL queries here.|
|`5` contract|`query` and `contract`; locate the query binding or fetched contract. Key `0` checks the requested name and key `1` checks both head namespace and three-part version. Missing material leaves key `1` not checked.|
|`6` reference|`reference` is the requested name; locate that occurrence in its containing bytes. `verified` means the returned bytes matched that name, not that further references, profile conformance, position-contract conformance or domain truth were checked.|
|`7` profile|`expected` is the reproducible name whose profile is tested; `contract` identifies the covering type contract when needed. Locate actual retained bytes. A byte match can coexist with `does not conform`.|

**Rule (Wire finding associations and consistency)** · `rule:evidence:wire-finding-associations-and-consistency` For named variables in classes `2` and `3`, use role `variable/` followed by the GraphQL variable name and require the name to match that variable's `answer-context` binding; this carries the association without replacing the name's digest. Inline variables are carried in `answer-context`, preserving omission and null. Class `4`'s required `sdl-type` names the SDL-defined type; its `query` input and named SDL fix the association rather than a mutable type-name registry. The type name belongs to the finding, not the CDDL query document. Multiple findings may cover different positions, types or input sets; do not emit conflicting final outcomes for the same class, location, type, inputs and answer context. Unsupported algorithms/profiles retain the specified outcome rather than being disguised as validity failure. An absent prerequisite may prevent a finding; absence never means success.

**Example (Wire check report example)** · `ex:evidence:wire-check-report-example` **Hand-derived hex:** `FR` reports the missing SDL reference `NS` in retained response `NR`. Its four path steps select `extensions`, the library root key, `schema`, and array index `2`. The encoded text keys occupy 11, 35 and 7 bytes, hence byte-string heads `4b`, `58 23` and `47`. The input role text `reference` has nine octets (`69`), and `67` introduces the seven-octet result `missing`. `CR` is a complete faithful report, whose body has one finding and no overall status. This illustrates a limited claim about a synthetic fixture, not an executed check.

**Listing (9. Separate check reports)** · `listing:transport:wire-check-report-example-hex` The text block gives the finding and report examples under (`ex:evidence:wire-check-report-example`).

```text
FR = 84 06 82 NR 84
     82 01 4b 6a 65 78 74 65 6e 73 69 6f 6e 73
     82 01 58 23 78 21 R
     82 01 47 66 73 63 68 65 6d 61
     82 00 02
     81 82 69 72 65 66 65 72 65 6e 63 65 NS
     67 6d 69 73 73 69 6e 67
CR = a5 00 T 01 83 01 00 00 02 T 03 00 04 81 FR
```

## 10. Insertion and reference · `sec:transport:wire-insertion-and-reference`

**Definition (Wire insertion and reference form)** · `def:composition:wire-insertion-and-reference-form` **Label:** `.leaf`; **form:** faithful as a scalar component, with independent child forms and deterministic outer spelling where declared; **serves:** (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:composition:name-only-reference`), (`rule:composition:explicit-following`), (`rule:graphql:declared-tag-boundaries`), (`rule:graphql:document-leaf-positions`), (`rule:graphql:insertion-reference-discriminator`), (`rule:graphql:document-inputs`). Use two provisional tags: `60000` for insertion and `60001` for reference. These numbers are local design placeholders, not assertions that IANA has assigned or reserved them or that another protocol cannot use them. Registration is a later public act requiring the owner's grant before stable; collision or allocation elsewhere requires replacing the provisional number before publication. The two tags make the branch explicit without using tag 24 to mean “reference” or “insert”.

**Listing (10. Insertion and reference)** · `listing:transport:wire-document-leaf-cddl` The CDDL block gives the insertion, reference and document-leaf layouts under (`def:composition:wire-insertion-and-reference-form`).

```cddl
inserted = #6.60000(
    [0, value: standalone]
  / [1, name: name, bytes: #6.24(bstr .cbor standalone)]
)
referenced = #6.60001(name)
document-leaf = inserted / referenced
```

**Rule (Wire leaf carriage and position checks)** · `rule:composition:wire-leaf-carriage-and-position-checks` Insertion choice `0` is an unnamed document value in ordinary nesting, with no tag 24 or invented name. Choice `1` carries a name and exact encoded child bytes in tag 24. The child declares its own form; a canonical parent never changes those bytes. A reference tag's entire content is the self-describing name, with no expected document kind, namespace or fetch URL alongside it. The position's scalar CDDL supplies the expected kind and admits insertion, reference or both. A consumer contract can narrow `standalone` to its actual document kind. Tag checking at a document-scalar position does not make generic tags valid at other GraphQL positions, and inputs containing these tags travel through CBOR variables.

**Example (Wire insertion and reference examples)** · `ex:composition:wire-insertion-and-reference-examples` **Hand-derived hex:** decimal `60000` is `ea60`, so its preferred CBOR tag head is `d9 ea 60`; `60001` is `d9 ea 61`. `LI` inserts the 211-byte canonical `CD` example under the synthetic name `NC`: `58 d3` declares exactly 211 payload bytes. `LR` refers to that name only. The caller still has to request a name check, whose success is not asserted by this fixture. `LU` is an unnamed insertion of section 2's illustrative faithful document; it uses ordinary nesting and no tag 24.

**Listing (10. Insertion and reference)** · `listing:transport:wire-document-leaf-example-hex` The text block gives the insertion and reference examples under (`ex:composition:wire-insertion-and-reference-examples`).

```text
LI = d9 ea 60 83 01 NC d8 18 58 d3 CD
LR = d9 ea 61 NC
LU = d9 ea 60 82 00 a5 00 X 01 83 01 00 00 02 X 03 00 04 00
```

## 11. Base blob document · `sec:transport:wire-blob-document`

**Definition (Wire blob document form)** · `def:documents:wire-blob-document-form` **Label, kind and namespace:** `io.github.siedelweber.pntransport.blob` (`.blob`); **edition:** `[1,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:cddl-structural-checking`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`), (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:blob-document`). The blob document always means bytes of unknown type. Consumers with their own meaning use their own kinds; otherwise they use section 12's media document when the type is known and this blob document when it is not. The blob kind has no media-type declaration, optional or otherwise, and does not imply `application/octet-stream`.

**Listing (11. Base blob document)** · `listing:transport:wire-blob-document-cddl` The CDDL block gives the blob document layout under (`def:documents:wire-blob-document-form`).

```cddl
blob-id = "io.github.siedelweber.pntransport.blob"
blob-document = document<blob-id, blob-id, v1, builtin-deterministic, bstr>
```

**Rule (Wire blob kind dispatch)** · `rule:documents:wire-blob-kind-dispatch` The entry type is `blob-document`. It uses exactly section 2's five fields: the library's namespace, edition, kind and deterministic-profile declaration, followed by the exact file bytes as the byte-string body at key `4`. No key `5` is admitted for this kind. Its shape is already admitted by `standalone`; its kind-specific check requires `.det`, its own edition and a byte-string body.

**Rule (Wire blob exact body carriage)** · `rule:documents:wire-blob-exact-body-carriage` The body's bytes are unchanged, including an empty file, non-text bytes, line endings and any external binary grammar. They are not parsed, normalized, transcoded or placed under tag 24 merely because they happen to encode CBOR. Deterministic encoding fixes the surrounding declarations, map and byte-string head; it does not canonicalize the file. If the named blob document is inserted elsewhere, tag 24 carries the entire encoded CBOR document, preserving its own name and form.

**Rule (Wire blob document naming)** · `rule:documents:wire-blob-document-naming` A blob document's reproducible name covers the complete deterministic document: namespace, edition, kind, profile declaration and byte-string body. It is a stable reference to the file together with its declaration as bytes of unknown type. A blob name is instead a name kind over bytes alone and promises no reproduction from a value: it can name the raw file bytes, or any other chosen bytes, including the complete encoded document. A blob name over the raw file is not the blob document's reproducible name; changing declarations changes the document's named bytes even when the file is unchanged. The CDDL document remains its own specific kind of this exact-byte-body pattern, with its own contract checks; it is not replaced by a blob or media document.

**Example (Wire blob document example)** · `ex:documents:wire-blob-document-example` **Hand-derived hex:** `BL` is the complete CBOR text string for `.blob`: the 33-byte root `R` plus the five-byte suffix `.blob` gives 38 text bytes, hence `78 26`. `BP` uses `a5` for five entries, edition `[1,0,0]`, form `[1,P]`, and body `42 68 69` for the file bytes `hi`. It has 134 bytes: 131 through key `4`, then the three-byte body encoding. Even though these bytes are readable as text, the blob document declares their type unknown. `R` and `P` expand to the complete hand-derived hex constants above.

**Listing (11. Base blob document)** · `listing:transport:wire-blob-document-example-hex` The text block gives the complete blob document example under (`ex:documents:wire-blob-document-example`).

```text
BL = 78 26 R 2e 62 6c 6f 62
BP = a5 00 BL 01 83 01 00 00 02 BL 03 82 01 P 04 42 68 69
```

## 12. Media document · `sec:transport:wire-media-document`

**Definition (Wire media document form)** · `def:documents:wire-media-document-form` **Label, kind and namespace:** `io.github.siedelweber.pntransport.media` (`.media`); **edition:** `[1,0,0]`; **form:** `.det`; **serves:** (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:cddl-structural-checking`), (`rule:documents:standalone-declarations`), (`rule:documents:namespace-allocation`), (`rule:documents:self-describing-cbor-names`), (`rule:documents:distinct-declaration-roles`), (`rule:composition:retained-byte-name-checking`), (`rule:composition:reproducible-name-checking`), (`rule:composition:unsupported-identifiers`), (`rule:composition:named-child-carriage`), (`rule:composition:independent-child-forms`), (`rule:compatibility:one-meaning-per-identifier`), (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:media-document`). The media document holds exact file bytes with a required, explicitly supplied RFC 6838 media type. Consumers with their own meaning use their own kinds; anything else whose type is known uses this kind. The type is neither optional nor inferred. An explicit `application/octet-stream` declaration belongs here; it is not the blob kind's unknown-type declaration.

**Listing (12. Media document)** · `listing:transport:wire-media-document-cddl` The CDDL block gives the media document layout under (`def:documents:wire-media-document-form`).

```cddl
media-id = "io.github.siedelweber.pntransport.media"
media-type = tstr .ne ""
media-core = document<media-id, media-id, v1, builtin-deterministic, bstr>
media-document = {
  ~media-core,
  5: media-type
}
standalone /= media-document
```

**Rule (Wire media kind dispatch)** · `rule:documents:wire-media-kind-dispatch` The entry type is `media-document`. CDDL unwrapping reuses section 2's five fields without nesting another map: key `4` is still the exact file bytes as a byte string, and required key `5` is the media-type declaration. The choice extension admits this six-entry kind wherever `standalone` is used; it does not admit key `5` for the blob kind or any other kind. Because the base `standalone` choice also matches a five-entry map that declares the media kind, kind dispatch applies `media-document` to that kind and refuses a missing key `5`; membership in `standalone` alone does not. The media kind always declares `.det` and its own edition. [CDDL unwrapping](https://www.rfc-editor.org/rfc/rfc8610.html#section-3.7).

**Rule (Wire media type checking)** · `rule:documents:wire-media-type-checking` The declaration is an RFC 6838 media-type string: its type and subtype follow that RFC's naming requirements, and any parameters follow its parameter requirements and the media type's specification. CDDL constrains the string carrier; those requirements are additional semantic checks. Retain the supplied string exactly, without case folding, parameter reordering or a substituted alias. A missing declaration, an empty string and null are all rejected. The declaration states what the producer calls the file; it does not prove that the bytes satisfy that media type. [RFC 6838 naming](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.2) and [parameters](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.3).

**Rule (Wire media body and naming)** · `rule:documents:wire-media-body-and-naming` The body preserves the file's exact bytes, without parsing, normalization, transcoding or content-based type inference. Its reproducible name covers the complete deterministic document, including the required media type and the body. Changing the declaration changes the named document bytes even when the file is unchanged. A raw-file blob name covers only the file bytes and is not this reproducible document name. Named insertion uses tag 24 around the entire encoded media document, not around the arbitrary file bytes alone.

**Example (Wire media text example)** · `ex:documents:wire-media-text-example` **Hand-derived hex, `text/plain`:** `ML` is the complete CBOR text string for `.media`: the 33-byte root `R` plus the six-byte suffix `.media` gives 39 text bytes, hence `78 27`. `MT` uses `a6` for six entries and body `42 68 69` for the file bytes `hi`. The ten ASCII octets of `text/plain` use head `6a`. The total is 148 bytes: 133 through key `4`, three for the byte-string body, and 12 for key `5` and its text value.

**Listing (12. Media document)** · `listing:transport:wire-media-text-example-hex` The text block gives the complete text/plain media document example under (`ex:documents:wire-media-text-example`).

```text
ML = 78 27 R 2e 6d 65 64 69 61
MT = a6 00 ML 01 83 01 00 00 02 ML 03 82 01 P 04 42 68 69
     05 6a 74 65 78 74 2f 70 6c 61 69 6e
```

**Example (Wire media octet example)** · `ex:documents:wire-media-octet-example` **Hand-derived hex, `application/octet-stream`:** `MO` carries the two file bytes `00 ff` under head `42`. The media-type string has 24 ASCII octets, so its text head is `78 18`. Key `5`, that two-byte head and the 24 text octets occupy 27 bytes, giving a total of `133 + 3 + 27 = 163` bytes. Both media examples put keys `0` through `5` in deterministic encoded-byte order. These examples derive layouts by hand, not digests or successful hash-check results; implementation verification remains separate.

**Listing (12. Media document)** · `listing:transport:wire-media-octet-example-hex` The text block gives the complete application/octet-stream media document example under (`ex:documents:wire-media-octet-example`).

```text
MO = a6 00 ML 01 83 01 00 00 02 ML 03 82 01 P 04 42 00 ff
     05 78 18 61 70 70 6c 69 63 61 74 69 6f 6e 2f
     6f 63 74 65 74 2d 73 74 72 65 61 6d
```

## Open points · `sec:transport:wire-open-points`

**Decision (Wire native object boundary)** · `dec:documents:wire-native-object-boundary` 1. **External native bytes — settled:** native bytes of any external grammar are never standalone library documents. They sit inside a CBOR document or schema position whose CDDL contract declares them, typically as typed byte-string fields retaining the exact native bytes, and they may have a hash name over those exact bytes separately from the library name of the declaring CBOR document; consumer-native identifiers remain consumer-owned, and there is no native document kind. Any file's exact bytes can be the byte-string body of a declaring document under an admitting contract; with a declared covering deterministic profile, the reproducible document name covers both the file and its kind, namespace, edition and form, so identical file bytes under different declarations are different documents, while a bare file-blob name says nothing about their declared meaning. Consumers use their own kinds for their own meanings; otherwise they use section 12's media document when the type is known and section 11's blob document when it is not. The exact-text CDDL document is the library's own instance. Raw SDL and operation source retain their specified blob bindings at declared positions; raw native bytes do not become tag-24 payloads unless they are themselves an encoded CBOR item under the relevant contract. (`rule:documents:accepted-external-byte-sets`), (`rule:documents:declaring-documents-for-file-bytes`), (`rule:documents:blob-document`), (`rule:documents:media-document`) state this boundary.

**Open Question (Wire runtime checking evidence)** · `open:evidence:wire-runtime-checking-evidence` 2. **Runtime evidence for independent answer checking:** collected order and some validity checks require runtime-type information that a selection may not expose. The report can state unavailable evidence, but these layouts do not add response fields, a hidden execution trace or a new type-discovery rule. The rules-layer checking design must establish what evidence suffices; any required change to the plain-response or durable-binding basis needs a decision rather than an implicit new field here.

**Caveat (Wire provisional tag allocation)** · `cav:composition:wire-provisional-tag-allocation` 3. **Provisional tag allocation:** `60000` and `60001` have no public assignment claimed here. The owner-authorized IANA action and the resulting final values remain prerequisites to stable use. The `.leaf` mapping and byte vectors must agree with the resulting allocation; this specification makes no registration.

**Open Question (Wire remaining rules contracts)** · `open:graphql:wire-remaining-rules-contracts` 4. **Further rules-layer work, not new basis choices:** the by-name GraphQL query surface, complete standard custom-scalar contracts, fixed built-in/introspection form identifiers, the supported CDDL evaluation domain, and the exact media-type string grammar of section 12, including whether parameters are admitted and their separator, whitespace and quoting syntax, which RFC 6838 does not itself fix, still need their specified contracts. The report's exhaustion integration belongs to the separate accounting specification. None of these omissions authorizes an alternate retrieval route, an uncontracted SDL-defined type, or a successful unsupported check. Positive digest-linked examples and implementation verification of every hand-derived byte example remain conformance work rather than evidence claimed by this document.

## Existing layouts superseded and retained · `sec:transport:wire-existing-layouts-superseded-and-retained`

**Caveat (Wire superseded layout scope)** · `cav:transport:wire-superseded-layout-scope` This comparison uses the retained package sources at `ba1577d1bcc91f41109a75baf3bfbc4a23a57abd` as its implementation evidence. It specifies replacement targets, not a migration or a claim that existing adopted records have already changed. Reconciliation of conflicting repository records precedes implementation. No old bytes acquire the new interpretation by inspection or successful generic decoding.

**Table (Existing layouts superseded and retained)** · `tab:transport:wire-superseded-layout-table` The table gives what the library forms do with each existing layout under (`cav:transport:wire-superseded-layout-scope`).

|Existing layout or behavior|Disposition under these forms|
|---------------------------|-----------------------------|
|Bare 32-byte `Ref` / `pn.cbor.ref32.v1`, and role-bound fixed-width document names|Superseded for library names and references by `.name` and the `.leaf` reference tag. Keep the independent byte-hashing boundary and BLAKE3 vectors; do not infer an algorithm from the old word width. [Reference encoding](../../packages/cbor-serde/src/reference.rs), [name representation](../../packages/document/src/name.rs).|
|Retained native bytes and opaque byte-string carriers|Retain exact-byte storage and hashing as utilities, not standalone document admission. The `.blob` and `.media` kinds supply generic declaring CBOR documents for unknown and known types respectively, with reproducible names; consumer kinds or CDDL-declared schema positions supply more specific meanings. This adds declarations around the unchanged file bytes rather than reinterpreting a native preimage or its old name as a blob or media document. The CDDL document remains its own kind. [Native-byte carrier](../../packages/document/src/publication.rs).|
|Envelope map: key `0` namespace, key `1` three-part version, content keys from `2`|Retain the namespace/version roles, but supersede that envelope as the standard standalone form. The new key `2` is kind, `3` form and `4` one body. Nothing in the bytes marks which of the two layouts a map uses, so its namespace and edition select the layout: under (`rule:compatibility:one-meaning-per-identifier`) a namespace and edition denote one layout, and a family adopting this layout does so under a namespace or edition that none of its envelope documents uses; otherwise old content at key `2` would be read as a kind. Array bodies remain supported. No assigned-theory registry, open-companion or universal version-compatibility policy is imported. [Envelope writer](../../packages/envelope/src/envelope.rs).|
|Debug declaration-evidence head parser and schema publication|Reuse the directive vocabulary, exact version components and rejection of duplicate reserved directives. Replace debug-only evidence and envelope-assignment coupling with runtime checking of the exact-text CDDL document and query agreement. Schema printing is not exact source retention; its output cannot silently supply an existing contract name. [Head parser](../../packages/envelope/src/declaration_evidence.rs), [publication evidence](../../packages/cddl-serde/src/publication.rs).|
|Generic tag 24 and caller-ordered CBOR response writer|Retain byte carriage and caller-order preservation as foundations. Tag 24 remains distinct from the provisional leaf discriminator. The new response form constrains top-level fields and supplies schema binding; field collection and order-preserving reading are still required. The existing writer alone supplies none of those checks. [Response writer](../../packages/interchange/src/encode.rs).|
|Canonical scalar/map machinery and canonical-only wire adapters|Reuse shortest heads, encoded-byte key order, selected NaN, negative-zero handling and byte-string adapters where they meet `.det`; do not import sorting into faithful values or treat the existing profile as the complete schema-directed one. Existing tag handling needs bignum checks beyond the [current codec](../../packages/cbor-serde/src/decode.rs). [Wire adapter](../../packages/document/src/wire.rs), [numeric handling](../../packages/cbor-serde/src/scalar.rs).|
|CDDL query, SDL carriers, schema binding, durable record, bundle/completeness and separate-findings report|These are missing layouts supplied by this specification, not renamed implementations. Existing theory acceptance, parser refusals and transient message retention are not wire-compatible substitutes. The retained package sources have no implementation of these layouts; no new implementation is asserted here.|
