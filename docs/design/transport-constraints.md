# Transport constraints · `spec:constraints:transport-constraints-design`

**Document (Scope)** · `guide:constraints:transport-constraints-scope` This design specifies data-bound relational obligations for selected CDDL contracts: what authors write, preparation, operand interpretation and located findings. Construction and exact reading use the same obligations. Foundation owns selected-root judgments and complete subjects; this facility owns descriptor extraction and expression meaning (`rule:cbor:bound-constraint-extensions`), (`dec:constraints:foundation-position-binding`).

## Authoring and preparation · `sec:constraints:constraint-authoring`

**Decision (Descriptor carriage)** · `dec:constraints:descriptor-cddl-carriage` Attach a descriptor as the operand of the library `.pn` control at the CDDL value position it constrains. Its vocabulary is `io.github.siedelweber.pntransport.constraints`, edition zero (`rule:documents:namespace-allocation`), (`[CONCEPT-dec:transport:identifier-meaning]`). This is a library extension, not a claim that the token registers a public CDDL operator. The descriptor stays inside the exact contract source; changing its source changes that source even where extraction yields equal data. A direct selected-root request discovers only controls in its selected closure (`def:cbor:foundation-prepared-selection`), (`dec:cbor:foundation-preparation-scope`). To combine a standard control with `.pn`, use a named intermediate: `title = tstr .regexp "[A-Za-z ]+"`, then `checked-title = title .pn checks`.

**Definition (Literal reading)** · `def:constraints:descriptor-literal-reading` Extract one data value from a singleton CDDL literal expression: integer, text, bytes, Boolean, null or a fixed array of those values, with acyclic literal aliases. Array labels have no data meaning. Parentheses around an otherwise admitted literal expression are transparent to extraction; retained parentheses remain part of its source coordinates (`rule:evidence:wire-descriptor-witness-operands`), (`verif:evidence:wire-descriptor-witness-vectors`). Parenthesized groups of array entries are excluded, including singleton groups distinguished from parenthesized types by (`dec:cddl:unambiguous-model`); grouping is transparent only around an admitted literal expression. Occurrence ranges, alternatives, maps, tags, controls, computed expressions, generic applications and unresolved names are excluded from this literal subset. Use the syntax owner's decoded literals, preserving exact source and alias-use/definition coordinates. The subset constrains the descriptor operand, not ordinary application values (`def:cbor:foundation-prepared-selection`), (`rule:cbor:bound-constraint-extensions`). Literal and coordinate supply follows (`dec:cddl:preparation-handoff`).

**Definition (Natural constants)** · `def:constraints:descriptor-natural-spelling` An ordinary unsigned literal represents a natural within its CBOR argument range; wider constants use `["nat", bytes]`, where bytes are a nonempty unsigned big-endian magnitude with no leading zero and a value greater than 18446744073709551615. Values at or below that bound, including zero, use only the ordinary unsigned literal. Each natural therefore has one form in the data extracted under (`def:constraints:descriptor-literal-reading`), however its CDDL literals are spelled; any other form is an invalid contract at static preparation (`def:constraints:descriptor-static-types`). Widths are positive and bit indices for fixed-width bytes are strictly less than eight times the width. These are mathematical conditions, without a machine-integer limit. Text and byte literals retain decoded content without normalization (`dec:cbor:foundation-extent-evidence`).

**Listing (Descriptor data grammar)** · `listing:constraints:descriptor-edition-zero-cddl` The grammar defines descriptor data, not the application contract. Its static conditions and semantic operators are specified below (`def:constraints:descriptor-literal-reading`).

```cddl
descriptor = [vocabulary, 0, ? bindings, obligations]
vocabulary = "io.github.siedelweber.pntransport.constraints"
bindings = ["bindings", * binding]
binding = branch-binding / relation-role-binding
relation-role-binding = ["association-role", local-id, local-id, local-id]
branch-binding = ["label-branches", local-id, target, [1* arm-label]]
target = ["at", path] / ["type", type-name]
arm-label = [local-id, arm-selector]
arm-selector = ["array-arity", natural]
             / ["leading-bytes", bstr]
             / ["leading-byte-set", [1* bstr]]
obligations = ["all", 1* check]
check = ["check", local-id, predicate]

predicate = check
          / ["true"] / ["false"]
          / ["all", * predicate] / ["or", * predicate]
          / ["not", predicate] / ["iff", predicate, predicate]
          / ["when", predicate, predicate]
          / ["eq", term, term] / ["lt", number, number]
          / ["le", number, number] / ["gt", number, number]
          / ["ge", number, number]
          / ["present", position] / ["bit", position, natural]
          / ["bytes-bit", position, byte-order, width, natural]
          / ["bytes-empty", position] / ["collection-empty", collection]
          / ["composite-empty", [1* predicate]]
          / ["extent-count", claim, collection]
          / ["extent-length", claim, position]
          / ["unique-alternative", position]
          / ["each", collection, predicate] / ["some", collection, predicate]
          / ["some-over", [1* collection], predicate]
          / ["for-type", type-name, predicate]
          / ["order", collection, path, comparator, order-mode]
          / ["unique", collection, path, comparator]
          / ["set", set-mode, collection, path, collection, path, comparator]
          / ["zip-equal", collection, path, collection, path, comparator]
          / ["predicate", identifier, uint, literal-data, [* position]]

term = number / ["literal", tstr / bstr / bool / nil]
     / ["value", position] / ["selected-alternative", local-id]
number = natural / ["uint", position] / ["count", collection]
       / ["bytes-length", position] / ["prefix", grammar, position]
       / ["bytes-uint", position, byte-order, width]
claim = ["uint", position] / ["prefix", grammar, position]
      / ["bytes-uint", position, byte-order, width]
grammar = "uint-be-min" / "u8-tagged-le-min"
        / ["extension", identifier, uint, literal-data]
comparator = "natural" / "bytes-lex" / "text-utf8"
           / ["fixed-bytes-uint", byte-order, width]
           / ["tuple", [1* comparator]]
order-mode = "strict" / "nonstrict"
set-mode = "subset" / "disjoint" / "equal"
byte-order = "be" / "le"
width = natural
natural = uint / ["nat", bstr]

position = path / ["root", path] / ["subject", local-id, natural, path]
path = [* path-step]
path-step = natural / ["key", key] / ["tag"]
key = uint / nint / tstr / bstr / bool / nil
collection = position / ["keys", position] / ["values", position]
           / ["subjects", local-id]
literal-data = uint / nint / tstr / bstr / bool / nil / [* literal-data]
local-id = tstr .regexp "[a-z][a-z0-9-]*"
type-name = tstr
identifier = tstr .regexp "[a-z0-9]([a-z0-9-]*[a-z0-9])?(\\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+"
```

**Definition (Static preparation)** · `def:constraints:descriptor-static-types` Check identifiers, grammar arities, expression categories, positive widths and canonical natural constants before instance checking. Check IDs and binding IDs are separately unique within a descriptor; labels are unique within a branch binding. An unknown vocabulary, edition, operator, grammar or comparator is unsupported with its identity retained. A known operator with invalid arity, a noncanonical natural constant (`def:constraints:descriptor-natural-spelling`), a cyclic literal alias or an impossible expression category is an invalid contract. Position-dependent kind mismatch remains an instance operand failure. Preparation uses Foundation's selected root and retains the use position independently of an alias definition (`dec:cbor:foundation-preparation-scope`), (`dec:constraints:foundation-position-binding`).

**Decision (Complete use)** · `dec:constraints:descriptor-entry-use` The author prepares the selected contract or supplies it directly to construction/read; no separate descriptor owner must be assembled. An independent relationship request uses Foundation's supplied association entrance (`dec:cbor:foundation-association-entry`), supplying the complete checked referring subject and its retained prepared selection, one selected relation requirement from that selection, and one supplied role-evidence roster; how that requirement's declaration is supplied remains unspecified under (`open:composition:foundation-relation-entrance`). General membership checking retains the two input roles of (`def:cbor:foundation-judgment-inputs`); it does not take that roster. Descriptor preparation follows (`dec:cbor:foundation-preparation-scope`); support and retention follow (`dec:operation:support`) and (`dec:operation:evidence-ownership`).

## Positions and interpretation · `sec:constraints:constraint-positions`

**Definition (Paths and scope)** · `def:constraints:descriptor-paths` An empty path denotes the current value. A natural step selects an array ordinal; a key step selects the value of the unique map entry whose key equals that exact typed key under the presentation equality of (`dec:cbor:plain-native-operations`), so encoding heads and chunking do not distinguish keys; a tag step selects the tagged content. A root position starts at the value to which this descriptor is attached, unchanged inside member quantifiers. Missing final members are absent; an incompatible intermediate container is operand failure. More than one matching entry is operand failure, even when their values agree, rather than absence or selection of the first or last entry. The failure belongs to the map at that step and propagates under (`def:constraints:descriptor-truth-and-locations`). Requiring a unique match avoids making a key path choose an occurrence that its key does not identify; retained-order traversal of all entries remains available through (`def:constraints:descriptor-collections`). Null and empty values remain present. Paths do not decode opaque bytes or acquire referenced subjects (`rule:cbor:bound-constraint-extensions`), (`dec:cbor:foundation-evidence-binding`). Native occurrence order and coordinates come from (`dec:cbor:native-observations`); retained byte views use (`def:cbor:native-encoding-views`).

**Definition (Collections and occurrences)** · `def:constraints:descriptor-collections` A collection position selects an array; keys and values select a map's corresponding members in retained order. Quantifier bodies use each selected member as current while preserving the attached root. Type-based scope selects occurrences established by the chosen contract interpretation, not fields with a matching spelling. The resolved type must identify one instantiated selection; ambiguity requires an explicit alias. Selected-arm dependencies form an acyclic dependency relation: an obligation cannot rely on its own unresolved branch to establish that branch (`dec:cbor:foundation-candidate-controls`).

**Definition (Arm labels)** · `def:constraints:descriptor-arm-labels` A branch binding labels distinct statically identified alternatives of its target. Array arity and leading-byte selectors identify declared array arms; their selector sets must be disjoint and every requested label must identify one arm. Labels are exposed only after unique interpretation, not by inspecting a discriminator before candidate controls. An absent target supplies no selected label; zero occurrences of a type supplies no invented occurrence. An unsupported labeling scheme does not by itself change ordinary union membership (`def:cbor:foundation-membership-and-selection`).

## Operator meanings · `sec:constraints:constraint-operators`

**Table (Scalar and extent operators)** · `tab:constraints:descriptor-scalar-operators` Each operator's Definition preserves mathematical values and exact byte subjects under (`rule:cbor:bound-constraint-extensions`), (`dec:cbor:foundation-extent-evidence`), with prefix grammars from (`tab:constraints:descriptor-prefix-grammars`). Each row cites its complete Definition; the table indexes those statements by Operator.

|Operator|Definition|
|--------|----------|
|uint|(`def:constraints:descriptor-scalar-operators-uint`)|
|value; literal|(`def:constraints:descriptor-scalar-operators-value-literal`)|
|count; bytes-length|(`def:constraints:descriptor-scalar-operators-count-bytes-length`)|
|bytes-uint|(`def:constraints:descriptor-scalar-operators-bytes-uint`)|
|eq|(`def:constraints:descriptor-scalar-operators-eq`)|
|lt; le; gt; ge|(`def:constraints:descriptor-scalar-operators-natural-comparisons`)|
|bit|(`def:constraints:descriptor-scalar-operators-bit`)|
|bytes-bit|(`def:constraints:descriptor-scalar-operators-bytes-bit`)|
|prefix|(`def:constraints:descriptor-scalar-operators-prefix`)|
|extent-count; extent-length|(`def:constraints:descriptor-scalar-operators-extent-claims`)|

**Definition (Scalar operator: uint)** · `def:constraints:descriptor-scalar-operators-uint` Operator: uint. Meaning: Read an ordinary unsigned integer, without stripping tags. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: value; literal)** · `def:constraints:descriptor-scalar-operators-value-literal` Operator: value; literal. Meaning: Read or supply an unsigned integer, bytes, text, Boolean or null; no implicit serialization of other kinds. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: count; bytes-length)** · `def:constraints:descriptor-scalar-operators-count-bytes-length` Operator: count; bytes-length. Meaning: Actual collection cardinality or byte payload length. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: bytes-uint)** · `def:constraints:descriptor-scalar-operators-bytes-uint` Operator: bytes-uint. Meaning: Interpret exactly the declared positive width in the declared byte order as a magnitude; retain every original byte. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: eq)** · `def:constraints:descriptor-scalar-operators-eq` Operator: eq. Meaning: Mathematical natural equality; exact byte/text equality; Boolean/null equality within kind. Different kinds compare false. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: lt; le; gt; ge)** · `def:constraints:descriptor-scalar-operators-natural-comparisons` Operator: lt; le; gt; ge. Meaning: Exact natural comparisons without rounding or saturation. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: bit)** · `def:constraints:descriptor-scalar-operators-bit` Operator: bit. Meaning: Test the unsigned integer's bit, least significant first; indices above significant width yield false. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: bytes-bit)** · `def:constraints:descriptor-scalar-operators-bytes-bit` Operator: bytes-bit. Meaning: Test an in-width bit of the declared-width byte magnitude in its declared order; bit zero is least significant. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: prefix)** · `def:constraints:descriptor-scalar-operators-prefix` Operator: prefix. Meaning: Decode the entire field under the selected prefix grammar; require consumed length equal to field length. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Definition (Scalar operator: extent-count; extent-length)** · `def:constraints:descriptor-scalar-operators-extent-claims` Operator: extent-count; extent-length. Meaning: Compare an input-carried magnitude claim with actual input content. Greater is malformed unbacked extent; smaller is nonconformance; equal holds. A computed constant compared by eq is ordinary truth, not a declared extent. Grounding and scope follow (`tab:constraints:descriptor-scalar-operators`).

**Table (Whole-field prefix languages)** · `tab:constraints:descriptor-prefix-grammars` These explicit languages implement the prefix obligations required by (`rule:cbor:bound-constraint-extensions`). They describe accepted bytes, not a decoding algorithm; findings for spellings outside them follow (`def:constraints:descriptor-prefix-reading`). Each row cites its complete Definition; the table indexes those statements by Grammar.

|Grammar|Definition|
|-------|----------|
|uint-be-min|(`def:constraints:descriptor-prefix-grammars-uint-be-min`)|
|u8-tagged-le-min|(`def:constraints:descriptor-prefix-grammars-u8-tagged-le-min`)|
|extension|(`def:constraints:descriptor-prefix-grammars-extension`)|

**Definition (Prefix grammar: uint-be-min)** · `def:constraints:descriptor-prefix-grammars-uint-be-min` Grammar: uint-be-min. Accepted spelling: Nonempty unsigned big-endian magnitude. Zero is one zero octet; other values start nonzero. Empty is truncated; longer leading-zero forms are nonminimal. Grounding and scope follow (`tab:constraints:descriptor-prefix-grammars`).

**Definition (Prefix grammar: u8-tagged-le-min)** · `def:constraints:descriptor-prefix-grammars-u8-tagged-le-min` Grammar: u8-tagged-le-min. Accepted spelling: 00–fc is the complete one-octet value. fd, fe and ff require exactly 2, 4 and 8 little-endian octets, with minimum values 253, 65536 and 4294967296 respectively. Grounding and scope follow (`tab:constraints:descriptor-prefix-grammars`).

**Definition (Prefix grammar: extension)** · `def:constraints:descriptor-prefix-grammars-extension` Grammar: extension. Accepted spelling: An identified admitted grammar and literal configuration determine the complete accepted set and exact magnitude/consumed-length result. Grounding and scope follow (`tab:constraints:descriptor-prefix-grammars`).

**Definition (Prefix findings)** · `def:constraints:descriptor-prefix-reading` Missing required bytes are malformed; complete nonminimal or trailing spellings are nonconforming. Unknown grammar support is unsupported. Prefix interpretation does not authorize an allocation from the claimed magnitude; actual backing remains Foundation's extent obligation (`dec:cbor:foundation-extent-evidence`), (`tab:constraints:descriptor-prefix-grammars`).

**Table (Logic and scope)** · `tab:constraints:descriptor-logical-operators` Semantic evaluation selects truth and diagnostics as each operator's Definition states; it does not prescribe an implementation trace (`rule:cbor:bound-constraint-extensions`). Presence, absence and operand failure follow (`def:constraints:descriptor-paths`), member order and type scope (`def:constraints:descriptor-collections`), and branch labels (`def:constraints:descriptor-arm-labels`). Each row cites its complete Definition; the table indexes those statements by Operator.

|Operator|Definition|
|--------|----------|
|check|(`def:constraints:descriptor-logical-operators-check`)|
|true; false|(`def:constraints:descriptor-logical-operators-boolean-constants`)|
|all; or; not|(`def:constraints:descriptor-logical-operators-all-or-not`)|
|when; iff|(`def:constraints:descriptor-logical-operators-when-iff`)|
|present|(`def:constraints:descriptor-logical-operators-present`)|
|bytes-empty; collection-empty|(`def:constraints:descriptor-logical-operators-bytes-empty-collection-empty`)|
|composite-empty|(`def:constraints:descriptor-logical-operators-composite-empty`)|
|each; some|(`def:constraints:descriptor-logical-operators-each-some`)|
|some-over|(`def:constraints:descriptor-logical-operators-some-over`)|
|for-type|(`def:constraints:descriptor-logical-operators-for-type`)|
|unique-alternative|(`def:constraints:descriptor-logical-operators-unique-alternative`)|
|predicate|(`def:constraints:descriptor-logical-operators-predicate`)|
|selected-alternative|(`def:constraints:descriptor-selected-alternative-term`)|

**Definition (Logical operator: check)** · `def:constraints:descriptor-logical-operators-check` Operator: check. Meaning: Attach its obligation ID to the enclosed predicate's findings. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: true; false)** · `def:constraints:descriptor-logical-operators-boolean-constants` Operator: true; false. Meaning: Completed Boolean constants. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: all; or; not)** · `def:constraints:descriptor-logical-operators-all-or-not` Operator: all; or; not. Meaning: Left-to-right conjunction/disjunction to decisive truth; empty conjunction true, empty disjunction false. Not reverses only completed truth. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: when; iff)** · `def:constraints:descriptor-logical-operators-when-iff` Operator: when; iff. Meaning: When evaluates its body only for a true condition; false holds vacuously. Iff evaluates both operands and compares truth; it is not a presence guard. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: present)** · `def:constraints:descriptor-logical-operators-present` Operator: present. Meaning: Absence is false; any present value is true. Wrong intermediate kind, and more than one matching entry at a key step, remain operand failure (`def:constraints:descriptor-paths`). Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: bytes-empty; collection-empty)** · `def:constraints:descriptor-logical-operators-bytes-empty-collection-empty` Operator: bytes-empty; collection-empty. Meaning: Test actual length/cardinality of the required kind; absence is not empty. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: composite-empty)** · `def:constraints:descriptor-logical-operators-composite-empty` Operator: composite-empty. Meaning: Conjunction of the explicitly supplied nonempty list of predicates, without hidden component selection. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: each; some)** · `def:constraints:descriptor-logical-operators-each-some` Operator: each; some. Meaning: Universal/existential judgment in retained member order, empty true/false respectively. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: some-over)** · `def:constraints:descriptor-logical-operators-some-over` Operator: some-over. Meaning: Existential judgment over the listed collections in listed order, each body's current value being its member. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: for-type)** · `def:constraints:descriptor-logical-operators-for-type` Operator: for-type. Meaning: Universal judgment over established occurrences of the selected type; no occurrences holds vacuously. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: unique-alternative)** · `def:constraints:descriptor-logical-operators-unique-alternative` Operator: unique-alternative. Meaning: Require unique interpretation at the position, including candidate controls. Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Logical operator: predicate)** · `def:constraints:descriptor-logical-operators-predicate` Operator: predicate. Meaning: A supplied predicate returns completed truth or a distinct semantic failure. Under the `predicate` operator, an identifier bound to the membership role of (`dec:adapters:judgment-roles`) answers whether its whole byte operand is in the selected set; a prefix result never certifies that operand. Extension admission and binding follow (`dec:constraints:descriptor-predicate-admission`). Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Definition (Selected-alternative term)** · `def:constraints:descriptor-selected-alternative-term` Operator: selected-alternative. Meaning: A value-producing term, not a predicate; read the established label of its branch binding; never select a branch itself. For a type target, the term reads every established occurrence within the attached root, also inside a quantifier. It yields the label that all of them have, and no label where none of them has one, as with zero occurrences. Otherwise it is an invalid operand at the first occurrence, in structural coordinate order, that does not agree with the first: its label is another, or only one of the two has a label (`def:constraints:descriptor-collections`), (`def:constraints:descriptor-arm-labels`), (`def:constraints:descriptor-truth-and-locations`). Grounding and scope follow (`tab:constraints:descriptor-logical-operators`).

**Decision (Truth and prescribed suppliers)** · `dec:constraints:descriptor-truth-account-separation` The logical tables determine semantic truth and diagnostic relevance. Supplied-operator occurrence selection belongs to (`dec:execution:question-operator-set`); neither a guard's result nor evaluator short-circuiting changes that contract. A supplied placement incompatible with that occurrence rule cannot be advertised as a supported whole judgment. This preserves the distinction between an unneeded semantic finding and the prescribed operation (`tab:constraints:descriptor-logical-operators`). Preparation identifies such a placement — a supplied operator at a position that exists only under an interpretation, union arm or extent that a supplied answer selects — and reports the selection unsupported for the whole-judgment form; placements under guards or quantifiers over structurally established positions are compatible.

**Definition (Comparators)** · `def:constraints:descriptor-comparators` Natural accepts only untagged unsigned integers and compares exact unsigned magnitudes; bytes-lex accepts only byte strings and text-utf8 only text strings, comparing their payload octets and UTF-8 octets respectively as unsigned octet sequences lexicographically, with a proper prefix smaller and no normalization. Fixed-bytes-uint accepts only byte strings of the declared width, interpreted as unsigned magnitudes in the declared byte order; tuple accepts only arrays with the arity and component sorts of its explicit comparator list. No comparator strips a tag, so a tagged value has none of these sorts. Tuple comparator (`def:constraints:descriptor-tuple-comparator`). Validate every selected operand's comparator sort (`rule:cbor:bound-constraint-extensions`); a mismatch is an invalid operand reported under (`def:constraints:descriptor-truth-and-locations`).

**Definition (Tuple comparator)** · `def:constraints:descriptor-tuple-comparator` Tuple compares components lexicographically using its explicit comparator list and matching tuple arity. Under the sort validation of (`def:constraints:descriptor-comparators`), an early difference cannot hide an ill-typed later component.

**Table (Collection relations)** · `tab:constraints:descriptor-relation-operators` Projection paths are relative to each member and retain original subject locations. No relation sorts or rewrites input (`def:constraints:descriptor-comparators`). Each row cites its complete Definition; the table indexes those statements by Operator.

|Operator|Definition|
|--------|----------|
|order|(`def:constraints:descriptor-relation-operators-order`)|
|unique|(`def:constraints:descriptor-relation-operators-unique`)|
|set subset/disjoint/equal|(`def:constraints:descriptor-relation-operators-set-relations`)|
|zip-equal|(`def:constraints:descriptor-relation-operators-zip-equal`)|

**Definition (Collection relation: order)** · `def:constraints:descriptor-relation-operators-order` Operator: order. Meaning: Adjacent projected members increase strictly or nonstrictly as selected; empty and singleton collections hold. Grounding and scope follow (`tab:constraints:descriptor-relation-operators`).

**Definition (Collection relation: unique)** · `def:constraints:descriptor-relation-operators-unique` Operator: unique. Meaning: No two projected members compare equal; empty and singleton collections hold. Grounding and scope follow (`tab:constraints:descriptor-relation-operators`).

**Definition (Collection relation: set subset/disjoint/equal)** · `def:constraints:descriptor-relation-operators-set-relations` Operator: set subset/disjoint/equal. Meaning: Compare projected equivalence classes, ignoring repeated membership; subset requires each left class on the right, disjoint forbids overlap, equal requires both inclusions. Grounding and scope follow (`tab:constraints:descriptor-relation-operators`).

**Definition (Collection relation: zip-equal)** · `def:constraints:descriptor-relation-operators-zip-equal` Operator: zip-equal. Meaning: Equal cardinalities and comparator equality at each corresponding ordinal; retains multiplicity and order. Grounding and scope follow (`tab:constraints:descriptor-relation-operators`).

**Definition (Located results)** · `def:constraints:descriptor-truth-and-locations` Findings retain obligation ID, descriptor use and definition coordinates where distinct, operator and actual value/subject positions. Completed false is distinct from invalid operand, malformed extent, unsupported meaning or unavailable evidence. A reached non-Boolean failure propagates through logic and cannot become false or be inverted into success, except that inside a union arm it is that arm's completed refusal under (`dec:cbor:foundation-candidate-controls`). Diagnostics select the first decisive witness in the semantic order: written operand order for logic, retained member order for quantifiers and relations, and structural coordinate order for `for-type` occurrences. The decisive predicate of a completed false is, for `check`, that of its enclosed predicate; for `all` and `composite-empty`, that of the first false operand; for `when`, that of its body; for `each` and `for-type`, that of the body at the first member or occurrence whose body is false, with that member current; any other false predicate, including `or`, `some`, `some-over`, `not` and `iff`, is its own decisive predicate. A finding retains the IDs of the checks enclosing its decisive predicate, outermost first, and the source interval of that predicate's expression. The witness of `order` is the first adjacent pair that fails; of `unique`, the first member equal to an earlier member, with the earliest such member; of `set` subset, the first left member whose class is absent on the right; of `set` equal, that subset witness, else the first right member whose class is absent on the left; of `set` disjoint, the first left member whose class occurs on the right, with the first such right member; of `zip-equal`, the two cardinalities when they differ, else the first unequal ordinal. A comparator sort failure is reported at the first ill-typed operand in retained order and replaces any truth witness of that relation. For `set` and `zip-equal` that order takes the left collection's members before the right's, and the ill-typed operand is a member's projected value, not a component within it. Several `.pn` uses reached in one value report in the structural coordinate order of their positions, and uses at one position in source order, or, for an authored model without source, in model occurrence order under (`def:operation:occurrence-model-field`), (`def:operation:occurrence-model-item`), (`def:operation:occurrence-model-variant`), (`def:operation:occurrence-coordinates`) and (`def:cddl:event-schema`), without inventing source offsets; a skipped body supplies no content finding. Common operation endings and retained evidence use (`def:cbor:foundation-located-judgment`), (`dec:operation:evidence-ownership`). Their report representation is (`rule:evidence:wire-descriptor-witness-operands`). In a selected examination conformance finding, these descriptor results are evidence of that finding, not further examination findings; their dispositions, enclosing check IDs, decisive predicates and witnesses, operand positions and the order of uses remain retained. Their merge with structural evidence follows (`rule:evidence:records-conformance-evidence-order`); a check ID, descriptor use or witness supplies no additional emission slot under (`rule:evidence:records-selection-emission`).

## Supplied evidence and qualification · `sec:constraints:constraint-evidence`

**Decision (Predicate and grammar admission)** · `dec:constraints:descriptor-predicate-admission` An extension identifies its meaning and edition, one literal configuration value and an ordered operand-position list. Preparation validates configuration and the declared operand arity and sorts against the selected support. Invocation checks instance operand positions and sorts before supplied code receives them, preserving located missing or incompatible operand dispositions under (`dec:adapters:judgment-roles`); a sort is a top-level kind requirement, not proof of contract conformance. Absent is not null. Logical operator: predicate (`def:constraints:descriptor-logical-operators-predicate`). A grammar returns an exact magnitude and consumed length. Membership role of the predicate operator (`def:constraints:descriptor-logical-operators-predicate`). No anonymous executable description or fallback parser is installed (`dec:operation:support`), (`dec:execution:question-suppliers`), (`def:documents:foundation-accepted-set-binding`). The service roles, binding checks and supplier admission are (`dec:adapters:judgment-roles`), (`dec:adapters:bound-service`) and (`dec:adapters:supplier-admission`); discardable supplied positions follow (`dec:adapters:judgment-binding`).

**Definition (Association operands)** · `def:constraints:descriptor-subject-operands` An association-role binding maps its descriptor-local binding ID to one requirement ID and role ID of (`dec:composition:foundation-requirement-operands`). Subjects selects that role's complete ordered roster; subject selects one member ordinal and path in its complete bound instance. Descriptor binding IDs remain unique across branch and association bindings. Missing association evidence or an out-of-range ordinal is unavailable, not an empty subject and not false under present. Absence within an available subject remains ordinary path absence. The selected sum arm and actual complete-subject origin remain part of the operand context. Recognition of these spellings offers no association entry by itself; the checked-subject entrance is (`dec:cbor:foundation-association-entry`), and raw or partially checked member entrances remain unoffered under (`open:cbor:foundation-composite-inclusion`).

**Listing (Relation role declaration grammar)** · `listing:constraints:relation-role-grammar` This grammar extends the existing descriptor literal vocabulary and reuses its local-id, natural, descriptor and obligations meanings (`listing:constraints:descriptor-edition-zero-cddl`); it declares requirements, not a serialization of live subject owners.

```cddl
relation-requirement = ["requirement", local-id, [1* relation-role], descriptor]
relation-role = ["collection-role", local-id, natural, role-maximum]
              / ["sum-role", local-id, [1* role-arm]]
role-arm = [local-id, natural, role-maximum]
role-maximum = natural / "unbounded"
```

**Decision (Relation role binding)** · `dec:constraints:relation-role-binding` Static preparation checks the declaration of (`listing:constraints:relation-role-grammar`) and resolves each association-role binding's requirement and role within the supplied requirement declaration environment. For a collection role the evidence slot is either unavailable or an established complete ordered roster, including an empty roster. For a sum role it is either unavailable or an established arm label and complete ordered roster; an undeclared supplied arm is a wrong-role association finding, not an alternative selected by trial. Duplicate supplied bindings and extra role bindings are distinct association defects under (`def:composition:foundation-association-judgment`); they are not silently merged or ignored. A supplied complete roster outside its selected cardinality is a completed association refusal, not unavailable evidence. A valid zero-cardinality roster lets subjects expose an empty collection; it invents no subject ordinal. Relational evaluation consumes only established applicable association evidence and preserves any carried refusal with requirement, role, binding and source coordinates. Existing local path absence, null and empty-value meanings remain (`def:constraints:descriptor-paths`). Supplier selection still follows (`dec:execution:question-operator-set`); these roles supply no new admission or free association check.

**Caveat (Supported evaluator domain)** · `cav:constraints:descriptor-qualified-domain` The required input-local count, prefix, section, order, uniqueness and collection relations are those of (`rule:cbor:bound-constraint-extensions`). Apply (`cav:cbor:foundation-domain-qualification`) to their recursive/generic and pattern uses. The constraint evaluator's argument must cover nested quantification, exact arithmetic and intermediate results; finite syntax alone does not establish that argument.

**Decision (Catalogue integration)** · `dec:constraints:descriptor-catalogue` Preparation participates in contract preparation (`def:execution:question-contract-preparation`) after the source/model entrances specified in (`dec:cbor:foundation-accounted-purposes-prepare-from-source`) and (`dec:cbor:foundation-accounted-purposes-prepare-from-explicit-model`). Inherent constraints are included in typed document construction (`def:execution:question-document-construction`) and typed reading (`def:execution:question-typed-reading`); request preparation, schema judgment (`def:execution:question-schema-judgment`) for default values in SDL, returned-field completion and answer consistency also absorb inherent constraints under (`dec:execution:question-inclusion-request-preparation`), (`dec:execution:question-inclusion-schema-graph-checking-service-binding`), (`dec:execution:question-inclusion-execute`) and (`dec:execution:examination-absorbed-judgments`). An independently requested supported relation is the standalone association of (`dec:cbor:foundation-association-entry`) and follows the measurement, intake and constraint-judgment (`def:execution:question-predicate-judgment`) inclusions of (`dec:execution:association-inclusion`). Supplied operators use supplied-code invocation (`def:execution:question-supplied-invocation`) as prescribed by (`dec:execution:question-operator-set`), the Definitions indexed by (`tab:execution:question-catalogue`) and the Decisions indexed by (`tab:execution:question-inclusion`). These are complete-purpose selections, not per-expression admissions.

**Caveat (Held descriptor use)** · `cav:constraints:descriptor-held-use` Descriptor inspection, binding comparison and finding copying require classification under (`[CONCEPT-def:execution:plain-held-value-operations]`) and qualification against the bounds of (`rule:execution:plain-value-extent`), with the concrete contracts of (`dec:cbor:plain-held-evidence`) within its domain and otherwise owed by (`open:cbor:foundation-held-value-qualification`); association-dependent purposes outside the checked-subject entrance of (`dec:cbor:foundation-association-entry`) also wait for (`open:composition:foundation-relation-entrance`) and (`open:cbor:foundation-composite-inclusion`).

**Verification (Focused semantic controls)** · `verif:constraints:descriptor-focused-controls` Check identical obligations on construction and received values with independent expectations: wrong root, malformed literal, duplicate ID, unknown support under a guard, absent/null/empty, zero and wide magnitudes, wrong byte width, and bits at both width boundaries. Check ordinary zero and 18446744073709551615, each in more than one numeric base, and `["nat", bytes]` with the minimal big-endian magnitude for 18446744073709551616; refuse at preparation an ordinary literal above 18446744073709551615 and `["nat", bytes]` with a zero, in-range, empty or leading-zero magnitude (`def:constraints:descriptor-natural-spelling`). Check key paths with zero, one and two matching entries, including equal-valued duplicates and equal keys with different encoding heads: a missing final key is absent, a unique match selects its value, and duplicate matches produce operand failure at the map, including under present and not, without selecting either occurrence (`def:constraints:descriptor-paths`). Prefix controls include fc, fd fd 00, fe 00 00 01 00 and ff 00 00 00 00 01 00 00 00 with their incomplete and nonminimal neighbours under (`def:testing:shared-vector-contract`), including truncated fd and nonminimal fd fc 00, and also trailing 01 00. Exercise zero/one/many alternatives, empty quantifiers, when versus iff, false versus terminal failure, comparator sort failures, repeated set members and order-sensitive zip equality. Preserve exact original bytes and source locations (`rule:cbor:bound-constraint-extensions`), (`def:constraints:descriptor-truth-and-locations`).

**Verification (Qualification and joins)** · `verif:constraints:descriptor-qualification` Supply the evaluator argument and occurrence-set controls required by (`dec:execution:question-finite-domain`), with actual retained source/operand lifetime witnesses under (`dec:operation:evidence-ownership`). Show that Constraints consumes Foundation interpretation and supplied associations rather than running another parser, fetching dependencies or invoking GraphQL resolvers. Verification of any supported subject-dependent form covers its required operands and semantics (`dec:composition:foundation-requirement-operands`), (`dec:constraints:relation-role-binding`), (`dec:constraints:descriptor-truth-account-separation`) and its entrance under (`open:composition:foundation-relation-entrance`). Offered facility findings use the designated subjects, judgment positions and per-occurrence obligation order of (`tab:operation:facility-finding-positions`); this presentation contract changes no admission or work-owner order.

**Signature (Constraints support binding)** · `sig:testing:constraints-support` In this facility’s `test_support` module under (`dec:testing:support-selection`), `ConstraintCase = TestCase<ConstraintInput, ConstraintFault, ConstraintExpected>` and `ConstraintSnapshot = Snapshot<ConstraintFault, ConstraintBoundary, ConstraintEvidence>` instantiate (`sig:testing:case-carrier`) and (`sig:testing:snapshot-carrier`) through (`dec:testing:carrier-boundary`). ConstraintInput and ConstraintExpected are defined under (`def:testing:constraints-support-records`), ConstraintBoundary and ConstraintEvidence under (`def:testing:constraints-support-observation`). The owner bindings are ConstraintControl, ConstraintObserver, ConstraintSetupError and ConstraintObservationError under (`sig:testing:support-functions`), with roster `cases()` and preparation function `prepare`. ConstraintFault is the closed enum WrongOperandRole, SupplierFailure, UnsupportedOperator, FalsePredicate. The actual exercised boundary is: evaluate invokes the actual descriptor evaluator with typed owner-local supplier controls (`verif:constraints:descriptor-focused-controls`). `inspect(predicates: &[ConstraintPredicate])` returns `Result<Inspection, ConstraintObservationError>`; the closed predicate variants are OperandBound, LocationBound, SupportBound, with their state matrix under (`def:testing:constraints-support-observation`).

**Definition (Constraints support observation and inspection)** · `def:testing:constraints-support-observation` ConstraintBoundary identifies the semantic role boundaries that the operations and controls bound by (`sig:testing:constraints-support`) reach; ConstraintEvidence retains the actual selected inputs and results at those boundaries in the corresponding owner types under (`def:testing:control-observation`). The inspection state matrix is Prepared: OperandBound and SupportBound; Held: OperandBound, LocationBound and SupportBound; Terminal: LocationBound. Each predicate checks the corresponding owner obligation cited by (`sig:testing:constraints-support`), retaining its actual location and adopted invariant in any violation under (`def:testing:owner-inspection`); the common applicability and enforcement limits follow (`dec:testing:facility-support-bindings`).

**Definition (Constraints support record fields)** · `def:testing:constraints-support-records` ConstraintInput contains the descriptor source, selected operator, exact operand roles and supplied evaluator results, with the evaluate operation. ConstraintExpected retains the expected truth and locations, expected product disposition, retained result fields, and ordered observation boundaries. A neighbour that cannot reach the requested boundary is a setup error under (`sig:testing:support-functions`). These are the owner-typed parameters of (`sig:testing:constraints-support`), using actual product values and handles under (`dec:testing:bounded-support-plans`) and independently authored expectations under (`def:testing:independent-case`).
