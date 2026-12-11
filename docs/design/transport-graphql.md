# Transport GraphQL · `spec:transport:transport-graphql-record`

**Document (Scope and grounds)** · `guide:transport:transport-graphql-scope` This record specifies native GraphQL values and the contracts pinned by published SDL. Its checks are conformance obligations, not reports of passing tests; the current parser and engine dependencies do not establish the target public value boundary.

## Pure CBOR exchange · `sec:transport:transport-graphql-pure-cbor-exchange`

**Rule (Pure CBOR exchange)** · `rule:graphql:pure-cbor-exchange` Use CBOR values from the start for variables, response data and errors, supplying no JSON form, JSON view or JSON tooling path (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:representation-does-not-change-operation-meaning`).

**Verification (Pure CBOR exchange conformance)** · `verif:graphql:pure-cbor-exchange-conformance` Inspect public exchange and tooling interfaces and pass native byte strings and tags end to end without a JSON-shaped intermediary (`rule:graphql:pure-cbor-exchange`).

## Text authoring scope · `sec:transport:transport-graphql-text-authoring-scope`

**Rule (Text authoring scope)** · `rule:graphql:text-authoring-scope` Keep ordinary operations as GraphQL source text and schemas as SDL, with no separate CBOR schema document in the present scope and no general structural query form designed around the interim engine; supply queries, mutations and CBOR-native introspection initially, allowing consumers to switch introspection off for a deployment and deferring subscriptions until a consumer needs them (`dec:transport:initial-operations`), (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:execution:the-consumer-contract-is-independent-of-the-engine`), (`inv:execution:published-sdl-pins-layout-and-meaning-contracts`), (`inv:architecture:rules-can-judge-an-answer-without-execution`).

**Verification (Text authoring scope conformance)** · `verif:graphql:text-authoring-scope-conformance` Inspect accepted authoring forms and source-location handling; exercise queries and mutations and confirm that CBOR-native introspection supplies schema data when enabled, can be switched off by the consumer and introduces no second schema authority and that a general structural query form remains deferred to the library's own engine (`rule:graphql:text-authoring-scope`).

## Built-in and introspection meaning · `sec:transport:transport-graphql-built-in-and-introspection-meaning`

**Rule (Built-in and introspection meaning)** · `rule:graphql:built-in-and-introspection-meaning` Give built-in scalars and introspection types their GraphQL specification meaning through the library's fixed forms, with Int encoded as a 32-bit CBOR integer, Float results as finite CBOR floats and ID as a string, without CDDL query documents or built-in scalar specification URLs; encode String as a CBOR text string (major type 3) and Boolean as CBOR false (`0xf4`) and true (`0xf5`) (`dec:transport:initial-operations`), (`dec:transport:scalar-spellings`), (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Verification (Built-in and introspection meaning conformance)** · `verif:graphql:built-in-and-introspection-meaning-conformance` Test Int range limits, Float result type and finiteness, ID strings, String's major type 3 encoding and Boolean's `0xf4` and `0xf5` encodings; inspect schema checking and, when enabled, introspection for the absence of a required query document on built-ins or introspection types and the absence of built-in scalar specification URLs (`rule:graphql:built-in-and-introspection-meaning`).

## Input coercion · `sec:transport:transport-graphql-input-coercion`

**Rule (Input coercion)** · `rule:graphql:input-coercion` Apply GraphQL input coercion, including accepting a CBOR integer for Float input, separately from output spelling under the declared result type (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:representation-does-not-change-operation-meaning`).

**Verification (Input coercion conformance)** · `verif:graphql:input-coercion-conformance` Supply integer and float inputs to a Float position, exercise invalid coercions and verify that an admitted integer input still produces a CBOR float when the result type is Float (`rule:graphql:input-coercion`).

## GraphQL map keys · `sec:transport:transport-graphql-graphql-map-keys`

**Rule (GraphQL map keys)** · `rule:graphql:graphql-map-keys` Restrict map keys to text strings in variables, input objects, response objects and errors (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:representation-does-not-change-operation-meaning`).

**Verification (GraphQL map keys conformance)** · `verif:graphql:graphql-map-keys-conformance` Submit integer, byte-string and tagged keys at each such position and confirm refusal while a declared custom scalar's own richer shape is judged by its contract (`rule:graphql:graphql-map-keys`).

## Null and undefined · `sec:transport:transport-graphql-null-and-undefined`

**Rule (Null and undefined)** · `rule:graphql:null-and-undefined` Encode GraphQL null as CBOR null and reject CBOR undefined at GraphQL-determined positions rather than treating it as omission (`inv:graphql:representation-does-not-change-operation-meaning`).

**Verification (Null and undefined conformance)** · `verif:graphql:null-and-undefined-conformance` Compare omitted, explicit-null and undefined variables and input fields, and inspect response and error forms for the same null/undefined distinction (`rule:graphql:null-and-undefined`).

## Declared tag boundaries · `sec:transport:transport-graphql-declared-tag-boundaries`

**Rule (Declared tag boundaries)** · `rule:graphql:declared-tag-boundaries` Admit tags at GraphQL-determined positions only through declared custom-scalar or embedded-document encodings (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:representation-does-not-change-operation-meaning`).

**Verification (Declared tag boundaries conformance)** · `verif:graphql:declared-tag-boundaries-conformance` Submit undeclared tags in variables, input objects, response objects and errors, and compare their refusal with admission through a declared scalar contract (`rule:graphql:declared-tag-boundaries`).

## Document-leaf positions · `sec:transport:transport-graphql-document-leaf-positions`

**Rule (Document-leaf positions)** · `rule:graphql:document-leaf-positions` Permit insertion, reference or either only at schema-declared document-scalar positions under the scalar's CDDL contract, and forbid GraphQL selection through a document leaf (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:composition:a-document-leaf-has-one-authoritative-position-contract`).

**Verification (Document-leaf positions conformance)** · `verif:graphql:document-leaf-positions-conformance` Attempt each insertion/reference form at a position permitting only the other, and attempt a field selection into the leaf; compare refusal with admission under a compatible declared scalar contract (`rule:graphql:document-leaf-positions`).

## Insertion/reference discriminator · `sec:transport:transport-graphql-insertion-reference-discriminator`

**Rule (Insertion/reference discriminator)** · `rule:graphql:insertion-reference-discriminator` Where a document scalar permits both insertion and reference, use a CBOR tag to distinguish the returned form; the discriminator is specified in the rules-layer design stage, distinct from tag 24's byte-carriage role, and any needed library tag number comes from IANA's registry before stable, with the public registration request requiring the owner's grant at that time and any number used until then provisional (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:composition:a-document-leaf-has-one-authoritative-position-contract`).

**Verification (Insertion/reference discriminator conformance)** · `verif:graphql:insertion-reference-discriminator-conformance` Once the tag is specified, decode both forms at the same scalar position and verify unambiguous selection without confusing the discriminator with tag 24's named-byte carriage (`rule:graphql:insertion-reference-discriminator`).

## Document inputs · `sec:transport:transport-graphql-document-inputs`

**Rule (Document inputs)** · `rule:graphql:document-inputs` Supply tagged document-scalar inputs through CBOR variables rather than inventing tagged-byte literals in GraphQL source (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:composition:a-document-leaf-has-one-authoritative-position-contract`).

**Verification (Document inputs conformance)** · `verif:graphql:document-inputs-conformance` Pass a tagged document value through a variable under its scalar contract and confirm admission, while inspecting the source grammar for the absence of an added tagged-byte literal (`rule:graphql:document-inputs`).

## GraphQL error distinctions · `sec:transport:transport-graphql-graphql-error-distinctions`

**Rule (GraphQL error distinctions)** · `rule:graphql:graphql-error-distinctions` Preserve omitted-variable versus explicit-null semantics, absent response data on pre-execution failure versus root-null data on propagated execution failure, and the distinct roles of source locations, response error paths and error extensions (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:evidence:findings-stay-specific-to-their-evidence`).

**Verification (GraphQL error distinctions conformance)** · `verif:graphql:graphql-error-distinctions-conformance` Compare parse or validation failure with a non-null field failure propagating to the root, and verify data presence, locations, paths and retained extensions against the operation and returned data (`rule:graphql:graphql-error-distinctions`).

## Opt-in scalar contracts · `sec:transport:transport-graphql-opt-in-scalar-contracts`

**Rule (Opt-in scalar contracts)** · `rule:graphql:opt-in-scalar-contracts` Offer opt-in Bytes, big-integer, exact-decimal and insertion/reference document-leaf scalars with published CDDL contracts under the library's reverse-domain namespace while permitting consumer scalars; the library namespace root is `io.github.siedelweber.pntransport`, with concrete scalar identifiers and remaining contract encodings specified in the rules-layer design stage (`dec:transport:library-namespace-root`), (`inv:graphql:admitted-values-survive-the-native-boundary`), (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:composition:a-document-leaf-has-one-authoritative-position-contract`).

**Verification (Opt-in scalar contracts conformance)** · `verif:graphql:opt-in-scalar-contracts-conformance` Opt into each standard scalar, obtain its pinned contract and exercise native values through it; add a consumer scalar with its own contract without changing the library's generic codec (`rule:graphql:opt-in-scalar-contracts`).

## Required type contracts · `sec:transport:transport-graphql-required-type-contracts`

**Rule (Required type contracts)** · `rule:graphql:required-type-contracts` Refuse a schema at the published-SDL check if any named type that SDL defines lacks its CDDL query document, covering scalars, objects, interfaces, unions, enums and input objects, including library opt-in scalars and consumer types (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:execution:published-sdl-pins-layout-and-meaning-contracts`).

**Verification (Required type contracts conformance)** · `verif:graphql:required-type-contracts-conformance` Remove the carrier from each SDL-defined type kind in turn and confirm refusal; confirm that built-in scalars and introspection types need no carrier under the built-in meaning rule (`rule:graphql:built-in-and-introspection-meaning`), (`rule:graphql:required-type-contracts`).

## Scalar contract carrier · `sec:transport:transport-graphql-scalar-contract-carrier`

**Rule (Scalar contract carrier)** · `rule:graphql:scalar-contract-carrier` Carry each SDL-defined scalar's CDDL query document in a syntactically valid `data:application/cbor;base64,…` `@specifiedBy` URL, documenting this machine-readable carrier as the sole declared departure from GraphQL October 2021 §3.5's human-readable-specification-link requirement without changing operation semantics (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:documents:reading-declarations-remain-attached-to-their-object`).

**Verification (Scalar contract carrier conformance)** · `verif:graphql:scalar-contract-carrier-conformance` Decode the URL to the query document and compare its pinned metadata and name; inspect the specification of the departure and test ordinary scalar operation semantics independently of carrier parsing (`rule:graphql:scalar-contract-carrier`).

## Non-scalar contract carrier · `sec:transport:transport-graphql-non-scalar-contract-carrier`

**Rule (Non-scalar contract carrier)** · `rule:graphql:non-scalar-contract-carrier` Carry the CDDL query document of every SDL-defined non-scalar named type in one required library-defined contract directive; the directive takes one label under `io.github.siedelweber.pntransport`, with that label, its arguments and its exact carrier encoding specified in the rules-layer design stage (`dec:transport:library-namespace-root`), (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:execution:published-sdl-pins-layout-and-meaning-contracts`), (`inv:documents:reading-declarations-remain-attached-to-their-object`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Verification (Non-scalar contract carrier conformance)** · `verif:graphql:non-scalar-contract-carrier-conformance` Inspect published SDL for each non-scalar type kind and recover the attached query document through the specified directive, with missing attachments rejected under the required-contract rule (`rule:graphql:required-type-contracts`), (`rule:graphql:non-scalar-contract-carrier`).

## Contract discovery · `sec:transport:transport-graphql-contract-discovery`

**Rule (Contract discovery)** · `rule:graphql:contract-discovery` Discover scalar contracts through standard introspection's `specifiedByURL` when introspection is enabled and non-scalar contract applications through the published SDL fetched by its name, without assuming standard introspection exposes applied directives (`dec:transport:initial-operations`), (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:execution:published-sdl-pins-layout-and-meaning-contracts`), (`inv:documents:reading-declarations-remain-attached-to-their-object`).

**Verification (Contract discovery conformance)** · `verif:graphql:contract-discovery-conformance` Compare an SDL-defined scalar's introspected URL with its SDL attachment when introspection is enabled, recover non-scalar attachments from fetched SDL and confirm that a consumer switching introspection off does not change the contract (`rule:graphql:contract-discovery`).

## Published SDL authority · `sec:transport:transport-graphql-published-sdl-authority`

**Rule (Published SDL authority)** · `rule:graphql:published-sdl-authority` Use the consumer-kept published SDL file, handwritten or generated once and committed, as the authority for types and layout, check consumer types and resolver declarations against it and retain its exact blob identity across engine changes rather than substituting an engine printer's output (`inv:execution:the-consumer-contract-is-independent-of-the-engine`), (`inv:execution:published-sdl-pins-layout-and-meaning-contracts`), (`inv:evidence:an-answer-retains-its-claimed-context`).

**Verification (Published SDL authority conformance)** · `verif:graphql:published-sdl-authority-conformance` Reject type and resolver-declaration mismatches; hold the published file fixed across an engine substitution and compare schema identity, then change a pinned contract and its query document and confirm the resulting SDL bytes and name change (`rule:graphql:published-sdl-authority`).

## Layout and type meaning · `sec:transport:transport-graphql-layout-and-type-meaning`

**Rule (Layout and type meaning)** · `rule:graphql:layout-and-type-meaning` Use the CDDL contracts pinned by the published SDL for the meaning of its defined types while keeping SDL authoritative for types and layout, with response-field optionality in those contracts admitting query-selected subsets without weakening GraphQL required-input validation or null propagation (`inv:graphql:representation-does-not-change-operation-meaning`), (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:execution:published-sdl-pins-layout-and-meaning-contracts`), (`inv:architecture:rules-can-judge-an-answer-without-execution`).

**Verification (Layout and type meaning conformance)** · `verif:graphql:layout-and-type-meaning-conformance` Validate different field selections from the same object contract, reject an omitted GraphQL-required input and check non-null propagation; vary a contract independently of layout and inspect the separate contract-conformance finding (`rule:graphql:layout-and-type-meaning`).

## Common by-name route · `sec:transport:transport-graphql-common-by-name-route`

**Rule (Common by-name route)** · `rule:graphql:common-by-name-route` Define one standard CBOR-native GraphQL by-name route for CDDL documents requested by their query documents, published SDL and referenced documents, taking bytes from consumer resolvers and checking the requested name before handing bytes on as retrieved content; the exact retrieval query surface is specified in the rules-layer design stage (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:composition:retrieved-bytes-match-their-name`), (`inv:architecture:rules-can-judge-an-answer-without-execution`).

**Verification (Common by-name route conformance)** · `verif:graphql:common-by-name-route-conformance` Retrieve all three content classes through the same route with matching, missing and mismatching bytes and unsupported identifiers; verify that no successful handoff precedes the name check and that all work and calls consume the applicable allowance (`rule:graphql:common-by-name-route`).

## Contract retrieval agreement · `sec:transport:transport-graphql-contract-retrieval-agreement`

**Rule (Contract retrieval agreement)** · `rule:graphql:contract-retrieval-agreement` On a CDDL query, fetch the named CDDL document through the common route, check its name and compare the fetched text's head namespace and three-part version with the query document, reporting the contract finding separately from value conformance (`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`), (`inv:composition:retrieved-bytes-match-their-name`), (`inv:evidence:findings-stay-specific-to-their-evidence`).

**Verification (Contract retrieval agreement conformance)** · `verif:graphql:contract-retrieval-agreement-conformance` Return a correctly named document with mismatching namespace or version, then mismatching bytes with apparently correct directives; neither produces a successful contract-agreement finding, and neither changes the independent value finding into success (`rule:graphql:contract-retrieval-agreement`).
