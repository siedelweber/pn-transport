# Native SDL Serde and shared lexical facilities · `spec:sdlserde:native-text-design`

**Document (Scope)** · `guide:sdlserde:scope` `pn-sdl-serde` supplies explicit SDL models, native text Serializer/Deserializer paths, canonical printing and lexical interpretation shared with executable GraphQL parsing. This serves (`rule:graphql:edition-identified-canonical-sdl-printing`), (`rule:graphql:text-authoring-scope`) and (`rule:graphql:rules-ownership`). Its operation entries use (`def:operation:entry`) and the questions in (`tab:execution:question-catalogue`).

## Uses and responsibility · `sec:sdlserde:uses`

**Decision (Syntax responsibility)** · `dec:sdlserde:syntax-responsibility` A schema author writes an explicit SDL model or supplies SDL text. This format does not derive declarations from arbitrary Rust fields, encode a schema through CBOR or JSON, check CDDL carriers, or grant resolver permission. Schema assembly, meaning agreement and executable grammar belong to their respective rules-layer owners. Syntax and recorded-source interpretation remain usable without execution under (`rule:graphql:rules-ownership`).

**Example (Author and inspect)** · `ex:sdlserde:author-inspect` An author supplies an object definition `Query` with field `greeting: String`, builds the model and prints it under a selected printer edition. The schema owner combines that surface with its required contracts and resolver declarations before service binding. An independent reader supplies the actual served SDL to the read entry and inspects the field and carrier strings without invoking those resolvers. Neither successful printing nor parsing establishes schema agreement.

**Decision (Language and printer selection)** · `dec:sdlserde:edition-selection` The declared language target is GraphQL October 2021 type-system syntax, including every definition and extension and subscription root syntax; grammar coverage does not enable subscription execution. The printer selection identifies the complete model-to-byte mapping separately from language selection, schema designation and served-source identity. Unsupported selections yield a distinct finding. The printer edition is `.sdlprint` of (`tab:transport:wire-identifier-suffix-table`), at `[0, 0, 0]` under (`def:documents:wire-identifiers-and-editions`). Mapping qualification includes (`open:sdlserde:unicode-contract`) and the vectors below, under (`rule:graphql:edition-identified-canonical-sdl-printing`).

## Ordered model · `sec:sdlserde:model`

**Definition (Model roots)** · `def:sdlserde:model-roots` A document is a nonempty ordered sequence of definition occurrences. A definition, type reference or constant value can also be a standalone root with its own backing; printing a default needs no synthetic document. Finished models have valid category edges, backed lexical leaves and no dangling, foreign or cyclic ownership coordinates. Named recursive types are names, not ownership cycles.

**Table (Definition families)** · `tab:sdlserde:model-families` Lists preserve occurrence order, including duplicates for later semantic checking. Optional productions distinguish absence from a present nonempty production.

|Family|Fields|
|------|------|
|Schema|Optional description, directives, nonempty operation-root mappings.|
|Scalar|Optional description, name, directives.|
|Object and interface|Optional description, name, implemented interfaces, directives, optional nonempty field block.|
|Union|Optional description, name, directives, optional nonempty member sequence.|
|Enum and input object|Optional description, name, directives, optional nonempty value/input-field block.|
|Directive definition|Optional description, name, optional nonempty argument definitions, repeatable marker, nonempty locations.|
|Extensions|Separate schema and six named-type extension variants, without descriptions; each has the grammar-required addition rather than an invented empty block.|

**Definition (Supporting syntax)** · `def:sdlserde:supporting-syntax` Fields carry descriptions, names, argument definitions, type references and directives. Input values additionally carry optional defaults. Type references distinguish named, list and non-null wrappers, excluding impossible double non-null. Constants distinguish exact integer and floating lexemes, decoded strings, Boolean, null, enum, ordered lists and ordered object fields; variables are not constants. Names follow the language's lexical grammar; schema-dependent reserved-name judgments belong above syntax. Numeric spelling is not constrained by a Rust machine-number range. Defaults remain syntax until coercion under (`rule:graphql:input-coercion`).

**Decision (Model distinctions)** · `dec:sdlserde:model-distinctions` The public model retains order, duplicate occurrences, extension versus definition, absence markers, descriptions including present-empty strings, exact numeric lexemes and decoded string sequences. Whitespace, ignored commas, comments and quoted-versus-block string spelling remain only in retained source. Structural equality for round-trip qualification compares those model distinctions and excludes spans, store addresses and allocation layout. It is not semantic schema equality; the contract and qualification of a standalone comparison call remain with (`open:cbor:held-value-operations`). The model supplies the complete declared input required by (`rule:graphql:edition-identified-canonical-sdl-printing`).

## Source and shared reading · `sec:sdlserde:source`

**Decision (Exact source relationship)** · `dec:sdlserde:source-relationship` Parsed results retain actual source bytes separately from decoded model text. Spans identify byte intervals in that source, never a later printing. Authored values have model coordinates and no invented source positions. A foreign source coordinate cannot be used as evidence for another source. Transformed strings own their decoded backing; they never borrow a temporary decoding buffer. Unchanged borrowed leaves retain their real source lifetime. This supplies the recorded-source use of (`rule:graphql:sdl-published-as-served`).

**Decision (Shared lexical meaning)** · `dec:sdlserde:shared-lexical-meaning` SDL and executable parsing share names, token boundaries, number recognition, quoted/block string interpretation, constant productions and type-reference productions. An internal component reader reports its consumed source interval and leaves the next delimiter to its enclosing grammar; a standalone root reader requires complete input. No parser-transition order or public token-demand operation follows from this sharing. Executable selections and variables remain with the executable grammar owner under (`rule:graphql:rules-ownership`). Sharing this lexical layer with, or replacing, the admitted upstream executable parser requires renewed dependency evidence under (`dec:graphql:parser-admission`).

**Decision (Literal recognition)** · `dec:sdlserde:literal-recognition` Preserve valid numeric lexemes exactly and reject malformed token boundaries, leading-zero forms and incomplete exponents according to the selected language. Quoted strings decode escapes; block strings apply the language's line and indentation interpretation. Neither route repairs malformed input with replacement characters or normalizes decoded text. Supplementary and surrogate handling remains explicitly subject to (`open:sdlserde:unicode-contract`).

## Native Serde · `sec:sdlserde:serde`

**Decision (Event mapping)** · `dec:sdlserde:event-mapping` The native Serde contract uses a marked explicit-model root followed by a flat event sequence: Begin(kind), Text(role, text), Flag(role, boolean), Absent(role) and End(kind). Root categories are Document, Definition, TypeReference and ConstValue. Events visit fields in grammar order and lists in occurrence order; text roles distinguish numeric lexemes from decoded strings. Begin/End preserve nesting, Flag preserves repeatable and similar Boolean distinctions, and Absent preserves missing optional productions. These semantic distinctions support the declared model round trip; marker strings, event discriminants and concrete Rust field names require the schema qualification in (`open:sdlserde:event-schema`) and are not allocated here. This is a Serde call contract, not another transport encoding.

**Decision (Complete native conversion)** · `dec:sdlserde:complete-conversion` Serializer and Deserializer paths establish the same complete model or text as convenience entries. Missing or extra fields, unknown event kinds, wrong roles, unmatched endings, trailing events, early visitor termination and swallowed conversion failures cannot yield success, and the typed cause survives the trait boundary. A local protocol finding retains its actual event coordinate; source syntax findings retain actual source spans. Supplied Serde callbacks are explicit supplied-code dependencies under Q13 of (`tab:execution:question-catalogue`), not assumed native traversal. For accounted conversions, common operational endings follow (`def:operation:entry`). An accounted Serde route is entered like any other entry: a read or print description names the Serde format as its route and runs under one allowance (`def:operation:entry`); a Serde function called without an allowance uses the entry family's default and returns the whole attempt in its error, with exhaustion distinct from a format error (`inv:execution:exhaustion-cannot-masquerade-as-completion`). Independently requested printing of a held finished model needs this facility's classification under (`def:execution:plain-held-value-operations`) and, if offered as plain, its complete bound and fitting signature under (`rule:execution:plain-value-extent`) and (`open:cbor:held-value-operations`). A supplied callback that computes semantic input is not a plain result receiver.

## Printing · `sec:sdlserde:printing`

**Decision (Printing contract)** · `dec:sdlserde:printing-contract` The ordered model and selected printer edition determine UTF-8 bytes with no BOM, comments, tabs or trailing spaces. Separate top-level definitions with one blank line and end a document with one LF. Component roots omit that final LF and surrounding blank lines. Preserve order and literal lexemes; do not sort, merge extensions, infer roots or omit supplied built-ins. Indent nested members by two spaces. These choices implement (`rule:graphql:edition-identified-canonical-sdl-printing`); they promise no semantic identity or future served-source stability under (`rule:graphql:sdl-published-as-served`). When the schema owner prints a view, its lowering of declarations into this model is part of the same identified mapping (`rule:graphql:edition-identified-canonical-sdl-printing`); from the stable release a change to either part takes a new edition.

**Table (Production spelling)** · `tab:sdlserde:production-spelling` Apply the following in grammar field order.

|Production|Spelling|
|----------|--------|
|Description|Ordinary quoted string on its own line at the member's indentation, including `""` when present-empty.|
|Headers|`schema`, `scalar Name`, `type Name`, `interface Name`, `union Name`, `enum Name`, `input Name`; extensions prefix `extend `.|
|Relations|` implements A & B`; union members ` = A \| B`; no leading separator.|
|Blocks|Space then `{`, LF, one indented member per line, LF before aligned `}`; absent optional blocks emit nothing.|
|Root mappings and fields|`query: Name`, `mutation: Name`, `subscription: Name`; field name, optional arguments, `: ` and type, then directives.|
|Argument definitions|`(` immediately after the name, LF, each argument one indentation level deeper on its own line, then aligned `)`; no commas.|
|Input values|Name, `: `, type, optional ` = ` and constant, then directives.|
|Directive definitions|`directive @Name`, argument definitions, optional ` repeatable`, ` on ` and locations separated by ` \| `.|
|Directive applications|` @Name`, optional `(a: value, b: value)` in occurrence order.|
|Type references|Name or `[child]`, optionally followed by `!`, without internal spaces.|
|Constants|Exact numeric lexeme; `true`, `false`, `null`, enum name or quoted string; lists `[a, b]`, objects `{a: value, b: value}`; empty `[]` and `{}`; no trailing commas.|

**Decision (String output)** · `dec:sdlserde:string-output` Print descriptions and string constants with the same quoted-string mapping: escape quote and reverse solidus, use the short escapes for backspace, form feed, LF, CR and tab, and four lowercase hexadecimal digits after backslash-u for other admitted U+0000–U+001F values. Emit other admitted scalars directly as UTF-8 without normalization, without escaping solidus and without block-string output. The admitted Unicode domain awaits (`open:sdlserde:unicode-contract`); no replacement character substitutes for a decision.

**Table (Independent byte expectations)** · `tab:sdlserde:print-vectors` Here `\n` denotes one LF; these are expected bytes, not passing test evidence.

|Model/root|Expected text|
|----------|-------------|
|Document with scalar A then scalar B|`scalar A\n\nscalar B\n`|
|Document with object Query, field greeting of String|`type Query {\n  greeting: String\n}\n`|
|Type-reference component, non-null list of non-null T|`[T!]!`|
|Constant component, ordered object fields x=1.0 and y=null|`{x: 1.0, y: null}`|
|Scalar S with present-empty description|`""\nscalar S\n`|
|Scalar S with specifiedBy URL string|`scalar S @specifiedBy(url: "data:application/cbor;base64,AA==")\n`|
|Input object I with field a defaulting to integer 1|`input I {\n  a: Int = 1\n}\n`|
|Query field f with argument a of Int and result String|`type Query {\n  f(\n    a: Int\n  ): String\n}\n`|

**Caveat (Carrier syntax)** · `cav:sdlserde:carrier-syntax` The carrier vector establishes string and directive spelling only; it claims no valid contract. Schema preparation interprets the carrier and checks agreement. A normalized printing never replaces actual historical served bytes under (`rule:graphql:sdl-published-as-served`), and type meaning remains governed by (`rule:graphql:layout-and-type-meaning`).

## Operations and joins · `sec:sdlserde:operations`

**Decision (Resident entries)** · `dec:sdlserde:resident-entries` Read, build and print descriptions use (`dec:operation:description`) and the complete syntax entry of (`def:operation:entry`). Callers select language, root category and printer edition as appropriate. The following Q identifiers cite (`tab:execution:question-catalogue`); syntax defines no alternate allowance, driver or custody protocol. The descriptions are `Syntax.read(Sdl, source)`, `Syntax.build(Sdl, model)` and `syntax.print()` (`tab:operation:entries`). The single supported language and edition are the defaults, once their readiness is established under (`open:sdlserde:unicode-contract`) and (`verif:sdlserde:syntax-qualification`).

**Table (SDL questions)** · `tab:sdlserde:entry-questions` Each result is independently useful at its stated scope.

|Purpose and held input|Result|Questions|
|----------------------|------|---------|
|Read complete served SDL or selected definition/type/constant text|Model, exact source and local findings|Q1.|
|Build an explicit native syntax model|Certified model with funded measures|Q24, then Q1 for its model/syntax certification (`dec:execution:question-measure-discovery`).|
|Print a held finished model/component|Complete text under selected printer edition|Q7 for the accounted case; independent classification and signature remain (`open:cbor:held-value-operations`)|
|Explicitly copy model or retained source|Requested resident copy|Q7 for the accounted case; independent classification and signature remain (`open:cbor:held-value-operations`)|
|Prepare checking or serving schema from syntax|Schema owner's agreement and binding result|Q3, after required Q1/Q2; owned above syntax.|
|Shared lexical/component work inside request parsing|Enclosing parser's result|Included in enclosing Q1/Q11, not token-by-token admissions.|
|Deliver complete printed text through (`dec:adapters:delivery-service`)|Delivery evidence|Q23 with Q13 supplied-code composition.|

**Decision (Neighbour handoff)** · `dec:sdlserde:neighbour-handoff` Schema rules receive complete ordered syntax and exact source evidence, and own declaration lowering, graph agreement and CDDL contract association. Executable parsing receives the shared lexical and component interpretation. Independent examination receives original served bytes and locations. These joins preserve (`rule:graphql:rules-ownership`); the syntax package does not choose interfaces owned by those facilities or depend on execution to interpret a recorded surface.

## Open decisions and qualification · `sec:sdlserde:qualification`

**Open Question (Unicode edge contract)** · `open:sdlserde:unicode-contract` GraphQL October 2021 admits as source characters only tab, line feed, carriage return and U+0020 to U+FFFF, and decodes each four-digit `\u` escape to the one code point it names, so supplementary characters can be neither written directly nor formed from an escaped surrogate pair, and a lone surrogate escape names no Unicode scalar value. Two readings are open: keep that text exactly, rejecting supplementary source characters and every surrogate escape; or admit every Unicode scalar value in source and decode a paired surrogate escape to one scalar, rejecting a lone surrogate. The second departs from the specification's text beyond the one departure the basis declares (`dec:transport:specifiedby-departure`), (`rule:graphql:scalar-contract-carrier`), so the role that adopts the basis decides it; this document adopts neither. The admitted string domain of (`dec:sdlserde:literal-recognition`) and (`dec:sdlserde:string-output`), the lexical meaning shared with executable parsing in (`dec:sdlserde:shared-lexical-meaning`), printer readiness and the vectors containing such characters wait for that decision.

**Open Question (Concrete event schema)** · `open:sdlserde:event-schema` The syntax owner must fix marker and event spellings and demonstrate a complete mapping for every root, optional field and definition family before claiming native Serde compatibility. The decision in (`dec:sdlserde:event-mapping`) fixes semantic distinctions, not a qualified concrete implementation.

**Open Question (Resident provider)** · `open:sdlserde:resident-provider` Placement belongs jointly to (`open:operation:detached-provider`) and (`open:execution:question-placement`). SDL needs a usable resident default while preserving lower-package independence. A recording provider alone does not establish that dependency or lifetime arrangement.

**Verification (Syntax qualification)** · `verif:sdlserde:syntax-qualification` Test every definition and extension, directive location, type wrapper, constant kind, absent production and duplicate occurrence against independent grammar examples. Exercise malformed numbers, escapes, block-string indentation and trailing input. Verify model/text/model structural round trips and print fixed points, exact original source after reprinting, independent component owners and safe transformed-string lifetimes. Compare all byte vectors plus defaults, descriptions and carrier combinations under identical complete printer inputs. Exercise malformed Serde event streams and early visitor termination through real trait paths. Qualify operation refusal and retained evidence with the actual resident binding. These obligations report no passing implementation evidence.

**Open Question (Source fault witness)** · `open:sdlserde:source-fault-witness` SDL syntax selects the single octet offset and expectation a malformed-source finding states. Until then its report rows carry no diagnostic (`open:evidence:wire-diagnostic-vocabulary`).
