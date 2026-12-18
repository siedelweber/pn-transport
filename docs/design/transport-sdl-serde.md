# Native SDL Serde and shared lexical facilities · `spec:sdlserde:native-text-design`

**Document (Scope)** · `guide:sdlserde:scope` `pn-sdl-serde` supplies explicit SDL models, native text Serializer/Deserializer paths, faithful printing and lexical interpretation shared with executable GraphQL parsing. This serves (`rule:graphql:faithful-sdl-printing`), (`rule:graphql:text-authoring-scope`) and (`rule:graphql:rules-ownership`). Its operation entries use (`def:operation:entry`) and the questions in (`tab:execution:question-catalogue`).

## Uses and responsibility · `sec:sdlserde:uses`

**Decision (Syntax responsibility)** · `dec:sdlserde:syntax-responsibility` A schema author writes an explicit SDL model or supplies SDL text. This format does not derive declarations from arbitrary Rust fields, encode a schema through CBOR or JSON, check CDDL carriers, or grant resolver permission. Schema assembly, meaning agreement and executable grammar belong to their respective rules-layer owners. Syntax and recorded-source interpretation remain usable without execution under (`rule:graphql:rules-ownership`).

**Example (Author and inspect)** · `ex:sdlserde:author-inspect` An author supplies an object definition `Query` with field `greeting: String`, builds the model and prints it as faithful text. The schema owner combines that surface with its required contracts and resolver declarations before service binding. An independent reader supplies the actual served SDL to the read entry and inspects the field and carrier strings without invoking those resolvers. Neither successful printing nor parsing establishes schema agreement.

**Decision (Language selection)** · `dec:sdlserde:language-selection` The declared language target is GraphQL October 2021 type-system syntax, including every definition and extension and subscription root syntax; grammar coverage does not enable subscription execution. Unsupported language selections yield a distinct finding. The admitted string domain is subject to (`open:sdlserde:unicode-contract`). Printing takes no edition and follows (`dec:sdlserde:printing-contract`).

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

**Decision (Model distinctions)** · `dec:sdlserde:model-distinctions` The public model retains order, duplicate occurrences, extension versus definition, absence markers, descriptions including present-empty strings, exact numeric lexemes and decoded string sequences. Whitespace, ignored commas, comments and quoted-versus-block string spelling remain only in retained source. Structural equality for round-trip qualification compares those model distinctions and excludes spans, store addresses and allocation layout. It is not semantic schema equality; the contract and qualification of a standalone comparison call remain with (`open:cbor:held-value-operations`). The model supplies the complete declared input required by (`rule:graphql:faithful-sdl-printing`).

## Source and shared reading · `sec:sdlserde:source`

**Decision (Exact source relationship)** · `dec:sdlserde:source-relationship` Parsed results retain actual source bytes separately from decoded model text. Spans identify byte intervals in that source, never a later printing. Authored values have model coordinates and no invented source positions. A foreign source coordinate cannot be used as evidence for another source. Transformed strings own their decoded backing; they never borrow a temporary decoding buffer. Unchanged borrowed leaves retain their real source lifetime. This supplies the recorded-source use of (`rule:graphql:sdl-published-as-served`).

**Decision (Shared lexical meaning)** · `dec:sdlserde:shared-lexical-meaning` SDL and executable parsing share names, token boundaries, number recognition, quoted/block string interpretation, constant productions and type-reference productions. An internal component reader reports its consumed source interval and leaves the next delimiter to its enclosing grammar; a standalone root reader requires complete input. No parser-transition order or public token-demand operation follows from this sharing. Executable selections and variables remain with the executable grammar owner under (`rule:graphql:rules-ownership`). Sharing this lexical layer with, or replacing, the admitted upstream executable parser requires renewed dependency evidence under (`dec:graphql:parser-admission`).

**Decision (Literal recognition)** · `dec:sdlserde:literal-recognition` Preserve valid numeric lexemes exactly and reject malformed token boundaries, leading-zero forms and incomplete exponents according to the selected language. Quoted strings decode escapes; block strings apply the language's line and indentation interpretation. Neither route repairs malformed input with replacement characters or normalizes decoded text. Supplementary and surrogate handling remains explicitly subject to (`open:sdlserde:unicode-contract`).

## Native Serde · `sec:sdlserde:serde`

**Decision (Event mapping)** · `dec:sdlserde:event-mapping` The native Serde contract uses a marked explicit-model root followed by a flat event sequence: Begin(kind), Text(role, text), Flag(role, boolean), Absent(role) and End(kind). Root categories are Document, Definition, TypeReference and ConstValue. Events visit fields in grammar order and lists in occurrence order; text roles distinguish numeric lexemes from decoded strings. Begin/End preserve nesting, Flag preserves repeatable and similar Boolean distinctions, and Absent preserves missing optional productions. These semantic distinctions support the declared model round trip; the complete roles, alternatives, their order, marker and event spellings are specified by (`def:sdlserde:model-schema`), (`def:sdlserde:native-event-protocol`) and (`dec:sdlserde:role-event-expansion`), with implementation compatibility requiring (`verif:sdlserde:schema-correspondence`). This is a Serde call contract, not another transport encoding.

**Definition (Native SDL model schema)** · `def:sdlserde:model-schema` The model has four independent roots, Document, Definition, TypeReference and ConstValue, with the ordered roles and alternatives in (`listing:sdlserde:model-roles`). The listing specifies logical content and order, not recursive storage layout or Rust allocation identity: boxes and arenas add no roles. Each role's position is its zero-based index in its parent's line of the listing, including an optional role when absent; each alternative's position is its zero-based declaration index in its Choice line; sequence members have zero-based occurrence indices. These positions give model traversal its fixed order under (`dec:sdlserde:event-mapping`); they do not prescribe scheduling or claim that all findings have been specified. A model position starts at its selected root node and follows (`def:operation:occurrence-coordinates`): each role on the path is ModelField(role), each sequence member ModelItem(index), and each role whose value is a Choice is followed by ModelVariant(alternative) for its selected alternative. Opt, the root category and protocol wrappers contribute no step, and Operation and Location keywords are leaf content rather than alternatives, so the same logical model determines the same path and order independently of storage and event-buffer layout. The native Serde representation is the marked flat event contract of (`def:sdlserde:native-event-protocol`), not CBOR or JSON (`dec:sdlserde:syntax-responsibility`) and not the named-struct contract of (`def:cddl:event-schema`): its events carry listing spellings rather than Rust type and field names, and deserialization refuses roles out of listing order where that contract accepts named fields in any order.

**Listing (SDL model roles)** · `listing:sdlserde:model-roles` Identifiers are case-sensitive exact node, role and alternative spellings; fields appear in emission order. Opt is absence or one present value, Seq preserves occurrences, and Choice selects exactly one listed node; these type notations are not additional events.

```text
Document { definitions:Seq<Definition> }
Definition { value:DefinitionChoice }
TypeReference { value:TypeChoice }
ConstValue { value:ConstChoice }
SchemaDefinition { description:Opt<Decoded>, directives:Opt<Seq<Directive>>, roots:Seq<RootMapping> }
SchemaExtension { directives:Opt<Seq<Directive>>, roots:Opt<Seq<RootMapping>> }
ScalarDefinition { description:Opt<Decoded>, name:Name, directives:Opt<Seq<Directive>> }
ScalarExtension { name:Name, directives:Seq<Directive> }
ObjectDefinition { description:Opt<Decoded>, name:Name, interfaces:Opt<Seq<Name>>, directives:Opt<Seq<Directive>>, fields:Opt<Seq<Field>> }
ObjectExtension { name:Name, interfaces:Opt<Seq<Name>>, directives:Opt<Seq<Directive>>, fields:Opt<Seq<Field>> }
InterfaceDefinition { description:Opt<Decoded>, name:Name, interfaces:Opt<Seq<Name>>, directives:Opt<Seq<Directive>>, fields:Opt<Seq<Field>> }
InterfaceExtension { name:Name, interfaces:Opt<Seq<Name>>, directives:Opt<Seq<Directive>>, fields:Opt<Seq<Field>> }
UnionDefinition { description:Opt<Decoded>, name:Name, directives:Opt<Seq<Directive>>, members:Opt<Seq<Name>> }
UnionExtension { name:Name, directives:Opt<Seq<Directive>>, members:Opt<Seq<Name>> }
EnumDefinition { description:Opt<Decoded>, name:Name, directives:Opt<Seq<Directive>>, values:Opt<Seq<EnumMember>> }
EnumExtension { name:Name, directives:Opt<Seq<Directive>>, values:Opt<Seq<EnumMember>> }
InputObjectDefinition { description:Opt<Decoded>, name:Name, directives:Opt<Seq<Directive>>, fields:Opt<Seq<InputValue>> }
InputObjectExtension { name:Name, directives:Opt<Seq<Directive>>, fields:Opt<Seq<InputValue>> }
DirectiveDefinition { description:Opt<Decoded>, name:Name, arguments:Opt<Seq<InputValue>>, repeatable:Bool, locations:Seq<Location> }
RootMapping { operation:Operation, type:Name }
Field { description:Opt<Decoded>, name:Name, arguments:Opt<Seq<InputValue>>, type:TypeReference, directives:Opt<Seq<Directive>> }
InputValue { description:Opt<Decoded>, name:Name, type:TypeReference, default:Opt<ConstValue>, directives:Opt<Seq<Directive>> }
EnumMember { description:Opt<Decoded>, name:EnumName, directives:Opt<Seq<Directive>> }
Directive { name:Name, arguments:Opt<Seq<Argument>> }
Argument { name:Name, value:ConstValue }
ObjectField { name:Name, value:ConstValue }
Named { name:Name }
ListType { child:TypeReference }
NonNull { child:TypeReference }
Integer { lexeme:IntLexeme }
Float { lexeme:FloatLexeme }
String { value:Decoded }
Boolean { value:Bool }
Null {  }
Enum { name:EnumName }
ListValue { items:Seq<ConstValue> }
ObjectValue { fields:Seq<ObjectField> }

DefinitionChoice =
  SchemaDefinition | SchemaExtension |
  ScalarDefinition | ScalarExtension |
  ObjectDefinition | ObjectExtension |
  InterfaceDefinition | InterfaceExtension |
  UnionDefinition | UnionExtension |
  EnumDefinition | EnumExtension |
  InputObjectDefinition | InputObjectExtension |
  DirectiveDefinition
TypeChoice = Named | ListType | NonNull
ConstChoice = Integer | Float | String | Boolean | Null | Enum | ListValue | ObjectValue

Operation = query | mutation | subscription
Location =
  QUERY | MUTATION | SUBSCRIPTION | FIELD | FRAGMENT_DEFINITION |
  FRAGMENT_SPREAD | INLINE_FRAGMENT | VARIABLE_DEFINITION |
  SCHEMA | SCALAR | OBJECT | FIELD_DEFINITION | ARGUMENT_DEFINITION |
  INTERFACE | UNION | ENUM | ENUM_VALUE | INPUT_OBJECT | INPUT_FIELD_DEFINITION

Name, EnumName, IntLexeme, FloatLexeme, Decoded = text leaves
Bool = boolean leaf
```

**Definition (Concrete native SDL event protocol)** · `def:sdlserde:native-event-protocol` A native model serializes as a Serde tuple of exactly three elements: the string marker "pn-sdl-serde:model:0", one root-category string exactly Document, Definition, TypeReference or ConstValue, and a Serde sequence of event tuples. The first event opens the selected root node and the last closes it; no trailing tuple element or event is admitted. The marker identifies this native call contract and is neither a printing edition nor a wire identifier. Event tuples have exact strings and arities: `("Begin", kind)`, `("Text", role, text)`, `("Flag", role, boolean)`, `("Absent", role)`, `("End", kind)`; strings use string Serde values, booleans use boolean values, and no integer discriminants, byte strings, maps, enum events or aliases substitute. A sequence may supply a length hint or none; hints do not change the event contract. Deserialization requests the same tuple/sequence shapes and rejects extra or missing elements and wrong primitive types (`dec:sdlserde:complete-conversion`).

**Decision (Role event expansion)** · `dec:sdlserde:role-event-expansion` A node emits Begin with its exact listing name, its roles in listing order, then matching End. A present text leaf emits Text with its role and exact leaf content; Bool emits Flag with its role and true or false. Operation and Location emit Text with their role and exactly one of their listed keyword spellings; they are supporting markers, not arbitrary names. An absent Opt emits Absent with its role and nothing else; a present Opt expands as its underlying value with the same role. Every present node-valued or Choice-valued role emits Begin with kind `role:` followed by the exact role name, then the selected node's complete expansion, then matching End; the wrapper is retained even when the child is a unit node. A Seq role emits Begin with kind `list:` followed by its role, each member expanded under the synthetic role `item` in occurrence order, then matching End; node members therefore use `role:item` wrappers, while primitive members use Text or Flag with role item. Opt and Seq are never flattened into a neighboring role. The only legal Begin/End kinds are listing node names and the role/list wrappers generated by these rules; all others are refused. Parent context fixes the allowed child kind and role at every step, so repeated role names in different parents do not create aliases. Begin/End balance alone is insufficient: fields out of order, duplicates, unknown roles, absent required roles or wrong child categories are refused. Empty unit Null emits Begin("Null") and End("Null"); it is not an absent default.

**Decision (SDL schema refinements)** · `dec:sdlserde:schema-refinements` Document.definitions is nonempty and accepts definitions and extensions, corresponding to TypeSystemExtensionDocument; TypeSystemDocument is its definition-only subset, without a second model root. A standalone Definition accepts any DefinitionChoice, including an extension. Every Seq is nonempty except ListValue.items and ObjectValue.fields, which may be empty; every optional present sequence is consequently nonempty. SchemaDefinition.roots is required; SchemaExtension requires directives or roots. ScalarExtension requires directives. ObjectExtension and InterfaceExtension require at least one of interfaces, directives or fields; UnionExtension requires directives or members; EnumExtension requires directives or values; InputObjectExtension requires directives or fields. Extensions have no description role. A present field/value/input block cannot be empty, and a missing block is Absent, not an empty list. NonNull.child must select Named or ListType, never NonNull; ListType.child can select any TypeChoice. Each constant edge selects ConstValue and never a Variable. These are syntax refinements only: duplicate names, repeated members, unresolved names and schema-dependent invalidity are preserved for later semantic checking (`tab:sdlserde:model-families`), (`def:sdlserde:supporting-syntax`).

**Decision (SDL lexical roles and retained distinctions)** · `dec:sdlserde:schema-lexical-roles` Name is a complete GraphQL Name token; EnumName additionally excludes true, false and null. NamedType is the Named node where Type selects it, and the Name leaf of RootMapping.type and of each interfaces and members item, where no list or non-null wrapper is admitted. IntLexeme and FloatLexeme retain their complete valid token spellings, including sign, fractional and exponent spelling where admitted, without a machine-number ceiling or numeric normalization. Decoded holds the interpreted sequence of a string value or description; absent description and a present empty Decoded value are distinct. Its admitted character domain and escape/surrogate interpretation remain subject to (`open:sdlserde:unicode-contract`); neither this schema nor its Text event admits or rejects either pending Unicode alternative. The token reader still checks the selected language's numeric boundary restrictions and malformed escapes under (`dec:sdlserde:literal-recognition`). Models preserve order, duplicate occurrences, definition/extension alternatives, optional absence, exact numeric lexemes and decoded sequences; no span, storage coordinate or allocation identity participates in equality (`dec:sdlserde:model-distinctions`).

**Decision (Reading restrictions and source-only punctuation)** · `dec:sdlserde:schema-source-restrictions` Optional leading ampersands in ImplementsInterfaces and vertical bars in UnionMemberTypes and DirectiveLocations are source-only punctuation, with no role or flag. Ignored tokens, namely byte order marks, white space, line terminators, comments and commas, likewise stay only in retained source, as do quoted-versus-block string spelling and escape spelling; required delimiters are determined by the selected syntax shape rather than stored as fields. The block-less alternatives of SchemaExtension, ObjectTypeDefinition, ObjectTypeExtension, InterfaceTypeDefinition, InterfaceTypeExtension, EnumTypeDefinition, EnumTypeExtension, InputObjectTypeDefinition and InputObjectTypeExtension require that the next token is not an opening brace; both block-less object and interface extension alternatives carry that restriction. Name ends only when the next character is not NameContinue, and the empty quoted StringValue alternative requires that the following character is not a double quote. These lookahead restrictions select a complete reading and never contribute a field, terminal brace, extra name character or quote to the model. The number-token boundary restrictions remain those of (`dec:sdlserde:literal-recognition`); a faithful printer must preserve token separation sufficient to recover the same model, without a fixed byte layout (`dec:sdlserde:printing-contract`). The grammar ground is GraphQL October 2021 Appendix B and its Name, StringValue and type-system productions; the exclusions preserve the source/model distinction of (`dec:sdlserde:source-relationship`).

**Notation (SDL correspondence examples)** · `ntn:sdlserde:schema-examples` Named constructors below denote listing nodes with fields in schema order; underscore is an absent Opt, a supplied optional value is present, and brackets are ordered sequences. D(xs), Def(x), TR(x) and CV(x) abbreviate Document(xs), Definition(x), TypeReference(x) and ConstValue(x). N(x) is TR(Named(x)); CInt(x), CFloat(x), CStr(x), CBool(x), CNull and CEnum(x) abbreviate CV of the matching Integer, Float, String, Boolean, Null and Enum nodes. Every field is supplied, even when absent; strings in the display use JSON escapes to denote exact strings, not a second model encoding. Text is illustrative: it must read to the model shown, but printing that model need only read back equal, not reproduce those text bytes.

**Table (SDL grammar correspondence)** · `tab:sdlserde:schema-correspondence` Each row identifies the grammar productions it exercises and both sides of their correspondence. Definition examples use standalone Def roots; the first two rows show document roots and their definition-only or extension-capable grammar selection.

|Case and productions|Illustrative text|Model|
|--------------------|-----------------|-----|
|S01 TypeSystemDocument, TypeSystemDefinition, TypeDefinition, ScalarTypeDefinition, Name|`scalar S`|`D([Def(ScalarDefinition(_, "S", _))])`|
|S02 TypeSystemExtensionDocument, TypeSystemDefinitionOrExtension, TypeSystemExtension, TypeExtension, ScalarTypeExtension|`scalar S extend scalar S @d`|`D([Def(ScalarDefinition(_, "S", _)), Def(ScalarExtension("S", [Directive("d", _)]))])`|
|S03 SchemaDefinition, Description, RootOperationTypeDefinition, OperationType|`"" schema { query: Q mutation: M subscription: S }`|`Def(SchemaDefinition("", _, [RootMapping("query", "Q"), RootMapping("mutation", "M"), RootMapping("subscription", "S")]))`|
|S04 SchemaExtension, Directives, Directive|`extend schema @d`|`Def(SchemaExtension([Directive("d", _)], _))`|
|S05 ObjectTypeDefinition, ImplementsInterfaces, FieldsDefinition, FieldDefinition, ArgumentsDefinition, InputValueDefinition, DefaultValue|`type T implements & A & B @d { "f" f(a: Int = 1): [S!]! @d }`|`Def(ObjectDefinition(_, "T", ["A", "B"], [Directive("d", _)], [Field("f", "f", [InputValue(_, "a", N("Int"), CInt("1"), _)], TR(NonNull(TR(ListType(TR(NonNull(N("S"))))))), [Directive("d", _)])]))`|
|S06 ObjectTypeExtension|`extend type T implements A`|`Def(ObjectExtension("T", ["A"], _, _))`|
|S07 InterfaceTypeDefinition|`interface I implements A { f: S }`|`Def(InterfaceDefinition(_, "I", ["A"], _, [Field(_, "f", _, N("S"), _)]))`|
|S08 InterfaceTypeExtension|`extend interface I @d`|`Def(InterfaceExtension("I", _, [Directive("d", _)], _))`|
|S09 UnionTypeDefinition, UnionMemberTypes|`union U = A \| B`|`Def(UnionDefinition(_, "U", _, ["A", "B"]))`|
|S10 UnionTypeExtension|`extend union U @d`|`Def(UnionExtension("U", [Directive("d", _)], _))`|
|S11 EnumTypeDefinition, EnumValuesDefinition, EnumValueDefinition|`enum E { "" A @d A }`|`Def(EnumDefinition(_, "E", _, [EnumMember("", "A", [Directive("d", _)]), EnumMember(_, "A", _)]))`|
|S12 EnumTypeExtension|`extend enum E { B }`|`Def(EnumExtension("E", _, [EnumMember(_, "B", _)]))`|
|S13 InputObjectTypeDefinition, InputFieldsDefinition|`input I { a: Int = null }`|`Def(InputObjectDefinition(_, "I", _, [InputValue(_, "a", N("Int"), CNull, _)]))`|
|S14 InputObjectTypeExtension|`extend input I @d`|`Def(InputObjectExtension("I", [Directive("d", _)], _))`|
|S15 DirectiveDefinition, DirectiveLocations, DirectiveLocation, ExecutableDirectiveLocation, TypeSystemDirectiveLocation|`directive @d(a: Int) repeatable on \| FIELD \| SCHEMA`|`Def(DirectiveDefinition(_, "d", [InputValue(_, "a", N("Int"), _, _)], true, ["FIELD", "SCHEMA"]))`|
|S16 Type, NamedType, ListType, NonNullType|`[S!]!`|`TR(NonNull(TR(ListType(TR(NonNull(N("S")))))))`|
|S17 Value, ListValue, IntValue, FloatValue, BooleanValue, NullValue, EnumValue|`[1, -0, 1.0, 1e2, true, false, null, A, []]`|`CV(ListValue([CInt("1"), CInt("-0"), CFloat("1.0"), CFloat("1e2"), CBool(true), CBool(false), CNull, CEnum("A"), CV(ListValue([]))]))`|
|S18 ObjectValue, ObjectField|`{a: 1 a: 2}`|`CV(ObjectValue([ObjectField("a", CInt("1")), ObjectField("a", CInt("2"))]))`|
|S19 StringValue|`"""a"""`|`CStr("a")`|
|S20 Directives, Directive, Arguments, Argument|`scalar S @d(a: {x: []}, a: {}) @d`|`Def(ScalarDefinition(_, "S", [Directive("d", [Argument("a", CV(ObjectValue([ObjectField("x", CV(ListValue([])))]))), Argument("a", CV(ObjectValue([])))]), Directive("d", _)]))`|

**Verification (SDL schema correspondence controls)** · `verif:sdlserde:schema-correspondence` Show both directions for every row of (`tab:sdlserde:schema-correspondence`) through actual Serialize/Deserialize: complete reading yields the listed model, and printing that model yields text that reads back equal under (`dec:sdlserde:model-distinctions`); a private AST alone is insufficient. Cover every grammar alternative, not only the displayed witnesses: for each optional role exercise absence and presence, for every extension exercise each independently sufficient addition and permitted combination, and for each permitted empty constant collection exercise empty and nonempty. Exercise all three operation markers and all nineteen Location markers in listing order and with repeated occurrences; test repeatable both false and true, and all four roots independently. Compare the exact marker, root category and flat events against (`def:sdlserde:native-event-protocol`) and (`dec:sdlserde:role-event-expansion`), including nested role:item wrappers, absent options and unit Null. Refuse wrong marker/category, wrong primitive or tuple arity, unknown kinds/roles, mismatched ends, reordered or duplicate roles, omitted required roles, wrong child categories, trailing events and early visitor termination; retain the cause through the trait boundary. Refuse empty documents, present-empty required syntax lists and blocks, extensions with no addition, non-null of non-null and variables in constants; preserve duplicates that belong to later semantic checking. Check the occurrence path of (`def:sdlserde:model-schema`) for a nested leaf under each root, including a Choice reached through a sequence member. These are required implementation controls, not passing evidence or a claim that the Unicode question is settled (`open:sdlserde:unicode-contract`), (`verif:sdlserde:syntax-qualification`).

**Verification (SDL lexical and absence controls)** · `verif:sdlserde:schema-lexical-controls` In every block-less schema, object, interface, enum and input-object alternative, exercise the negative opening-brace lookahead, and reject an empty or unterminated block rather than taking absence and ignoring its brace. Read single-character and multi-character names with the NameContinue boundary; ensure adjacent name characters are not split into separate names. Distinguish an empty quoted string from the opening of a block string, and compare quoted and block spellings that decode to the same admitted sequence. Refuse malformed numeric boundaries, leading zeroes, missing fraction/exponent digits and malformed escapes; preserve distinct valid numeric lexemes. Compare description absence with present empty and default absence with explicit Null. Vary comments, whitespace, ignored commas and optional leading separators while keeping the same model; preserve original source bytes independently. Test all schema strings within the decided domain and report cases dependent on (`open:sdlserde:unicode-contract`) as pending rather than selecting a Unicode interpretation.

**Decision (Complete native conversion)** · `dec:sdlserde:complete-conversion` Serializer and Deserializer paths establish the same complete model or text as convenience entries. Missing or extra fields, unknown event kinds, wrong roles, unmatched endings, trailing events, early visitor termination and swallowed conversion failures cannot yield success, and the typed cause survives the trait boundary. A local protocol finding retains its actual event coordinate; source syntax findings retain actual source spans. Supplied Serde callbacks are explicit supplied-code dependencies under Q13 of (`tab:execution:question-catalogue`), not assumed native traversal. For accounted conversions, common operational endings follow (`def:operation:entry`). An accounted Serde route is entered like any other entry: a read or print description names the Serde format as its route and runs under one allowance (`def:operation:entry`); a Serde function called without an allowance uses the entry family's default and returns the whole attempt in its error, with exhaustion distinct from a format error (`inv:execution:exhaustion-cannot-masquerade-as-completion`). Independently requested printing of a held finished model needs this facility's classification under (`def:execution:plain-held-value-operations`) and, if offered as plain, its complete bound and fitting signature under (`rule:execution:plain-value-extent`) and (`open:cbor:held-value-operations`). A supplied callback that computes semantic input is not a plain result receiver.

## Printing · `sec:sdlserde:printing`

**Decision (Printing contract)** · `dec:sdlserde:printing-contract` Printing yields UTF-8 SDL text without a byte order mark that reads back to an equal ordered model. A complete document ends with one LF; a component root, such as a constant, has no final LF or surrounding blank lines. Printing preserves order and literal lexemes and does not sort, merge extensions, infer roots or omit supplied built-ins. Any other layout is the printer's presentation: no canonical form, repeatable bytes or printer edition is promised (`rule:graphql:faithful-sdl-printing`), (`dec:transport:faithful-text-printing`). Naming and retention of served text follow (`rule:graphql:sdl-published-as-served`).

**Decision (String output)** · `dec:sdlserde:string-output` Print admitted decoded string sequences using valid language spellings that recover the same sequences. Do not normalize text or substitute replacement characters. The admitted domain remains subject to (`open:sdlserde:unicode-contract`); no particular escape spelling or quoted-versus-block layout is required across printers.

**Caveat (Carrier syntax)** · `cav:sdlserde:carrier-syntax` A carrier syntax example illustrates strings and directives only; it claims no valid contract. Schema preparation interprets the carrier and checks agreement. A faithful printing never replaces actual historical served bytes under (`rule:graphql:sdl-published-as-served`), and type meaning remains governed by (`rule:graphql:layout-and-type-meaning`).

## Operations and joins · `sec:sdlserde:operations`

**Decision (Resident entries)** · `dec:sdlserde:resident-entries` Read, build and print descriptions use (`dec:operation:description`) and the complete syntax entry of (`def:operation:entry`). Callers select language and root category as appropriate. The following Q identifiers cite (`tab:execution:question-catalogue`); syntax defines no alternate allowance, driver or custody protocol. The descriptions are `Syntax.read(Sdl, source)`, `Syntax.build(Sdl, model)` and `syntax.print()` (`tab:operation:entries`). The single supported language is the default, once its readiness is established under (`open:sdlserde:unicode-contract`) and (`verif:sdlserde:syntax-qualification`).

**Table (SDL questions)** · `tab:sdlserde:entry-questions` Each result is independently useful at its stated scope.

|Purpose and held input|Result|Questions|
|----------------------|------|---------|
|Read complete served SDL or selected definition/type/constant text|Model, exact source and local findings|Q1.|
|Build an explicit native syntax model|Certified model with funded measures|Q24, then Q1 for its model/syntax certification (`dec:execution:question-measure-discovery`).|
|Print a held finished model/component|Complete faithful text|Q7 for the accounted case; independent classification and signature remain (`open:cbor:held-value-operations`)|
|Explicitly copy model or retained source|Requested resident copy|Q7 for the accounted case; independent classification and signature remain (`open:cbor:held-value-operations`)|
|Prepare checking or serving schema from syntax|Schema owner's agreement and binding result|Q3, after required Q1/Q2; owned above syntax.|
|Shared lexical/component work inside request parsing|Enclosing parser's result|Included in enclosing Q1/Q11, not token-by-token admissions.|
|Deliver complete printed text through (`dec:adapters:delivery-service`)|Delivery evidence|Q23 with Q13 supplied-code composition.|

**Decision (Neighbour handoff)** · `dec:sdlserde:neighbour-handoff` Schema rules receive complete ordered syntax and exact source evidence, and own declaration lowering, graph agreement and CDDL contract association. Executable parsing receives the shared lexical and component interpretation. Independent examination receives original served bytes and locations. These joins preserve (`rule:graphql:rules-ownership`); the syntax package does not choose interfaces owned by those facilities or depend on execution to interpret a recorded surface.

## Open decisions and qualification · `sec:sdlserde:qualification`

**Open Question (Unicode edge contract)** · `open:sdlserde:unicode-contract` GraphQL October 2021 admits as source characters only tab, line feed, carriage return and U+0020 to U+FFFF, and decodes each four-digit `\u` escape to the one code point it names, so supplementary characters can be neither written directly nor formed from an escaped surrogate pair, and a lone surrogate escape names no Unicode scalar value. Two readings are open: keep that text exactly, rejecting supplementary source characters and every surrogate escape; or admit every Unicode scalar value in source and decode a paired surrogate escape to one scalar, rejecting a lone surrogate. The second departs from the specification's text beyond the one departure the basis declares (`dec:transport:specifiedby-departure`), (`rule:graphql:scalar-contract-carrier`), so the role that adopts the basis decides it; this document adopts neither. The admitted string domain of (`dec:sdlserde:literal-recognition`) and (`dec:sdlserde:string-output`), the lexical meaning shared with executable parsing in (`dec:sdlserde:shared-lexical-meaning`), printer readiness and round-trip cases containing such characters wait for that decision.

**Open Question (Resident provider)** · `open:sdlserde:resident-provider` Its provider is the shared owner of (`dec:operation:vocabulary-and-provider-home`), whose ownership binding is (`open:execution:question-provider-qualification`). SDL needs a usable resident default while preserving lower-package independence. A recording provider alone does not establish that dependency or lifetime arrangement.

**Verification (Syntax qualification)** · `verif:sdlserde:syntax-qualification` Test every definition and extension, directive location, type wrapper, constant kind, absent production and duplicate occurrence against independent grammar examples. Exercise malformed numbers, escapes, block-string indentation and trailing input. Verify model/text/model structural round trips and faithful text/model round trips, exact original source after reprinting, independent component owners and safe transformed-string lifetimes. Compare recovered models, and check retention of exact named bytes. Exercise malformed Serde event streams and early visitor termination through real trait paths. Qualify operation refusal and retained evidence with the actual resident binding. These obligations report no passing implementation evidence.

**Open Question (Source fault witness)** · `open:sdlserde:source-fault-witness` SDL syntax selects the single octet offset and expectation a malformed-source finding states. Until then its report rows carry no diagnostic (`open:evidence:wire-diagnostic-vocabulary`).
