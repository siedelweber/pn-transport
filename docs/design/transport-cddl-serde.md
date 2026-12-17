# Native Serde for explicit CDDL values · `spec:cddl:native-serde-design`

**Document (Scope)** · `guide:cddl:native-serde-scope` This design specifies explicit CDDL models, native text Serde, retained source and normalized printing in `pn-cddl-serde`, under (`rule:cbor:native-serde-for-explicit-cddl-values`). It supplies syntax to contract preparation without performing instance checking. Complete entries use (`def:operation:entry`) and admit the questions of (`tab:execution:question-catalogue`).

## Authoring and reading · `sec:cddl:uses`

**Decision (Native format boundary)** · `dec:cddl:native-format-boundary` The Rust value being serialized is an explicitly written CDDL model. Serializing an application struct does not infer its schema. This format reads and writes CDDL text, with no CBOR encoding role; the package remains separately importable under (`rule:cbor:foundation-boundary`).

**Example (An explicit contract)** · `ex:cddl:contract-authoring` An author writes the contract as an explicit model: a rule named `notes` whose type is an array containing a repeated `tstr`, with the head comments of the intended contract. The author hands that model to the document definition and runs its preparation, which certifies the model and uses its printing, such as `notes = [* tstr]` with those comments, as the contract's exact body (`rule:cbor:native-serde-for-explicit-cddl-values`). Building or printing the model as entries of their own serves an author who wants the finished model or the text itself; preparation requires neither of its caller.

**Example (A received contract)** · `ex:cddl:received-contract` A reader supplies immutable contract-body bytes to the syntax read entry. A completed result exposes the model and locations in those bytes. The reader can inspect a declaration, print a normalized copy, or pass the retained result to contract preparation. Printing does not replace the received body used for identity (`rule:documents:exact-cddl-text-body`).

**Caveat (Syntax is not conformance)** · `cav:cddl:syntax-not-conformance` A syntactically valid model can contain undefined names, duplicate definitions, recursive references and unknown controls. Syntax acceptance establishes neither successful resolution nor supported evaluation. Contract preparation owns the selected-root and supported-domain judgments of (`rule:cbor:selected-root-evaluation`), and instance checking owns (`rule:cbor:cddl-structural-checking`).

## Model contract · `sec:cddl:model-contract`

**Decision (Complete syntax domain)** · `dec:cddl:complete-syntax-domain` The explicit model covers the complete CDDL grammar required by (`rule:cbor:native-serde-for-explicit-cddl-values`), with RFC 8610 Appendix B as the grammar correspondence target. Named controls remain open syntax; recognizing a control does not install its evaluation. The following families are public distinctions, not a requirement for a particular parser representation.

**Table (Syntax families)** · `tab:cddl:syntax-families` Each collection below preserves written order.

|Family|Retained distinctions|
|------|---------------------|
|Document and rules|Rule name, generic parameters, type or group body, ordinary assignment or type/group augmentation.|
|Types|Alternatives; ranges with inclusive or exclusive end; named controls and operands.|
|Type terms|Literal, named reference and actual arguments, parenthesized type, map, array, unwrap, inline or named group enumeration, tagged type, major-type representation, any item.|
|Groups|Alternatives, entries, optional member keys, nested groups, occurrences and commas.|
|Member keys|Bareword and literal colon forms; type key with arrow and optional cut.|
|Occurrences|Optional, one-or-more, and repetition with independently present lower and upper bounds.|
|Lexical leaves|Names; integer and floating lexical categories and exact spellings; text escapes; byte literal qualifier and spelling; unsigned bounds and tag numbers.|
|Comments|Exact body after the semicolon and before its line ending, with its grammar position and order among comments at that position.|

**Decision (Public model distinctions)** · `dec:cddl:model-distinctions` The native-Serde contract retains parentheses, optional commas, key and assignment variants, numeric bases, signs, exponent spellings, literal escapes and byte qualifiers as model content. It retains comments at grammar-permitted gaps between whole lexical atoms, including the gap before the first atom. Original inter-token whitespace, line-ending choice, source spans, allocation layout and cached resolution are not model content. This choice makes struct/text/equal-struct precise under (`rule:cbor:native-serde-for-explicit-cddl-values`); it deliberately promises more than equality of denoted contracts. A gap within a literal is not a comment position.

**Definition (Logical model equality)** · `def:cddl:logical-model-equality` Two models are structurally equal when their syntax variants, ordered children and rules, lexical leaves, punctuation and anchored comments agree. Arena numbering and storage sharing are irrelevant. Thus `24` and `0x18` differ as models even when an evaluator gives them the same integer meaning. This defines the round-trip test relation; standalone comparison requires the facility qualification of (`open:cddl:held-model-qualification`).

**Decision (Finished model)** · `dec:cddl:finished-model` A complete `Cddl` has valid grammar categories, cardinalities and ownership edges. `TypeFragment` and `GroupFragment` distinguish separately selected roots from complete documents. Construction validates links and leaf grammar, rejects cyclic ownership and unrepresentable authored shapes, and preserves named recursion as syntax. In particular, a model which would print and reparse as a different structural model cannot be returned as finished. No arena numbering or render/reparse implementation is prescribed. An authored model before certification is a description, not a finished `Cddl` (`dec:operation:description`).

**Decision (Literal spelling)** · `dec:cddl:literal-spelling` Numeric literals, tag numbers and repetition bounds retain validated text without a machine-number ceiling. Interpretation of an integer, text or byte literal produces its exact value, with its source location when available; binary floating approximation is never substituted for an exact literal. The selected literal read covers the complete spelling, including qualifiers and delimiters. A valid floating literal is retained as syntax, and its selected read returns a located unsupported-interpretation finding; its syntax stays valid, and exact interpretation is open in (`open:cddl:float-literal-interpretation`).

**Decision (Directives remain source)** · `dec:cddl:directive-preservation` Head directive comments retain exact bodies and positions. Syntax does not relocate them or reconstruct their arguments. Contract preparation interprets the head and enforces (`rule:documents:contract-head-directives`); a fragment or syntactically valid document without that head is not thereby an admitted contract.

## Native Serde and text · `sec:cddl:serde-text`

**Decision (Model event contract)** · `dec:cddl:model-events` The Serde representation is the field and variant schema of (`def:cddl:event-schema`), not an implementation-specific parse event stream. Separate document, type-fragment and group-fragment roots prevent category substitution. Reject missing, duplicate or unknown fields, unknown variants, wrong child categories and malformed lexical leaves. The ground is the complete explicit-model round trip of (`rule:cbor:native-serde-for-explicit-cddl-values`); the correspondence and refusal cases are (`tab:cddl:grammar-correspondence`) and (`dec:cddl:unambiguous-model`).

**Definition (Native model schema)** · `def:cddl:event-schema` The following schema fixes public Rust type, field and variant names and their Serde events. Braces declare structs or struct variants with fields in the written order; a bare variant is a unit variant. `List<X>` is an ordered Serde sequence, `Option<X>` uses `None` or `Some`, and `bool` is a boolean event. `Id`, `Uint`, `Digit`, `Index`, `Spelling` and `Body` are string events, with the refinements below, not newtype events. Recursive ownership may use boxes or arenas without adding events. Structs use their exact names and `serialize_struct`; nonunit enum variants use `serialize_struct_variant`, unit variants use `serialize_unit_variant`, with the exact enum/variant names and zero-based variant indices in declaration order. Serialization emits every field, including absent options and empty sequences, in schema order. Deserialization requests the same named struct or enum and accepts named fields in any order, exactly once; field and variant identifiers are their string names, not aliases or integer ordinals. These choices make the explicit Rust value portable between independent native-format implementations, without making storage layout public (`dec:cddl:model-distinctions`).

**Listing (Field and variant schema)** · `listing:cddl:event-schema` This is a field schema, not a prescription for Rust's recursive storage indirection; all types and all fields used by the native format are listed.

```text
Cddl { rules: List<Rule>, comments: List<Comment> }
TypeFragment { body: Type, comments: List<Comment> }
GroupFragment { body: Group, comments: List<Comment> }
Comment { before: Index, body: Body }
Rule = TypeRule { name: Id, params: Option<List<Id>>, assign: TypeAssign, body: Type }
     | GroupRule { name: Id, params: Option<List<Id>>, assign: GroupAssign, body: Entry }
TypeAssign = Set | Extend
GroupAssign = Set | Extend
Type { alternatives: List<Type1> }
Type1 { term: Term, tail: Option<Tail> }
Tail = Range { exclusive: bool, right: Term }
     | Control { name: Id, right: Term }
Term = Literal { value: Literal }
     | Name { name: Id, args: Option<List<Type1>> }
     | Parenthesized { body: Type }
     | Map { body: Group }
     | Array { body: Group }
     | Unwrap { name: Id, args: Option<List<Type1>> }
     | Enumerated { body: Group }
     | EnumeratedName { name: Id, args: Option<List<Type1>> }
     | Tagged { number: Option<Uint>, body: Type }
     | Major { major: Digit, argument: Option<Uint> }
     | Any
Group { choices: List<Choice> }
Choice { items: List<Item> }
Item { entry: Entry, comma: bool }
Entry = Value { occur: Option<Occurrence>, key: Option<Key>, value: Type }
      | Nested { occur: Option<Occurrence>, body: Group }
Key = Arrow { value: Type1, cut: bool }
    | Bare { name: Id }
    | Literal { value: Literal }
Occurrence = Repeat { lower: Option<Uint>, upper: Option<Uint> }
           | OneOrMore
           | Optional
Literal = Integer { spelling: Spelling }
        | Float { spelling: Spelling }
        | Text { spelling: Spelling }
        | Bytes { spelling: Spelling }
```

**Decision (Grammar refinements)** · `dec:cddl:schema-refinements` RFC 8610 Appendix B productions `cddl`, `genericparm`, `genericarg`, `type` and `group` require at least one rule, at least one element in each present parameter/argument list, at least one type alternative and at least one group choice; `grpchoice` permits an empty item list. `Id` matches `id`, `Uint` matches `uint`, and `Digit` is one ASCII digit as in the major/ai branch of `type2`, including syntactically admitted digits whose interpretation is unsupported. Integer and float spellings follow the distinction in the comment on `number`: `int` alone is Integer, a fraction or exponent or `hexfloat` is Float. Text and Bytes include their complete delimiters and any qualifier and match `text` and `bytes`; ABNF's case-insensitive quoted terminals do not authorize a printer to change their spelling. A literal retains even a CRLF inside `bytes`; only whitespace outside lexical leaves is discarded. `Body` matches `*PCHAR` from `COMMENT`, excluding the semicolon and terminating CRLF. These are syntactic refinements, not numeric ceilings, decoded-value checks, arity resolution or acceptance of a major type by a CBOR codec (`dec:cddl:literal-spelling`), (`cav:cddl:syntax-not-conformance`).

**Decision (Comment coordinates)** · `dec:cddl:comment-coordinates` Expand a root's tree through the productions in (`tab:cddl:grammar-correspondence`) into ordered atoms, without whitespace or comments. An atom is a complete `id`, literal, `uint`, `ctlop` or `occur`, or a punctuation terminal; the contiguous tag opener `#6` with its optional dot/number and opening parenthesis is one atom, as is the complete major/ai representation. Generic delimiters remain separate atoms. Number atoms from zero; boundary `i` is before atom `i`, with boundary `n` after the last of `n` atoms. `Index` is canonical decimal `0` or a nonzero digit followed by digits, without a machine-number ceiling, and must name an existing boundary. Comments are ordered by nondecreasing boundary, retaining order at equal boundaries. A boundary admits comments only where the corresponding derivation has an `S`, with adjacent empty `S` occurrences at that boundary identified; fragment roots additionally admit leading and trailing `S`. Thus a comment cannot occur between a name and its generic opener, within an occurrence, within a tag opener or inside any lexical leaf. Reading collects every `COMMENT` at that boundary and discards other `S`; construction refuses an illegal anchor. This concrete coordinate choice supplies the grammar positions promised by (`dec:cddl:model-distinctions`), without exposing parser storage.

**Decision (Unambiguous public model)** · `dec:cddl:unambiguous-model` The grammar reference is [RFC 8610 Appendix B](https://www.rfc-editor.org/rfc/rfc8610.html#appendix-B), including its explicit preemption of the group-name branch of `grpent`; that branch has no separate Entry variant. For other ambiguous derivations this format chooses a single representative, not a semantic interpretation. Among complete derivations for the selected root, first prefer the lexicographically greatest sequence of atom byte lengths, in source order, treating a proper prefix as smaller; this gives whole lexical leaves priority over splitting them into shorter atoms. Among remaining ties prefer the lexicographically smallest preorder sequence of grammar-alternative indices in Appendix B, with alternatives numbered from zero in their written order; then prefer the greatest preorder sequence of repetition counts and optional-presence bits (present is one). Omit `S` from these comparisons and attach its comments by (`dec:cddl:comment-coordinates`). Equal choices describe the same public tree. This is a specification of the selected derivation, not an instruction to enumerate parses. It makes a plain `g = name` a TypeRule and `(name)` a parenthesized type, while `(name,)` can be a nested group. A GroupRule using Set whose body would select TypeRule, or an Entry::Nested whose body would select Entry::Value, is an invalid authored shape, not silently converted. An authored shape must admit a grammar spelling whose selected derivation returns that shape. A printer must preserve that derivation, including token separators where adjacency would change it; adjacent Major and parenthesized entries must not become a tagged term. This is a structural representability condition, not a byte mapping or a prescribed render/reparse routine. The choice is grounded in structural round trips (`def:cddl:round-trip-guarantees`), not in resolving whether a referenced declaration denotes a type or a group.

**Notation (Model examples)** · `ntn:cddl:model-examples` In the correspondence table, constructors use schema field order, `_` denotes None, a present non-option value in an option slot denotes Some, and `[]` is a sequence. Qualified variant names may omit their enum when unique. `N(s)` abbreviates `Term::Name(s, _)`, `I(s)` abbreviates `Term::Literal(Literal::Integer(s))`, `S(s)` abbreviates `Term::Literal(Literal::Text(s))`, `T(x)` is `Type([Type1(x, _)])`, `E(x)` is `Entry::Value(_, _, T(x))`, and `G(x, ...)` is `Group([Choice([Item(x, false), ...])])`. `R(n, x)` is `Rule::TypeRule(n, _, Set, T(x))`. `D(r, ...)` is `Cddl([r, ...], [])`, `TF(x)` is `TypeFragment(T(x), [])`, and `GF(g)` is `GroupFragment(g, [])`. Strings in these displays use JSON quoting solely to denote exact Unicode strings; JSON is not the native format. No model is inferred from an application type or an unspecified macro.

**Table (Grammar correspondence)** · `tab:cddl:grammar-correspondence` These models and illustrative grammar spellings specify reading correspondence and model round trips, not mandatory output bytes. JSON quoting denotes each example string.

|Grammar case|Model|Illustrative text|
|------------|-----|-----------------|
|C01: `cddl`, `rule`, `assignt`, `genericparm`|`D(TypeRule("f", ["A", "B"], Extend, T(N("A"))))`|`"f<A, B> /= A\n"`|
|C02: `rule`, `assigng`, `grpent`|`D(GroupRule("g", _, Extend, E(N("tstr"))))`|`"g //= tstr\n"`|
|C03: `type`, `type1`, `rangeop`|`TypeFragment(Type([Type1(I("1"), Range(false, I("3"))), Type1(I("5"), Range(true, I("9")))]), [])`|`"1 .. 3 / 5 ... 9\n"`|
|C04: `type1`, `ctlop`|`TypeFragment(Type([Type1(N("tstr"), Control("regexp", S("\"[A-Z]+\"")))]), [])`|`"tstr .regexp \"[A-Z]+\"\n"`|
|C05: `type2`, `genericarg`|`TF(Term::Name("f", [Type1(N("tstr"), _), Type1(I("1"), Range(false, I("3")))]))`|`"f<tstr, 1 .. 3>\n"`|
|C06: `type2` parenthesized, array and map|`TF(Parenthesized(T(Array(G(E(Map(G())))))))`|`"([{}])\n"`|
|C07: `type2` unwrap and named enumeration|`TypeFragment(Type([Type1(Unwrap("f", [Type1(N("tstr"), _)]), _), Type1(EnumeratedName("g", _), _)]), [])`|`"~f<tstr> / &g\n"`|
|C08: `type2` inline enumeration|`TF(Enumerated(G(E(N("tstr")))))`|`"&(tstr)\n"`|
|C09: `type2` tagged, major/ai, any|`TypeFragment(Type([Type1(Tagged("0x18", T(N("tstr"))), _), Type1(Major("2", "0"), _), Type1(Any, _)]), [])`|`"#6.0x18(tstr) / #2.0 / #\n"`|
|C10: `group`, `grpchoice`, `optcom`|`GF(Group([Choice([]), Choice([Item(E(N("tstr")), true)]), Choice([])]))`|`"// tstr, //\n"`|
|C11: `grpent` nested group|`GF(G(Nested(_, Group([Choice([Item(E(N("tstr")), true)])]))))`|`"(tstr,)\n"`|
|C12: `memberkey` bare and literal colon|`GF(G(Value(_, Key::Bare("a"), T(N("int"))), Value(_, Key::Literal(Literal::Text("\"b\"")), T(N("tstr")))))`|`"a: int \"b\": tstr\n"`|
|C13: `memberkey` arrow and cut|`GF(G(Value(_, Arrow(Type1(N("int"), _), true), T(N("tstr")))))`|`"int ^ => tstr\n"`|
|C14: `occur`|`GF(G(Value(Optional, _, T(N("a"))), Value(OneOrMore, _, T(N("b"))), Value(Repeat("0x1", "3"), _, T(N("c"))), Value(Repeat(_, _), _, T(N("d")))))`|`"? a + b 0x1*3 c * d\n"`|
|C15: `value`, `number`, `text`, `bytes`|`TypeFragment(Type([Type1(I("-0xA"), _), Type1(Term::Literal(Literal::Float("0x1.fp+2")), _), Type1(S("\"a\\n\""), _), Type1(Term::Literal(Literal::Bytes("h'0a'")), _)]), [])`|`"-0xA / 0x1.fp+2 / \"a\\n\" / h'0a'\n"`|
|C16: `S`, `COMMENT`, fragment head and tail|`TypeFragment(T(N("tstr")), [Comment("0", " head"), Comment("1", " tail")])`|`"; head\ntstr ; tail\n"`|
|C17: `cddl` with `COMMENT`, `assignt` and `assigng` ordinary assignment|`Cddl([R("t", N("int")), GroupRule("g", _, Set, Value(_, Key::Bare("a"), T(N("int"))))], [Comment("0", " head")])`|`"; head\nt = int\ng = a: int\n"`|

**Verification (Schema correspondence controls)** · `verif:cddl:schema-correspondence` Show both directions for each row of (`tab:cddl:grammar-correspondence`) through actual Serialize/Deserialize, not merely a private AST: reading its illustrative text yields its model, and printing its model yields text that reads back to that model. Refuse `GroupRule("g", _, Set, T(N("x")))` as a wrong body category and `GroupRule("g", _, Set, E(N("x")))` as an ambiguous shape; accept its explicit TypeRule representative. Refuse `Nested(_, G(E(N("x"))))` where the selected entry is a parenthesized type; accept the comma-bearing nested example. Distinguish no generic list from a nonempty one, reject a present empty one, distinguish an empty Choice from an empty choice list, and distinguish absent/trailing/inter-entry commas. Test missing, unknown, duplicate and reordered event fields, wrong variants and every invalid leaf category. These controls are required evidence for (`dec:cddl:finished-model`), not a claim that an implementation has passed them.

**Decision (Serde completion)** · `dec:cddl:serde-completion` Native Serialize/Deserialize success establishes the same finished model or complete text as the corresponding convenience entry. Supplied trait callbacks are identified as supplied-code dependencies, with Q13 where applicable in (`tab:execution:question-catalogue`); they are not silently treated as fixed library model traversal. The ordinary explicit-model route is independently usable without application callbacks. The Serde route is entered like any other entry: a read or print description names the Serde format as its route and runs under one allowance (`def:operation:entry`); a Serde function called without an allowance uses the entry family's default and returns the whole attempt in its error, with exhaustion distinct from a format error (`inv:execution:exhaustion-cannot-masquerade-as-completion`). Independently requested printing of a held model is this accounted entry unless (`open:cddl:held-model-qualification`) qualifies a plain offering; a qualified plain call needs no allowance.

**Decision (Separate source and rendering)** · `dec:cddl:source-and-rendering` A read result retains exact original bytes independently of its parsed model. Locations are byte intervals in that source and distinguish source positions from authored model coordinates. A printer returns a new text artifact. Editing a model neither edits the retained source nor transfers its identity to printed text, as required by (`rule:cbor:native-serde-for-explicit-cddl-values`) and (`rule:documents:exact-cddl-text-body`).

**Decision (Normalized layout)** · `dec:cddl:normalized-layout` Print UTF-8 with LF line endings, each top-level rule beginning on its own line and a final LF. Preserve lexical leaves verbatim. Use a single space around assignment, alternatives, range and control operators and after commas, and no space immediately inside delimiters; place required token separators where adjacency would change lexing. Preserve optional punctuation. At a comment anchor, emit the semicolon and exact body on a line ending in LF, separating preceding syntax so the comment cannot absorb it; subsequent syntax resumes at that same grammar gap. Head comments precede the first rule. When an authored model is published, this printing is its exact body and so fixes its name (`rule:cbor:native-serde-for-explicit-cddl-values`), (`rule:documents:exact-cddl-text-body`); the layout must therefore determine every byte for a given model. It is not semantic canonicalization, and its completion is open in (`open:cddl:printing-mapping`).

**Definition (Round-trip guarantees)** · `def:cddl:round-trip-guarantees` Printing a finished model and reading that text produces an equal model under (`def:cddl:logical-model-equality`). Reading accepted text and printing its model yields normalized text whose next read/print is byte-identical. These promises cover comments and fragments as well as complete documents. Source byte identity is a separate relationship and never follows from model equality.

## Complete operations · `sec:cddl:operations`

**Decision (Syntax entries)** · `dec:cddl:syntax-entries` Read, author, interpret a selected literal, print and explicitly copy are resident purposes. Their descriptions and execution follow (`dec:operation:description`) and (`def:operation:entry`); syntax does not define another driver or return protocol. The spellings below illustrate descriptions, not qualified Rust signatures.

**Table (Syntax questions)** · `tab:cddl:entry-questions` Q identifiers refer to (`tab:execution:question-catalogue`), including its coverage and refusal boundaries.

|Description and inputs|Useful result|Admitted questions|
|----------------------|-------------|------------------|
|`Cddl.read(source)` with complete immutable bytes and document root|Complete model, exact source and located syntax findings|Q1.|
|`TypeFragment.read(source)` or `GroupFragment.read(source)`|Complete selected fragment; trailing input is checked|Q1.|
|`Cddl.build(model)` or fragment authoring with explicit native fields|Finished model, or located model-shape finding|Q24 for the native model, then Q1 for its model/syntax certification (`dec:execution:question-measure-discovery`).|
|Selected literal read with complete spelling and lexical category|Exact integer/text/byte value or located unsupported interpretation|Q1, including complete decoding.|
|`syntax.print()` with held finished model|Complete normalized text|Q7 for the accounted case; independent classification and signature remain (`open:cddl:held-model-qualification`)|
|Explicit copy of held model or retained bytes|Independent requested resident copy|Q7 for the accounted case; independent classification and signature remain (`open:cddl:held-model-qualification`)|
|Contract preparation using raw source or a held model|Prepared selected contract, owned by document preparation|Q1 for raw source, or Q24 then Q1 for a model, then Q2 (`tab:execution:question-inclusion`); the syntax owner supplies the source/model relationship.|
|Delivery of printed bytes through (`dec:adapters:delivery-service`)|Delivery evidence|Q23 with supplied-code composition Q13.|

**Decision (Syntax diagnostics)** · `dec:cddl:syntax-diagnostics` Local findings distinguish invalid text, invalid authored model and unsupported literal interpretation. A source finding names the actual source interval and grammar expectation; a model finding names its structural coordinate. A valid but unresolved reference is not a parser error. Operational endings remain those of (`def:operation:entry`), not additional syntax failures.

## Preparation joins and qualification · `sec:cddl:joins`

**Decision (Preparation handoff)** · `dec:cddl:preparation-handoff` The syntax owner supplies ordered declarations, reference coordinates, generic syntax, original source, model locations and exact literal interpretations. The preparation owner supplies selected roots, contract-head agreement, reference resolution and supported semantic interpretation under (`rule:cbor:runtime-descriptions`) and (`rule:cbor:selected-root-evaluation`). Resolution is a derived view, not a mutation of syntax equality. An ordinary preparation entry composes these responsibilities without requiring callers to preserve a chain of intermediate handles. SDL and native CBOR consume meaning through their own owners; this package acquires no dependency on either.

**Open Question (Resolution judgments)** · `open:cddl:resolution-judgments` Duplicate-definition, augmentation, prelude-shadowing, socket and generic-arity judgments require a statement-by-statement grounding in the adopted grammar or repository decisions before the preparation interface specifies their results. Syntax preserves the relevant distinctions now. A resolver algorithm alone settles none of these judgments; the contract-preparation design owner must supply the grounds and supported cases. Grounds are sought first in RFC 8610 itself, the grammar target of (`dec:cddl:complete-syntax-domain`), including its sockets, generic parameters, augmentation and prelude.

**Verification (Native syntax qualification)** · `verif:cddl:native-syntax-qualification` Exercise every family in (`tab:cddl:syntax-families`) through explicit construction and parsing, including empty groups, generics, augmentations, cuts, open controls, large literal spellings and nested fragments. Compare against independently sourced grammar examples, not merely parser/printer agreement. Verify model round trips and normalized fixed points and compare printed bytes for every family with fixed expected bytes, exact retained source after printing, comments at every permitted gap, rejected malformed event shapes, trailing input and authored ambiguity. Exercise the operation entries with actual admission refusals and retained findings; successful text tests alone do not qualify their operation binding.

**Open Question (Resident accounting provider)** · `open:cddl:resident-provider` Placement remains with (`open:operation:detached-provider`) and (`open:execution:question-placement`). This facility needs a usable resident default and independent lower-package use. Qualification must demonstrate that binding in the real dependency graph before the resident entries are called ready.

**Open Question (Complete printing mapping)** · `open:cddl:printing-mapping` The layout does not yet fix spacing after occurrence indicators, around member-key separators, inside generic parameter and argument lists, or around tags, unwrapping, group-to-choice conversion and cuts, so two printers could print one model differently and give one authored contract two names. The syntax design owner must complete the mapping with expected bytes for each family of (`tab:cddl:syntax-families`). Whether the mapping takes an identified edition, as SDL printing does under (`rule:graphql:edition-identified-canonical-sdl-printing`), is decided by the syntax design owner with the complete mapping; an edition so taken is zero before the stable release, from which a changed mapping takes a new edition (`dec:transport:stable-identities`), and its label is allocated in (`tab:transport:wire-identifier-suffix-table`), as the printer edition's is. Publishing a contract from an authored model, and the route of (`ex:cddl:contract-authoring`), wait for the complete mapping.

**Open Question (Floating literal interpretation)** · `open:cddl:float-literal-interpretation` Exact interpretation of CDDL floating literals, and their count in the contract measure edition (`dec:execution:question-contract-measure`), are not specified. The syntax design owner specifies the interpretation and Account the measure; reading a floating literal's value, and contracts that apply one, wait for both.

**Open Question (Held-model qualification)** · `open:cddl:held-model-qualification` The syntax owner must classify independent structural comparison, copying of held models or retained bytes, and printing of held finished models against (`def:execution:plain-held-value-operations`) and (`rule:execution:plain-value-extent`). Before offering each as plain, publish its supported representations, its complete bound under (`rule:execution:plain-value-extent`), including logical occurrences, output, temporary storage and cleanup, and a fitting signature, fallible where the operation allocates its result. An operation not offered as plain remains its accounted entry or is not offered. Qualified independent plain calls need no allowance; work inside an accounted question remains covered by that question, including Q7 where its catalogue admits output or copying. No concrete plain implementation is qualified here, and arbitrary supplied interpretation or formatter callbacks are not thereby result receivers. This holds the CDDL syntax part of (`open:cbor:held-value-operations`).

**Open Question (Source fault witness)** · `open:cddl:source-fault-witness` CDDL syntax selects the single octet offset and expectation a malformed-source finding states among several parser expectations (`dec:cddl:syntax-diagnostics`). Until then its report rows carry no diagnostic (`open:evidence:wire-diagnostic-vocabulary`).
