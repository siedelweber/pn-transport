# Constraint descriptor · `spec:constraints:descriptor-design`

**Abstract (One bound descriptor)** · `abst:constraints:descriptor-design-scope` The `.pn` control binds a finite vocabulary of declarative relationships to the exact CDDL contract. The descriptor is data inside that contract, not executable source, a separate mutable configuration or another field in the checked instance. Preparation discovers all required capabilities; construction and reading use the same prepared obligations. Checking preserves the bytes, distinguishes an unbacked extent from a false relation, and never turns unsupported or unfinished work into acceptance (`rule:cbor:bound-constraint-extensions`).

## Grounds and ownership · `sec:constraints:descriptor-grounds`

**Decision (First edition)** · `dec:constraints:descriptor-edition-one` This design serves the adopted basis at `110babf51645ad03ab200ffdb35acf4560b4ebb1`: (`rule:cbor:bound-constraint-extensions`), (`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`), (`rule:documents:accepted-external-byte-sets`) and (`rule:compatibility:one-meaning-per-identifier`), under (`dec:transport:faithful-view-and-typed-name-amendment`). The wire forms supply exact-text CDDL documents and typed references; the accounting design supplies the cumulative account and its charge schedule. The descriptor settles the vocabulary required by (`rule:cbor:bound-constraint-extensions`).

**Implementation remark (Descriptor ownership)** · `impl:constraints:descriptor-ownership` The source is pn-transport at `ba1577d1bcc91f41109a75baf3bfbc4a23a57abd`; package locators below refer to that tree. `pn-cddl-serde` owns parsing and source positions; `pn-document` owns descriptor preparation and interpretation above the common value view. The descriptor introduces no consumer dependency, namespace or domain policy. No package acquires a consumer schema, GraphQL engine, resolver service or host policy. The examples describe anonymous byte structures only (`inv:architecture:dependencies-preserve-ownership-boundaries`).

## Identity and carriage · `sec:constraints:descriptor-identity`

**Definition (Vocabulary identity)** · `def:constraints:descriptor-vocabulary-identity` Allocate vocabulary `io.github.siedelweber.pntransport.constraints`, edition `1`. Its header is `["io.github.siedelweber.pntransport.constraints", 1, ...]`. Edition is an unsigned CBOR integer, not a library release number or the enclosing CDDL contract's version. Every built-in operator, grammar and comparator has an identified meaning listed in (`tab:constraints:descriptor-identifier-entries`). The short tokens below are productions of this vocabulary edition: the header alone fixes their meaning, and no lookup from a token to an identifier is part of the encoding. They have no meaning in any other wire form. A reader first checks this header and never tries another edition when it cannot implement it.

**Decision (Immutable meanings)** · `dec:constraints:descriptor-meaning-per-identity` A capability is identified by its full identifier and edition. Within descriptor edition 1, each listed built-in is the capability that edition 1 of its own full identifier names. A change to an operator's accepted operands, truth conditions, error classification or interpretation needs a new operator identifier or edition and an explicitly specified descriptor vocabulary admitting it. Header edition 1 and its token table never change. An added operator does not silently become part of edition 1. Different implementations may support a stated subset and report the remaining capabilities as unsupported; they may not redefine an existing token. An implementation correction that restores this specification is not a new meaning. These distinctions follow (`rule:compatibility:one-meaning-per-identifier`) and (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Decision (CDDL-bound control)** · `dec:constraints:descriptor-cddl-carriage` Use the CDDL control only, not a companion document, in the first edition. `checked = shape .pn checks` attaches the descriptor named by `checks` to exactly the value matched by `shape`; it inserts no wrapper. The control operand is an inline literal array or a CDDL type name resolving to a literal array. Its literal data extraction is defined below. Standard controls continue to do their ordinary work: for example a field's `.size` is structural, while the enclosing `.pn` relates it to another field. The current AST allows one operation on a type expression (`packages/cddl-serde/src/ast.rs:323`); a named shape with its own standard controls avoids inventing chained-control syntax (`rule:cbor:bound-constraint-extensions`).

**Definition (Exact-text binding)** · `def:constraints:descriptor-source-binding` The CDDL document's exact UTF-8 body includes the descriptor and its literal aliases. Its complete deterministic encoding is named externally by the library exact-byte BLAKE3-32 procedure; its identity-bearing reference position carries only the digest under the declared reproducible kind/profile. Changed descriptor text, an operand, an extension identity, an alias's definition or whitespace changes the named bytes, even when the extracted descriptor value is equal; no separate descriptor digest or locator outside the named text replaces that binding. If different bytes are encountered under the same uniqueness-claiming name, the mandated panic follows; the design does not claim that collisions cannot occur. A preparation handle retains that exact contract, root and span. Native CDDL Serde may serialize an explicitly authored schema model to its own publication text, but incoming text remains byte-for-byte retained; normalized output never replaces it. Unnamed runtime checking claims no named contract without the containing document and checks (`rule:documents:exact-cddl-text-body`), (`rule:cbor:native-serde-for-explicit-cddl-values`), (`rule:documents:library-form-reference-algorithm`), (`rule:composition:release-enabled-uniqueness-assertion`).

**Definition (Selected root and carrier)** · `def:constraints:descriptor-singleton-carrier` The first entry type and head directives of a published CDDL document remain as specified by (`def:documents:wire-cddl-document-form`). A direct selected-root API may select another type explicitly; it reports that selection as well as the contract identity. Both routes discover `.pn` controls reachable from the selected type, rather than executing unused definitions or importing an external companion. No additional head directive is needed. A future companion route would need an expressly bound carrier; it is not an alternative offered by this edition.

## Grammar · `sec:constraints:descriptor-grammar`

**Definition (Literal reading)** · `def:constraints:descriptor-literal-reading` The following CDDL describes the descriptor's data model. It is not a contract for the application value. In a `.pn` operand, extract exactly one data value from a singleton CDDL literal expression: nonnegative or negative integer literals, text/byte literals, `true`, `false`, `null`, and fixed arrays of such values, including acyclic type aliases. Array field labels may be present and have no data meaning. No occurrence ranges, alternatives, maps, tags, controls, computed expressions, group choices, generic instantiations or unresolved names occur in this literal subset. Ordinary CDDL outside the operand keeps its own language. Recognized nonsingleton operands are invalid descriptor definitions, not a request to choose a convenient member (`rule:cbor:bound-constraint-extensions`).

**Definition (Naturals and escapes)** · `def:constraints:descriptor-natural-spelling` Integer literals used as `uint` or `nint` below must fit the corresponding CBOR major-type argument. Larger nonnegative constants use `["nat", h'...']`: a nonempty unsigned big-endian magnitude, no leading zero except the single-byte zero. This explicit data form prevents a host-sized parser integer from limiting indices, widths or comparison magnitudes. Byte literals in the publication examples use hex; equivalent admitted CDDL byte-literal spellings decode to the same octets without changing the exact source-name rule. Literal extraction uses the notation package's specified decoding of escapes, not raw token contents. UTF-8 text is not normalized (`rule:cbor:selected-root-evaluation`).

**Definition (Local identities and types)** · `def:constraints:descriptor-local-identifiers` `local-id` is nonempty ASCII matching `[a-z][a-z0-9-]*`. Every `check` identifier and every binding identifier is unique within one descriptor, including nested predicates; they occupy separate tables. Branch labels are unique within their binding. `type-name` names a resolved CDDL value type in this exact contract. It must identify one instantiated type; if a name has several generic instantiations in the selected root, give the intended instantiation an explicit alias. Neither identifier comparison nor type selection uses Unicode folding or source declaration order as an implicit identity (`rule:cbor:bound-constraint-extensions`).

**Definition (Edition grammar)** · `def:constraints:descriptor-grammar-reading` The following grammar fixes the literal descriptor data and its identified operations (`rule:cbor:bound-constraint-extensions`).

**Listing (Edition-one CDDL)** · `listing:constraints:descriptor-edition-one-cddl` The following display gives the edition-one cddl fixed by this design.

```cddl
descriptor = [vocabulary, 1, ? bindings, obligations]
vocabulary = "io.github.siedelweber.pntransport.constraints"
bindings = ["bindings", * binding]
binding = branch-binding / association-binding
branch-binding = ["label-branches", local-id, target, [1* arm-label]]
target = ["at", path] / ["type", type-name]
arm-label = [local-id, arm-selector]
arm-selector = ["array-arity", natural]
             / ["leading-bytes", bstr]
             / ["leading-byte-set", [1* bstr]]
association-binding = ["association", local-id, cddl-ref, type-name, local-id]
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
cddl-ref = bstr .size 32
```

**Definition (Static preparation)** · `def:constraints:descriptor-static-types` The grammar plus the preparation conditions in this document is the exact admitted syntax. `identifier` has the wire forms' ASCII reverse-domain syntax. The library-owned `cddl-ref` position declares `io.github.siedelweber.pntransport.blake332`, reproducible kind under `io.github.siedelweber.pntransport.det`, and uniqueness true; its only encoded value is the 32-byte digest, the wire forms' `library-cddl-ref` (`listing:transport:wire-library-reference-cddl`), (`def:composition:wire-library-reference-policy`). This fixed width belongs to this position, not every consumer hasher. A different procedure at this position needs a new descriptor edition (`rule:documents:library-form-reference-algorithm`), (`rule:composition:wire-name-type-declarations`). Extension editions are explicit `uint` values, including zero if the supplier has assigned it. Descriptor edition is exactly 1. The ordinary shape walker recognizes an unknown operator/grammar/comparator token sufficiently to report `Unsupported` with its raw identity and position; it does not turn a future token into a malformed instance or guess its operand schema. Bad arity for a known token, duplicate IDs, invalid literals, incompatible statically known types and cyclic literal aliases are `InvalidContract` at preparation. They are distinct from an instance's failure to conform. Static types are the operand sorts that this grammar itself fixes, such as a number compared with a text literal. A mismatch that depends on the CDDL type at a position is found when that operand is reached, never at preparation, so every implementation refuses the same contracts.

**Definition (Well-formed operands)** · `def:constraints:descriptor-well-formedness` Positive widths, distinct byte-set selector members and canonical `nat` magnitudes are additional well-formedness conditions. `bytes-bit` requires its bit index to be less than `8 * width`, calculated exactly. No host integer bound is a well-formedness condition on a natural. The optional bindings array, if omitted, means no bindings, not a default registry lookup. Extra descriptor fields or a second obligations array are invalid. Ordinary map inputs remain supported; only descriptor literal data excludes maps to keep the literal extraction subset small. A future extension needing map-shaped configuration can define an array encoding or await a new descriptor edition; it cannot smuggle a second evaluator into configuration (`rule:cbor:bound-constraint-extensions`).

## Evaluation order · `sec:constraints:descriptor-evaluation`

**Algorithm (Preparation and discovery)** · `alg:constraints:descriptor-preparation` Preparation reads the complete selected contract's reachable syntax, validates this grammar and static operands, discovers every extension and required association, and resolves exact capabilities from the caller-supplied admitted registry in (`dec:adapters:registry-boundary`). It examines both sides of `or`, `when` and every otherwise unreachable-in-this-instance predicate. A false runtime guard never licenses an unknown operator. Unsupported capability, missing admission evidence and invalid definition are different refusals. Preparation invokes no predicate, grammar decoder or consumer resolver. Inspecting registry entries and their evidence is accounted library work; installing or fetching code is not an effect of reading a descriptor (`inv:documents:reading-declarations-remain-attached-to-their-object`).

**Decision (Logical descriptor evaluation)** · `dec:constraints:descriptor-logical-evaluation` Descriptor preparation and evaluation prescribe serial work within each call; neither operation permits parallel descriptor branches, bindings, operands or collection members. Preparation checks root agreement first, consumes the selected-root preparation traversal of (`sig:cbor:foundation-root-interface`), and walks each extracted descriptor in depth-first pre-order with array entries left to right, including branches that instance evaluation may skip. Binding declarations precede obligations. Instance evaluation follows (`alg:constraints:descriptor-structural-order`), the left-to-right operand and predicate orders, the retained collection and occurrence orders, and the relation walks in (`tab:constraints:descriptor-relation-operators`). Candidate checks follow the structural selection owner's candidate order (`sig:cbor:foundation-alternative-interface`), and a candidate's applicable controls complete within that candidate's evaluation under (`alg:constraints:descriptor-selection-order`). Local lookups use (`dec:execution:account-logical-lookup`) with the entry sequences and equality traces in (`tab:constraints:descriptor-logical-lookups`). An indexed ordinal access is direct only after its exact range comparison. A short circuit skips the suffix selected by the prescribed predicate at its prescribed position; physical early discovery changes neither preceding admissions nor their first refusal. These orders make a failed obligation and a bounded refusal reproducible without choosing a machine traversal or a physical index. The descriptor guide expands them into primitive admissions; registry resolution, CDDL name resolution, structural selection and association checking retain their owners' traces rather than acquiring descriptor-specific replacements (`dec:execution:account-algorithm-agreement`), (`dec:constraints:descriptor-alias-ownership`), (`dec:adapters:registry-boundary`), (`sig:composition:foundation-association-interface`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Table (Descriptor lookup operands)** · `tab:constraints:descriptor-logical-lookups` Each search below supplies the logical candidates and equality to the Accounting design's default lookup; its length comparisons, indexed accesses and increments remain part of that default. The guide expands these equality operations using the common scalar and natural primitives; each compared octet run is admitted in the logical blocks of (`alg:constraints:descriptor-charge-blocks`), so an early disagreement keeps its block's charge (`dec:execution:account-logical-lookup`), (`tab:execution:account-primitive-charges`).

|Lookup|Logical entries and equality trace|
|------|----------------------------------|
|Check and binding IDs|Separate tables: checks in descriptor depth-first pre-order and bindings in binding-array order. Duplicate discovery searches the already encountered prefix before appending the next declaration; preparation resolves each reference by searching the complete applicable table, and the prepared plan retains the found entry for evaluation to reach by indexed access. Compare exact octet lengths first, then ASCII octets from offset zero until disagreement or the end. No source spelling normalization.|
|Branch labels within a binding|Entries in that binding's arm-label array order, using the same length-first exact text equality. Duplicate discovery searches the earlier entries. Reading a selected label uses the completed selection's logical arm coordinate, not a physical table position.|
|Atomic map key in a path|Entries in the checked map's retained pair order. Compare CBOR kinds first; unlike kinds are unequal. For matching unsigned or negative integer kinds compare the exact major-type arguments as naturals; for text or bytes compare octet lengths, then the exact octets from offset zero until disagreement or the end; for Boolean compare the values, and null equals null. Charge these inspections even when a physical index supplies the answer.|
|Active literal aliases|Entries in active alias-frame order, outermost first, keyed by the exact resolved rule name in the retained contract. Compare name lengths and then UTF-8 octets from offset zero until disagreement or the end. Generic instantiations are outside the singleton literal subset. Following the definition still uses (`dec:constraints:descriptor-alias-ownership`); the active-frame search does not resolve a name again.|

**Argument (Logical searches preserve refusal positions)** · `arg:constraints:descriptor-logical-evaluation` A duplicate check and a missing-key search expose different prefixes, so specifying only successful lookup values would leave their allowance boundaries to the index. Retained declaration and pair orders supply those prefixes from content; actual key equality prevents a hash collision from selecting a value. Direct accesses and the explicitly prescribed relation walks remain distinct operations rather than being charged as arbitrary searches. Serial descriptor branches keep the guard order of (`tab:constraints:descriptor-logical-operators`) and the diagnostic order of (`alg:constraints:descriptor-diagnostic-descent`), while the shared default supplies the loop accounting without another lookup implementation contract (`dec:constraints:descriptor-logical-evaluation`), (`dec:execution:account-logical-lookup`), (`def:constraints:descriptor-local-identifiers`), (`def:constraints:descriptor-paths`).

**Definition (Selection dependency lookup)** · `def:constraints:descriptor-dependency-lookup` The dependency graph of (`alg:constraints:descriptor-selection-order`) uses logical coordinates consisting of the selected root, resolved type instantiation and descriptor source span; a physical node address is not a coordinate. Entry equality first applies the selected-root owner's root and instantiated-type comparison, then compares the descriptor spans' start and then end UTF-8 byte offsets using exact natural comparisons; the first inequality ends the comparison. Discover descriptor dependency entries in the preparation order of (`dec:constraints:descriptor-logical-evaluation`), and search the already discovered prefix with (`dec:execution:account-logical-lookup`) before adding an entry. Cycle detection searches active dependency frames in outermost-first order with the same coordinate equality. This fixes descriptor graph search without duplicating syntax resolution or changing the structural selection owner's candidate walk (`def:constraints:descriptor-source-binding`), (`dec:constraints:descriptor-root-binding`).

**Algorithm (Structural and nested order)** · `alg:constraints:descriptor-structural-order` Input processing first completes the applicable codec, content-backed extent and structural CDDL checks of the selected root. Standard controls remain structural checks. Then it establishes the descriptor's branch bindings in binding-array order, and evaluates the obligations in their array order. Association bindings identify supplied evidence; their contracts must be supported at preparation, but missing subjects are reported when the required operand is reached, allowing an explicit conditional obligation. No instance is accepted until every activated obligation holds. A structural failure ends the check before any binding or obligation is evaluated; findings never claim that those predicates were checked. When several reachable `.pn` controls apply, evaluate them after the root's structural checks, a nested control before the control that encloses it and siblings in retained order. A control inside a union arm is evaluated with that arm, and its completed result is kept. There, a completed refusal, whether false, a failed operand or malformed, means only that this arm does not match, while an unsupported, evidence-unavailable or unfinished result leaves the candidate unresolved. A union with no matching arm is nonconforming and keeps its arms' refusals as details (`rule:cbor:unambiguous-structural-alternatives`).

**Definition (Paths)** · `def:constraints:descriptor-paths` A path starts at the current value; `[]` is that value. A natural step selects a zero-based array member. Compare a wide index exactly with actual backed cardinality before converting an in-range slice index to a host offset; an enormous absent index needs no enormous allocation. `["key", k]` selects the value of the exact atomic typed map key, never a positional map entry. `["tag"]` selects a tag's enclosed value without erasing its tag or decoding a byte string; it does not open tag-24 payloads. `["root", p]` always starts at the value to which this `.pn` control attaches. Path traversal stops with absence at the first missing array member or map key; a wrong container/tag kind is an operand-type failure. Null, an empty string and an empty collection are present values. A `present` query returns false for absence, while every other operand requiring that position reports a located nonconformance, not a fabricated zero. Guards such as `when(present(...), ...)` avoid visiting absent optional content (`rule:cbor:borrowed-checked-traversal`).

**Definition (Collections)** · `def:constraints:descriptor-collections` A bare collection position requires an array and visits its elements in retained order. `keys` and `values` require a map and visit its keys or values in retained pair order. They do not sort. Duplicate map keys already fail the structural boundary. `count` is the cardinality of this collection, not a prefix's promise. An array's known backed length can be used without revisiting its opaque elements; streaming counts require actual traversal/acquisition. `bytes-length` counts octets in a present byte string, not UTF-8 characters or its encoded CBOR header. Other positions needing map cardinality use `count(keys(...))` or `count(values(...))` explicitly (`rule:cbor:borrowed-checked-traversal`).

**Algorithm (Scope traversal)** · `alg:constraints:descriptor-scope-walk` `each`, `some`, `some-over` and `for-type` establish a current value for their body. Their nested relative paths use that value; `root` still means the attached descriptor root. Projection paths in order/set/uniqueness operators are relative to each member. There is no implicit parent path, dynamic field lookup or mutable variable. Independent nested scopes use explicit continuation frames and retain the origin of any supplied subject. All traversal, including descriptor decoding, preparation, equality, diagnosis and disposal, is iterative under bounded and unbounded allowances alike. Mathematical natural counts have no hidden machine-width or recursion ceiling (`rule:cbor:selected-root-evaluation`).

**Definition (Occurrences and types)** · `def:constraints:descriptor-occurrence-order` Type occurrences come from the successful structural interpretation, not a search for field spellings. Descriptor-literal aliases and control operands are not instance occurrences. An occurrence is an input position, including the attached root, at which that interpretation applied the named rule directly or through other names; a position that merely has the same shape is not one. Visit each occurrence once in depth-first pre-order: a value before its members, members in retained order, and a map entry's key before its value. `for-type` requires the unique selection of (`rule:cbor:unambiguous-structural-alternatives`) at every visited union, of types or of groups, that has an arm able to reach the named rule, whether or not the candidates would yield the same occurrences; it cannot pick the first successful arm. Unions that cannot reach the rule keep ordinary membership. Zero occurrences yield a vacuous universal check. Unsupported structural constructs remain unsupported rather than being excluded from occurrence discovery. Nonproductive recursive definitions fail preparation; productive input recursion uses the shared explicit stack.

**Algorithm (Alternative selection)** · `alg:constraints:descriptor-selection-order` Branch selection evaluates complete candidate contracts, including their applicable controls, under (`rule:cbor:unambiguous-structural-alternatives`). A descriptor cannot use its own resulting branch label to decide whether that same candidate matches: a cycle between candidate checking and descriptor selection is an invalid dependency. A `.pn` applied outside a union, as in both examples, applies after that union's selection and has no such cycle. Nested independent `.pn` controls can be part of a candidate's contract. Preparation represents these dependencies explicitly and refuses a circular definition rather than weakening a candidate's contract or consulting a sibling discriminator first.

## Outcomes · `sec:constraints:descriptor-outcomes`

**Definition (Truth and evidence)** · `def:constraints:descriptor-truth-and-locations` Predicates yield completed Boolean truth or a terminal failure. A false child of `or` is not yet a refusal of the whole obligation. `check` assigns an obligation ID; the nearest enclosing check and the descriptor source span identify a leaf failure. Bindings use their own IDs. A report contains the exact contract identity, descriptor occurrence, obligation/binding ID, operator and actual value position, with both positions for a relation. It retains a subject origin for association operands and the association owner's finding payload under (`dec:constraints:descriptor-association-findings`). All these identities are information about the check, not new document names (`inv:evidence:findings-stay-specific-to-their-evidence`).

**Table (Outcome classes)** · `tab:constraints:descriptor-outcomes` The following display gives the outcome classes fixed by this design.

|Outcome|Meaning and propagation|
|-------|-----------------------|
|`Holds`|All activated obligations completed true under the bound contract and supplied evidence. No claim of domain truth, authenticity, secrecy or correspondence follows.|
|`Fails`|A completed outer obligation is false, with its ID, failing predicate and value position; ordinary relational failure is nonconformance. Structural nonconformance remains separately identified. A false branch inside `or` may be skipped in favor of a later true branch.|
|`OperandFailure`|A reached operand cannot yield a value of its required kind: an absent position, a wrong kind or width, or a complete prefix that is nonminimal or has trailing content. It is reported as nonconforming at that operand; it is terminal, not Boolean false. A wrong, duplicate or extra supplied subject keeps the association's own finding and is terminal in the same way, with the payload of (`dec:constraints:descriptor-association-findings`).|
|`Malformed`|A completed extent check establishes absent claimed content or a truncated prefix. It is terminal, not Boolean false, and cannot be negated or bypassed by `or`.|
|`Ambiguous`|At least two complete structural interpretations match at a required unique position. It is terminal, not a discriminator value or a false Boolean.|
|`Unsupported`|A vocabulary, operator, grammar, comparator, structural construct or association capability lacks an implementation. No fallback or negative instance finding is inferred.|
|`EvidenceUnavailable`|Required admitted extension evidence or a required supplied subject/association is absent. No resolver is called and no predicate returns false on that basis.|
|`Unfinished`|Exhaustion, cancellation, source/storage failure, returned host failure or adapter-accounting violation prevented completion. Preserve the actual distinct cause; bounded exhaustion uses the accounting design's exhaustion result/carrier, never nonconformance.|

**Algorithm (Diagnostic descent)** · `alg:constraints:descriptor-diagnostic-descent` An invalid contract is a preparation error, not one of the instance truth values. Failure to decode a number or a required operand is a located terminal operand failure even inside `not` or `or`; a descriptor cannot use Boolean negation to accept malformed, unsupported or ill-typed input. Completed false relations are different. Locate a completed false result by descending from the failed obligation: `all` and `composite-empty` descend to their first false child, `when` to its body, `check` to its predicate, and `each` and `for-type` to the body at their first failing member. `or` reports itself and, if diagnostic credit permits, the same descent in each branch; omitting that detail is explicit, never a claim of completed unvisited work. Every other predicate, including `not`, `iff`, `some` and `some-over`, reports itself. The reported position is the first position that predicate's operands name, with both for a relation, or the current value when they name none. Byte diagnostics borrow spans where possible and remain accounted. The uniqueness-claim panic is outside this predicate outcome algebra and cannot be caught as false by `not`, `or` or a contract-error adapter (`rule:composition:release-enabled-uniqueness-assertion`).

### Scalars and prefix grammars · `sec:constraints:descriptor-scalar-operators`

**Definition (Scalar operators)** · `def:constraints:descriptor-scalar-reading` The following table defines each admitted scalar operator and its operand interpretation (`rule:cbor:bound-constraint-extensions`).

**Table (Scalar definitions)** · `tab:constraints:descriptor-scalar-operators` The following display gives the scalar definitions fixed by this design.

|Operator|Operands and exact meaning|Failure and order|
|--------|--------------------------|-----------------|
|`uint`|A position containing an ordinary unsigned CBOR integer; returns its exact magnitude. Tags are not silently stripped.|Wrong type is operand nonconformance. For byte magnitudes use the explicit byte operators.|
|`value`, `literal`|`value` reads an unsigned integer, byte string, text string, Boolean or null from its position; `literal` supplies one of the listed nonnumeric literals. Numeric constants use `natural`.|Other value kinds fail the operand-type check as nonconforming; they are not silently serialized for comparison. A statically impossible operand fails preparation. This is a known operator's type requirement, not missing operator support.|
|`count`, `bytes-length`|Return the actual collection cardinality or byte-string payload length as an exact natural.|Read their operand first; never reserve or iterate a claimed number of nonexistent children.|
|`bytes-uint`|Position, declared order and positive exact width; interpret the fixed-width byte string as an unsigned magnitude for this operand only. Leading zeros are significant retained bytes even though comparison can skip their numerical contribution.|Width disagreement is nonconformance; no conversion to an owned CBOR integer or machine-sized integer is required.|
|`prefix`|Decode the entire byte-string field under the selected grammar, yielding an exact magnitude. The decoder also returns the consumed length for checked framing.|Require consumed length equal to the field length. Truncation is malformed, a complete but nonminimal or trailing spelling is nonconforming, and absent grammar support is unsupported. Decode before comparing the magnitude with content.|
|`extent-count`|Evaluate the claim, a magnitude read from the checked input, then establish actual cardinality of the collection operand, which is content of that input and never a supplied subject. Require equality.|Declared magnitude greater than actual count is malformed unbacked extent; smaller is completed nonconformance; equal holds. A constant or computed count declares no extent in the input: compare it with `eq`, whose disagreement is an ordinary false.|
|`extent-length`|Evaluate the claim, then establish actual octet length of the byte-string operand, which is likewise content of the checked input. Require equality.|The same greater/smaller/equal outcomes as `extent-count`; a prefix never authorizes allocation.|
|`eq`|Evaluate terms left to right. Natural magnitudes compare mathematically; bytes compare exact octets; text compares exact UTF-8 sequence; Boolean/null compare within their own kind. Different kinds compare false, without coercion.|Branch labels are text. Numeric and byte operands remain distinct unless a byte-number operator was requested.|
|`lt`, `le`, `gt`, `ge`|Left-to-right exact comparison of natural-number operands with the stated relation.|No signed interpretation, rounding, saturation or host-width restriction.|
|`bit`|Position containing an unsigned CBOR integer and a natural bit index, zero being its least significant bit.|Returns false if the bit is above its numerical significant width; no shift by an unchecked machine integer. Wrong value type is operand nonconformance.|
|`bytes-bit`|Position, `le`/`be`, positive byte width and in-width bit index. Bit zero is the least significant bit of the interpreted magnitude.|Width checked first; index validity is a contract condition. For `le`, byte index is floor(bit/8); for `be`, it is width−1−floor(bit/8). Test the remainder bit without altering bytes.|

**Definition (Prefix grammars)** · `def:constraints:descriptor-prefix-reading` The following table defines the two whole-field minimal unsigned-prefix grammars (`rule:cbor:bound-constraint-extensions`).

**Table (Prefix definitions)** · `tab:constraints:descriptor-prefix-grammars` The following display gives the prefix definitions fixed by this design.

|Grammar|Complete first-edition meaning|
|-------|------------------------------|
|`uint-be-min`|A nonempty byte field is one unsigned big-endian magnitude. Zero is exactly `00`; every other value starts with a nonzero octet. Empty is truncated/malformed; a leading zero on a longer complete field is nonminimal/nonconforming. There is no finite byte-width ceiling.|
|`u8-tagged-le-min`|A first byte `00`–`fc` is the complete one-byte magnitude. `fd`, `fe`, `ff` require exactly 2, 4, 8 following little-endian bytes. Their minimum values are 253, 65,536 and 4,294,967,296; smaller values are nonminimal. Missing required bytes are malformed; surplus bytes are nonconforming. The width is the grammar's meaning, not a host limit.|
|`extension`|The array names exact identifier, edition and literal configuration. Resolve its admitted decoder before input checking; the configuration is data checked against the admission's operand schema. The admission specifies framing, accepted spellings, exact magnitude/consumed-length result, failure vocabulary and incremental or reviewed atomic cost. No executable bytes, implicit dependency or decoder search is permitted.|

**Example (Prefix transitions)** · `ex:constraints:descriptor-prefix-vectors` The built-in transition spellings are `fc` = 252, `fd fd 00` = 253, `fd ff ff` = 65,535, `fe 00 00 01 00` = 65,536, `fe ff ff ff ff` = 4,294,967,295 and `ff 00 00 00 00 01 00 00 00` = 4,294,967,296. `fd fc 00`, `fe ff ff 00 00` and `ff ff ff ff ff 00 00 00 00` are nonminimal. `fd` and `fe 00 00` are truncated; `01 00` is a complete one-byte prefix with trailing content. A multi-limb comparison may establish an unbacked extent without allocating a buffer of that magnitude (`def:constraints:descriptor-prefix-reading`).

**Caveat (Extent admission)** · `cav:cbor:descriptor-extent-accounting` An extent check's malformed outcome requires its content check to finish. Earlier exhaustion stays exhaustion. Resident byte slices establish presence by checked remaining-length comparison; containers and streams count actual members or received bytes. Allocation proportional to a prefix claim waits for that evidence, not merely for prefix parsing. A positive backing check does not promise host allocation success. Predicate temporaries depend on actual descriptor/input content and use admitted allocation requests; no path first builds a claimed-length array to see whether it exists. These requirements apply under bounded and explicitly unbounded allowances, including extension decoders (`rule:cbor:selected-root-evaluation`).

### Logic and quantification · `sec:constraints:descriptor-logical-operators`

**Definition (Logical operators)** · `def:constraints:descriptor-logic-reading` The following table defines the Boolean and quantified obligations in this vocabulary (`rule:cbor:bound-constraint-extensions`).

**Table (Logical definitions)** · `tab:constraints:descriptor-logical-operators` The following display gives the logical definitions fixed by this design.

|Operator|Exact meaning, evaluation order and boundary|
|--------|--------------------------------------------|
|`check`|Evaluate its predicate at the current value, preserving that obligation ID in failures. It does not catch terminal errors or create a fresh account.|
|`true`, `false`|Completed Boolean constants. They do not skip preparation of neighboring expressions.|
|`all`, `or`, `not`|`all` evaluates left to right until false, with empty conjunction true. `or` evaluates left to right until true, with empty disjunction false. `not` reverses only completed truth. Any reached terminal failure stops immediately.|
|`iff`, `when`|`iff` evaluates both predicates left to right and compares their completed truth. `when` evaluates its condition, and evaluates its body only when true; a false condition holds vacuously. Neither catches errors. Use `when` or left-to-right `all` for safe presence guards; `iff` is not a guard.|
|`present`|Probe the position; absence is false and any present value, including null/empty, is true. Wrong intermediate container kind remains an operand failure.|
|`bytes-empty`, `collection-empty`|Require the indicated operand kind and test actual length/cardinality equal to zero. They do not equate absence with empty.|
|`composite-empty`|Evaluate its explicit component predicates at the same current value as a left-to-right conjunction. A composite can be physically nonempty yet empty by this declared convention. It has no hidden component selection.|
|`each`, `some`|Visit collection members in retained order and evaluate the body relative to each member. `each` is universal, empty true; `some` is existential, empty false. Stop at the first decisive completed truth or terminal failure.|
|`some-over`|Visit each listed collection in list order and its members in retained order, testing the body relative to each. Existential over their concatenated iteration, not a Cartesian product or zip; no concatenated allocation. All empty means false. Later collection operands are resolved only if reached.|
|`for-type`|Universal body check over the named type's actual occurrences under the attached root, in the occurrence order defined above, including nested occurrences. Required branch selection precedes their use. It does not search unrelated supplied subjects.|

**Example (Flags and nonempty members)** · `ex:constraints:descriptor-section-composition` Nonempty-member conditions are compositions, not hidden defaults: `each(C, not(bytes-empty([])))` requires every byte member nonempty, while `some(C, not(bytes-empty([])))` requires at least one, and their empty-collection results differ. `bytes-bit` tests only its declared bit and masks away nothing in the field. A contract permits other bits by leaving them unconstrained, or forbids them explicitly through additional tests or a declared magnitude constraint. `iff(bit(...), present(...))` binds a section's presence, while a separately guarded predicate specifies its content; absent and present-empty never collapse (`def:constraints:descriptor-logic-reading`).

**Caveat (Guarded obligations)** · `cav:constraints:descriptor-guarded-obligations` Constraints may deliberately guard a section or accepted-set obligation. A skipped predicate supplies no finding about that content; acceptance says only that the bound contract's activated obligations held. Complete structural checks and any required extent obligations precede claiming a component is a checked empty member; an intermediate Boolean emptiness observation alone is not that claim. Both examples place all required prefix/extent checks before composite-emptiness or section tests. There is no global priority that overrides an earlier completed refusal with a later, unperformed extent check. An optimized plan may reuse completed checks, but cannot reorder them past a possible error or short-circuit point, reset work for failed branches or use a skipped extent as allocation evidence (`inv:evidence:a-check-does-not-claim-domain-truth-or-authenticity`).

### Alternative labels · `sec:constraints:descriptor-alternative-labels`

**Definition (Arm labels)** · `def:constraints:descriptor-arm-labels` `label-branches` binds labels to the immediate alternatives of the target's resolved type choice, with aliases resolved. An `at` target names one root-relative position; a `type` target names every occurrence of a type. Each arm has exactly one label and each selector identifies exactly one arm. `array-arity` selects an arm statically having that single total tuple arity; `leading-bytes` selects an array arm whose first member has exactly that byte literal; `leading-byte-set` selects an arm whose first member admits exactly the stated finite set of byte literals. Set order is irrelevant; all members must be distinct. These are preparation selectors, not runtime discriminators or tests of the supplied value. A selector that identifies no arm, an arm given two labels, and an unlabeled arm that a selector could single out are invalid definitions. A selector that identifies several arms, and an arm that no selector can single out, leave that labeling unsupported; the ordinary union and `unique-alternative` do not become unsupported merely because labels cannot be assigned (`rule:cbor:unambiguous-structural-alternatives`).

**Definition (Scoped bindings)** · `def:constraints:descriptor-arm-bindings` Every present target requires one uniquely completed matching arm, even if no later predicate reads its label. An optional absent `at` target records absence and supplies no label; absence is separately constrainable with `present`. A `type` target with zero occurrences imposes no invented occurrence. An `at` binding has at most one label; a `type` binding has one per occurrence. `selected-alternative(id)` reads an `at` binding's label, or the named type binding at the current occurrence only; there is no implicit choice of a first occurrence or aggregate label. Naming an undeclared binding or an association binding is an invalid definition. Reading a `type` binding where the current value is not an occurrence of that type, or an `at` binding whose target is absent, is an operand failure when reached. `unique-alternative(position)` requests the same selection of (`rule:cbor:unambiguous-structural-alternatives`) without assigning labels and works for all supported structural shapes, not only arrays.

**Definition (Unique selection)** · `def:constraints:descriptor-arm-outcomes` Zero matches is nonconformance; two completed matches establish ambiguity; one success with any possibly matching unsupported or unfinished candidate is not uniqueness. A sibling flag is tested only against the completed selection and cannot settle an overlap. Reordering CDDL arms changes exact source bytes but not the selected label or truth for an otherwise equivalent labeled contract. The selectors identify structural arms; the record makes no assertion that a particular discriminator gives them meaning in a consumer's domain (`rule:cbor:unambiguous-structural-alternatives`).

### Order and relations · `sec:constraints:descriptor-relations`

**Definition (Comparator operands)** · `def:constraints:descriptor-comparators` Comparators accept actual projected values and produce a mathematical three-way comparison, with equality being exactly their zero result. `natural` accepts ordinary unsigned CBOR integers; `bytes-lex` compares unsigned octets lexicographically, proper prefix first; `text-utf8` compares UTF-8 octets without normalization or locale; `fixed-bytes-uint` checks the same declared positive width on both byte fields and compares their unsigned magnitudes in its declared order; `tuple` accepts arrays of exactly its comparator-list length and compares components lexicographically using those comparators. A mismatching value kind/width is operand nonconformance, not an arbitrary ordering of types. Check the comparator's whole operand, including every tuple component, when a member is projected and before it is compared. `order` and `unique` project each member in collection order, including a sole member, immediately before its comparisons. `set` and `zip-equal` resolve their left and then their right collection before the walk, and project members as the reference walk reaches them. This edition supplies no universal float, map or encoded-CBOR-key comparator. A contract needing those relations must name a further predicate with its own admitted equality/ordering meaning, rather than borrowing an accidentally convenient byte serialization (`rule:cbor:bound-constraint-extensions`).

**Table (Relation definitions)** · `tab:constraints:descriptor-relation-operators` The following display gives the relation definitions fixed by this design.

|Operator|Exact relation and deterministic reference walk|
|--------|-----------------------------------------------|
|`order`|Project each member through the given relative path. Compare adjacent projected values in collection order; require `<` for `strict` and `<=` for `nonstrict`. Empty and singleton collections hold. Report the first failing adjacent pair. Never sort to repair.|
|`unique`|Require every pair of projected values to compare unequal. Reference order is later index increasing, then earlier index increasing. Empty/singleton hold; report the first duplicate pair. An index may accelerate the search only with actual equality confirmation and equivalent outcomes.|
|`set` with `subset`|For each left member in order, find an equal projected right member by a left-to-right search. Every left member must have one; right members may be reused. Duplicate multiplicity is deliberately ignored.|
|`set` with `disjoint`|For each left member in order, search the right in order; no equal projected pair may exist. Report the first intersecting pair.|
|`set` with `equal`|Run subset left-to-right, then subset right-to-left if the first holds. It is set equality, not equal cardinality or a multiset bijection. Add `unique` separately if duplicates are forbidden.|
|`zip-equal`|Establish equal actual cardinality, then compare projected values at corresponding indices in order. All comparisons must equal. No padding, reordering or extra-item truncation. Different lengths are nonconformance, not malformed extents.|

**Caveat (Relation traversal)** · `cav:constraints:descriptor-relation-traversal` `each` over one collection with a body referring to a `root` collection can express additional nested quantified relations; `some-over` supplies the two-collection existential used below. Their finite vocabulary imposes no finite collection-size maximum. The reference walk fixes the logical projections, comparisons, witness selection and short-circuit points, including the admissions preceding a decisive result. A physical index may accelerate the walk only while preserving its prescribed charges, holds and first allowance-refusal boundary; it supplies no different charged search algorithm. Hash equality alone is never the equality relation (`dec:constraints:descriptor-logical-evaluation`), (`dec:execution:account-algorithm-agreement`), (`rule:execution:counted-library-work`).

### Associations and extensions · `sec:constraints:descriptor-supplied-evidence`

**Definition (Typed requirements reference and supplied associations)** · `def:constraints:descriptor-association-requirements` An `association` binding names, in order, a local binding ID, a digest-only typed reference to a CDDL requirements contract, its selected type, and its contract-local role ID. The descriptor edition fixes that reference to the library exact-byte BLAKE3-32 reproducible name type with uniqueness true; no algorithm or kind is guessed from the digest. The checked requirements contract supplies role multiplicity, permitted complete-subject contracts, sum alternatives and naming/correspondence relations through the reader boundary of (`dec:constraints:descriptor-association-reading`); its declaration form remains the choice in (`open:constraints:descriptor-requirements-form`). Supply that exact contract and the association owner's checked result or retained refusal; no operand fetches it. Missing material is evidence unavailable, and ordinary mismatching contract, role or subject retains the association finding rather than Boolean false. A demonstrated uniqueness conflict panics in release and debug. Within the supplied association, consumer-defined false-flag checks cannot select an identity and matching results remain sets (`rule:documents:library-form-reference-algorithm`), (`rule:composition:exact-supplied-subject-association`), (`rule:composition:honour-the-uniqueness-flag`), (`rule:composition:release-enabled-uniqueness-assertion`).

**Decision (Requirements reading boundary)** · `dec:constraints:descriptor-association-reading` Requirements reading belongs to descriptor preparation in `pn-document`, over the exact retained CDDL model and the syntax resolver of (`dec:constraints:descriptor-alias-ownership`). Its input is the checked requirements contract, selected type and contract-local role ID from the association binding; its result retains those coordinates and the declaration locations beside the role description consumed by (`sig:composition:foundation-association-interface`). That description carries the declared multiplicity, permitted complete-subject contracts and sum alternatives, and the declared naming or correspondence relation. It does not choose subjects, perform name checks or decide whether the supplied set matches: those are the association operation's work. An absent role is distinct from a declared role admitting zero occurrences, and a type name or a byte-string width alone supplies neither a role nor a name type. The declaration reader must preserve the information needed for those distinctions rather than infer it from a caller's subject vector. Keeping extraction beside descriptor preparation binds it to the named source and avoids a second CDDL parser in association checking; the declaration spelling and extraction mapping require the decision in (`open:constraints:descriptor-requirements-form`) before this reader is buildable (`rule:composition:exact-supplied-subject-association`), (`rule:cbor:bound-constraint-extensions`), (`def:constraints:descriptor-source-binding`).

**Decision (Association findings in descriptor outcomes)** · `dec:constraints:descriptor-association-findings` A descriptor diagnosis has an association-detail field, present for every carried association refusal and absent for unrelated findings. It carries the association owner's actual finding, not a reconstruction from an operand-error code. The field retains the requirements contract identity, selected type and role, the local association binding ID, and the original finding with its available subject and occurrence locations. Its descriptor wrapper separately retains the reached operator, check ID and source/value positions from (`def:constraints:descriptor-truth-and-locations`). This permits two bindings or two requirements contracts to report independently even when their subject projections agree. An absent supplied association maps to `EvidenceUnavailable` without this field, and the association owner's missing-subject finding maps to `EvidenceUnavailable` with it; wrong, duplicate and extra subject findings map to terminal `OperandFailure` as specified by (`tab:constraints:descriptor-outcomes`), without changing the association owner's classifications. Unsupported capabilities and operational failures retain their own result classes. No Boolean operator catches the finding as false, and no association failure supplies subjects to `subject` or `subjects`. The carrier retains an owned finding or a borrow backed by its retained owner; it never borrows a temporary subject vector or temporary diagnosis. Copying, formatting and retained diagnostic storage use the common account and closing ownership; omitted explanatory detail is marked as such and cannot replace the original classification or assert an unperformed check. The guide fixes the field's Rust representation by consuming the association owner's finding type, rather than duplicating that type. A generic operand code alone would lose the evidence that the descriptor promises to preserve (`sig:composition:foundation-association-interface`), (`dec:cbor:foundation-outcome-carriers`), (`rule:composition:exact-supplied-subject-association`), (`inv:evidence:findings-stay-specific-to-their-evidence`), (`dec:execution:account-partial-findings`).

**Definition (Supplied subject operands)** · `def:constraints:descriptor-subject-operands` `subjects(id)` iterates the checked complete subjects in that role's occurrence order specified by its association, not the order of the caller's temporary vector. `subject(id, ordinal, path)` selects one such occurrence and its path. An absent requested ordinal is evidence unavailable, never a fabricated empty subject, and `present` does not turn it into false; absence inside a supplied subject is an ordinary false. Paths into these subjects retain their complete-instance and contract identity; equal projections cannot substitute another subject. Resolving their bindings is available in the descriptor syntax at descriptor implementation, but contracts needing completed associations cannot succeed until the supplied-set association facility supplies that capability. An implementation without it reports unsupported, not a hidden size cap. Syntax preparation/discovery itself does not execute association or introduce a circular dependency into the input-local operators (`rule:composition:exact-supplied-subject-association`).

**Decision (Further predicates)** · `dec:constraints:descriptor-predicate-admission` `predicate` names identifier, edition, literal configuration and an ordered array of positions. Resolve the public `pn-document` evaluator boundary of (`dec:adapters:evaluator-surface`) with the configuration and operand vocabulary of (`dec:constraints:descriptor-extension-operands`) and the exact accepted-set meaning; pass checked borrowed views for those positions and a scoped accounting permit. It returns completed truth or the distinct terminal failures. The same entry and configuration are retained in the prepared contract for construction, reading, reconstruction and sealing. Its internal library-controlled work is counted, unlike a consumer resolver's internals. No resolver execution is an implementation of this operator. Admission includes accounting, iterative traversal, accepted-set restrictions and independent evidence; an opaque unaccounted callback is not admitted (`rule:documents:accepted-external-byte-sets`).

**Decision (Extension configuration and operand sorts)** · `dec:constraints:descriptor-extension-operands` The descriptor owner supplies the public configuration and operand-sort vocabulary consumed by (`dec:adapters:evaluator-surface`); its guide declares the carriers beside the prepared descriptor interface. Configuration is exactly one extracted `literal-data` root: an unsigned integer, a negative integer represented by its CBOR major-type argument, exact text, exact bytes, Boolean, null or an ordered array of those values. An array remains one configuration value, not an implicit list of call arguments; the array spelling used for a wide natural remains literal array data unless the identified supplier's schema gives it that meaning. Extraction retains the exact scalar distinctions and source spans, uses this design's singleton literal reader and iterative traversal, and adds no map, tag, float, executable expression or implicit conversion. The supplier's schema checks this data without changing it. An operand sort describes a nonempty set of the native top-level kinds in (`def:cbor:native-values-scalars`), with the full set expressing an unrestricted present value. It is neither a CDDL type nor evidence of contract conformance: tag numbers, widths, array contents and other refinements belong to the identified operand schema. The predicate admission supplies one required sort for each position in authored order, including repeated positions; preparation checks arity and configuration and retains that schema without reading an instance. A position-dependent mismatch is checked only when evaluation reaches that operand, in position-array order, and yields a located `OperandFailure`. Absence is not a native kind or a substitute null value. A prefix decoder consumes one byte-string operand with the same literal-configuration vocabulary and returns the magnitude/consumed-length result of (`dec:constraints:descriptor-grammar-admission`). The guide renders the single configuration root and ordered sort list without inventing another evaluator operation or changing adapter continuation and permit ownership. Separating literal data, required sorts and checked views lets a supplier state its input domain without treating a preparation-time sort as a runtime proof (`def:constraints:descriptor-literal-reading`), (`def:constraints:descriptor-static-types`), (`def:constraints:descriptor-paths`), (`rule:cbor:bound-constraint-extensions`), (`rule:documents:accepted-external-byte-sets`).

**Decision (Supplied grammars)** · `dec:constraints:descriptor-grammar-admission` Contract-supplied prefix grammars use the identical registry and admission discipline, with a different result type: exact magnitude and consumed length. No anonymous grammar program is embedded in the descriptor; the identifier/edition and literal configuration select an explicit supplied implementation of a published data contract. Unknown support is unsupported, absent evidence is evidence unavailable, and a known stricter accepted byte set is never silently replaced by raw framing. A supplier requiring more configuration syntax or a changed meaning publishes a new identified contract. This closes the first-edition grammar route without introducing a virtual machine or a general solver (`rule:documents:accepted-external-byte-sets`).

## Accounted evaluation · `sec:constraints:descriptor-accounting`

**Decision (Shared account)** · `dec:constraints:descriptor-shared-account` Every operation uses the one context from `accounting-design.md`: cumulative work, resolver calls, allocation requests and storage reservations, plus peak semantic depth. Descriptor interpretation makes zero resolver calls. A supplied view existing before the call is not a new allocation; preparation, indices, continuations, repeated byte scans, failures and formatting are still work. Unbounded removes ceilings only; natural counters widen, content backing remains mandatory and host failures remain host failures. Neither a fixed maximum operand count nor a recursion guard can impersonate unsupported syntax (`dec:execution:accounting-design-contract`).

**Definition (Operator charges)** · `def:constraints:descriptor-charge-reading` The following table composes each descriptor operator from the common account's primitive charges (`def:execution:account-composition-schedule`).

**Table (Primitive composition)** · `tab:constraints:descriptor-charge-composition` The following display gives the primitive composition fixed by this design.

|Family|Required accounting events under the proposed schedule|
|------|------------------------------------------------------|
|Preparation, `bindings`, `check` and all expression nodes|Each visited syntax/type/constraint node or binding is a 4 W structural event and each frame exit 1 W, plus actual source-byte inspection, identifier comparison, reference following and allocation. Shared immutable preparation may avoid repeated work but identity checks still cost work.|
|Paths, `value`, `uint`, presence and collections|Each path component/iteration continuation is a structural event; an already checked logical slot access costs 1 W, while searches follow the candidate and equality trace in (`tab:constraints:descriptor-logical-lookups`). Payload inspection has a base charge of 1 W per octet within the admitted logical block described below; an early end keeps that block's charge. Count actual members with exact natural additions; cached backed cardinality needs only its charged access.|
|Prefixes, widths, counts, byte-number and bit operands|Charge the node, admitted octet blocks, scalar/limb operations and exact comparisons, including minimality/framing checks. A fixed-width scalar operation costs one unit per 32-bit word. Lengths, offsets, counts and decoded CBOR arguments always use the natural-number rule on their logical magnitude; comparisons/additions use `1 + max(a,b)` for base-2^32 limb spans, independently of host pointer width. No work proportional to a nonexistent claimed extent.|
|Logic, quantifiers and occurrence discovery|Charge nodes, each prescribed condition/body and continuation, plus structural selection and path work. Short-circuit skips only the suffix selected by the prescribed predicate at its prescribed position. Complete capability discovery is paid even if instance evaluation later skips that branch (`dec:constraints:descriptor-logical-evaluation`).|
|Alternative binding and `unique-alternative`|Charge every considered candidate's actual structural/constraint checks, including failed candidates and the work proving uniqueness. No rollback of spent work with a candidate cursor. A cached completed selection still incurs the lookup and identity work.|
|Order, uniqueness, set and zip relations|Charge each comparison and projected path access prescribed by the reference walk; byte comparisons read both bytes and charge their scalar comparison, while whole natural-number primitives include their internal operand reads. Tuple walks charge their components. Logical index construction and copying are charged only where prescribed by the trace. Physical probes, collisions and index layout neither add charges nor remove candidate comparisons (`dec:constraints:descriptor-logical-evaluation`).|
|Supplied subjects and extension entries|Charge identity/contract checks, view access and admitted adapter dispatch/operations. Incremental permits or a reviewed atomic formula cover decoding/checking and workspace; the declared allowance is a cost formula over checked content, never a fixed ceiling on content-dependent work. An adapter with only a fixed ceiling is not admitted for explicitly unbounded operation. Under-declared adapter work is `AdapterContractViolation`, not a false predicate or caller exhaustion.|
|Auxiliary storage and diagnostics|Each prescribed logical resident reservation costs its dispatch and full logical capacity in the allocation dimension, including the full replacement capacity on growth; physical backing calls and excess physical capacity supply no quantity. Its resource role, slot size or logical extent formula and growth rule are published before admission under (`dec:execution:account-logical-quantities`). A prescribed copy charges reads and writes separately. Logical nonresident reservations use the storage dimension under their fixed resource classification. Closing work is reserved before resources are acquired, as the accounting design specifies.|

**Algorithm (Charge blocks)** · `alg:constraints:descriptor-charge-blocks` Octet work over one head, payload chunk, compared key pair, copy, hash write or transfer uses the accounting schedule's logical blocks of 1,024 octets and a final shorter block, split from the run's start. Sum the block's octet reads, writes and per-octet scalar operations, admit the whole block before touching its first octet, and keep that charge on an early end. Refusal falls on a block boundary; neither vectorization nor an early comparison result changes the admission block. Other batches retain their primitive admission points (`def:execution:account-composition-schedule`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Caveat (One schedule)** · `cav:constraints:descriptor-schedule-agreement` Add the accounting design's metering surcharge to each primitive or octet block exactly as specified there; do not treat the base costs in this table as a replacement schedule. Its `L` formula and widening rules apply to comparisons and prefix magnitudes as well as counters. The guide fixes each supported operation's primitive sequence as part of the identified schedule, including byte-to-magnitude conversion, by expanding the logical order in (`dec:constraints:descriptor-logical-evaluation`); comparing a borrowed magnitude directly need not first copy it. Every implementation preserves the prescribed quantities in every charged and held dimension, counter administration and the serial first allowance-refusal boundary for equal questions and initial accounting state. Physical search or allocation layout supplies no exemption. A resource without a published logical capacity and growth rule has no admitted accounting route; an implementation cannot fill that omission with native measurements. No new dimension, fixed descriptor budget or private adapter allowance is introduced. Preparing and interpreting an extension are not free merely because they occur before the application predicate (`dec:execution:account-algorithm-agreement`), (`dec:execution:account-logical-quantities`), (`alg:execution:account-administrative-charge`).

**Decision (Counter growth)** · `dec:constraints:descriptor-counter-growth` Counter growth follows the accounting design's logical-width charge rather than the implementation's inline capacity: a counter or hold reaching a new greatest width `w` above two limbs adds 32 W and `4 * w` allocation-request bytes. Compute those additions once from the admission's other deltas, outside `L`; a further width change they cause is charged by the next admission. Acquire necessary physical backing before the action without charging its request again. Ordinary descriptor buffers and indices use their prescribed logical reservation capacities and growth actions under (`dec:execution:account-logical-quantities`), not their native layouts or physical requests. This keeps both counter backing and productive storage independent of host representation while preserving their different logical growth rules (`dec:execution:account-widening-naturals`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Implementation remark (Existing owners)** · `impl:constraints:descriptor-reuse` `pn-cddl-serde` already retains named controls and literal token spans (`packages/cddl-serde/src/ast.rs:353`, `packages/cddl-serde/src/ast.rs:584`). Use its existing exact leaf decoding and name-resolution route under (`dec:constraints:descriptor-alias-ownership`), extending that route only for syntax access; singleton operand extraction stays in `pn-document`. `pn-document` already refuses unsupported controls in preparation and holds prepared syntax (`packages/document/src/evaluation/prepared.rs:11`, `packages/document/src/evaluation/prepared.rs:30`, `packages/document/src/evaluation/prepared.rs:48`). Add `.pn` discovery and one typed constraint plan there, replacing constructor-private constraint interpretation rather than creating a parallel parser. The existing sequence/predicate descriptions at `packages/document/src/binding.rs:108`, `packages/document/src/binding.rs:156` and `packages/document/src/binding.rs:213` become adapters to that plan. At the inspected code revision, the borrowed selector accepts only leading unsigned array discriminators (`packages/document/src/evaluation/borrowed.rs:220`); the general alternative-selection facility supplies unique selection under (`rule:cbor:unambiguous-structural-alternatives`) before descriptor evaluation relies on it.

**Decision (Operand aliases use the syntax resolver)** · `dec:constraints:descriptor-alias-ownership` `pn-cddl-serde` owns lookup of a type name in the exact retained contract and returns its resolved definition and source coordinates through the existing resolver. The descriptor owner in `pn-document` follows those definitions with metered explicit frames, detects cycles and enforces the acyclic singleton literal subset while extracting its data value. It consumes the syntax owner's exact leaf decoders rather than interpreting escapes or maintaining a second name resolver. Thus an alias inside an operand has ordinary CDDL lookup but descriptor-specific eligibility; resolution never implies that an alternative, generic instantiation or control is a permitted literal. This separates reusable name resolution from the `.pn` accepted subset without teaching the syntax package descriptor semantics (`impl:cddl:resolved-schema-integration`), (`dec:cddl:typed-document-interface`), (`def:constraints:descriptor-literal-reading`), (`def:constraints:descriptor-static-types`).

**Signature (Prepared descriptor)** · `sig:constraints:descriptor-preparation-interface` The public design shape is `prepare_descriptor(exact_contract, selected_root, registry, context) -> PreparedDescriptor`, exposing a data-only required-capabilities list, and `check_constraints(view, prepared, supplied_associations, context) -> ConstraintOutcome`. The registry is the same borrowed immutable handle passed to selected-root preparation (`dec:adapters:registry-boundary`). A selector inconsistent with the retained contract root is refused under (`dec:constraints:descriptor-root-binding`). Prepared plans bind borrowed input, contract and subject lifetimes independently; no descriptor node owns a consumer schema implementation. Internal continuations implement expression evaluation and preserve cancellation points. Exact Rust names and storage layout follow the existing owners' guides; the descriptor's identifiers, literal syntax, truth conditions and refusal classes above are not left to implementation choice (`rule:cbor:bound-constraint-extensions`).

**Decision (Descriptor root agreement)** · `dec:constraints:descriptor-root-binding` Compare the supplied selector, including resolved generic arguments, with the root retained by the prepared contract before descriptor discovery, extraction or capability lookup. A completed disagreement returns `InvalidContract` with a root-mismatch reason and the two available root locations; it diagnoses an inconsistent preparation request, not invalid instance bytes. An account stop during the comparison keeps its own cause. Preparing a different root requires an explicit selected-root preparation, because silently choosing either root would detach the obligations from the contract the caller retained (`def:constraints:descriptor-source-binding`), (`def:constraints:descriptor-singleton-carrier`), (`sig:cbor:foundation-root-interface`), (`dec:cbor:foundation-plan-binding`).

## Worked examples · `sec:constraints:descriptor-examples`

**Caveat (Example scope)** · `cav:constraints:descriptor-example-evidence` These are complete source fragments for the selected checking roots, using the final literal syntax above. The three head directives show how each fits the CDDL-document carrier; the whole exact source becomes its byte-string body. The byte instances are bodies/declared positions, not bare external documents. No example supplies a fabricated reproducible hash. Comments in the second shape state only generic representation conventions (`def:documents:wire-cddl-document-form`).

### Sections and counted items · `sec:constraints:descriptor-section-stack-example`

**Example (Contract)** · `ex:constraints:descriptor-section-stack-contract` The following CDDL contract supplies a worked descriptor example (`def:constraints:descriptor-grammar-reading`).

**Listing (Contract text)** · `listing:constraints:descriptor-section-stack-cddl` The following display gives the contract text fixed by this design.

```cddl
; @pn-envelope 1
; @pn-namespace "org.example.packet"
; @pn-version 1 0 0
packet = packet-shape .pn packet-checks
packet-shape = [
  flags: 0..1,
  fixed: bstr .size 4,
  count: bstr,
  items: [* item],
  choice: choice,
  ? section: [* bstr]
]
item = [length: bstr, bytes: bstr]
choice = [h'41', bstr] / [h'42', [* bstr]]
packet-checks = [
  "io.github.siedelweber.pntransport.constraints", 1,
  ["all",
    ["check", "packet-count",
      ["extent-count", ["prefix", "uint-be-min", [2]], [3]]],
    ["check", "item-lengths", ["each", [3],
      ["extent-length", ["prefix", "uint-be-min", [0]], [1]]]],
    ["check", "section-presence", ["iff", ["bit", [0], 0], ["present", [5]]]],
    ["check", "section-content", ["when", ["present", [5]],
      ["some", [5], ["gt", ["bytes-length", []], 0]]]],
    ["check", "choice-interpretation", ["unique-alternative", [4]]]
  ]
]
```

**Example (Accepted and refused instances)** · `ex:constraints:descriptor-section-stack-cases` The following table distinguishes the example's accepted and refused instances (`def:constraints:descriptor-truth-and-locations`).

**Table (Instance outcomes)** · `tab:constraints:descriptor-section-stack-cases` The following display gives the instance outcomes fixed by this design.

|Instance in diagnostic notation|Outcome with sufficient allowance|
|-------------------------------|---------------------------------|
|`[1, h'00010203', h'02', [[h'01', h'aa'], [h'02', h'0001']], [h'41', h'ff'], [h'', h'80']]`|Holds: count 2, lengths 1 and 2, exact four-byte field, one selected byte-tag arm, present section with a nonempty member.|
|`[1, h'00010203', h'03', [[h'01', h'aa'], [h'02', h'0001']], [h'41', h'ff'], [h'', h'80']]`|Malformed at `packet-count`, prefix path `[2]` versus collection `[3]`: 3 claims an absent third item. No claim-sized allocation.|
|`[0, h'00010203', h'02', [[h'01', h'aa'], [h'02', h'0001']], [h'41', h'ff'], [h'', h'80']]`|Fails `section-presence`: a present section disagrees with the clear flag. It is not removed or called absent.|

**Example (Valid instance bytes)** · `ex:constraints:descriptor-section-stack-hex` The deterministic body bytes for the valid instance are `86 01 44 00 01 02 03 41 02 82 82 41 01 41 aa 82 41 02 42 00 01 82 41 41 41 ff 82 40 41 80`. The first refusal changes the count payload `02` following `41` at byte offset 8 to `03`; the second changes the flag byte at offset 1 from `01` to `00` (zero-based offsets). Hex is hand-derived layout evidence, not an executed encoder test. A standalone declaring document wraps this body using the already specified five declaration fields and includes those declarations in its name (`def:constraints:descriptor-grammar-reading`).

### Prefixes and cross-collection checks · `sec:constraints:descriptor-combined-example`

**Example (Contract)** · `ex:constraints:descriptor-combined-contract` The following CDDL contract supplies a worked descriptor example (`def:constraints:descriptor-grammar-reading`).

**Listing (Contract text)** · `listing:constraints:descriptor-combined-cddl` The following display gives the contract text fixed by this design.

```cddl
; @pn-envelope 1
; @pn-namespace "org.example.record"
; @pn-version 1 0 0
checked-record = record .pn record-checks
record = [
  head: bstr .size 4,          ; little-endian; top bit set iff trailer has three members
  flag: h'00' / h'01',         ; h'01' iff the two sections are present
  ins: stack,
  outs: stack,
  trailer: [entry, entry] / [params, params, stack],
  amount: bstr .size 8,        ; big-endian, kept as bytes
  ? (in-sections: [* section], out-sections: [* section])
]
stack = [count: varint, items: [* entry]]
entry = [length: varint, bytes: bstr]
section = [proof: bstr, witness: stack]
params = [h'00'] / [h'01', entry, bstr .size 4, bstr .size 32]
varint = bstr .size 1 / bstr .size 3 / bstr .size 5 / bstr .size 9
record-checks = [
  "io.github.siedelweber.pntransport.constraints", 1,
  ["bindings",
    ["label-branches", "trailer", ["at", [4]],
      [["pair", ["array-arity", 2]], ["extended", ["array-arity", 3]]]],
    ["label-branches", "params", ["type", "params"],
      [["empty", ["leading-bytes", h'00']], ["full", ["leading-bytes", h'01']]]]
  ],
  ["all",
    ["check", "stack-counts", ["for-type", "stack",
      ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]],
    ["check", "entry-lengths", ["for-type", "entry",
      ["extent-length", ["prefix", "u8-tagged-le-min", [0]], [1]]]],
    ["check", "head-trailer", ["iff", ["bytes-bit", [0], "le", 4, 31],
      ["eq", ["selected-alternative", "trailer"], ["literal", "extended"]]]],
    ["check", "amount-bound", ["le", ["bytes-uint", [5], "be", 8], 255]],
    ["check", "sections", ["or",
      ["all",
        ["eq", ["bytes-uint", [1], "le", 1], 0],
        ["not", ["present", [6]]],
        ["not", ["present", [7]]]
      ],
      ["all",
        ["eq", ["bytes-uint", [1], "le", 1], 1],
        ["present", [6]], ["present", [7]],
        ["check", "sections-in-count", ["eq", ["count", [6]], ["count", [2, 1]]]],
        ["check", "sections-out-count", ["eq", ["count", [7]], ["count", [3, 1]]]],
        ["check", "sections-nonempty", ["some-over", [[6], [7]],
          ["not", ["composite-empty",
            [["bytes-empty", [0]], ["collection-empty", [1, 1]]]]]]]
      ]
    ]]
  ]
]
```

**Argument (Combined obligations)** · `arg:constraints:descriptor-combined-obligations` The record shape is a generic byte structure; its amount ceiling of 255 exercises exact comparison rather than assigning meaning to that field. The section is empty exactly when its proof byte field and witness item collection are both empty. `for-type` covers stacks and entries in both root collections, the trailer, full parameters and section witnesses. Binding `params` is required even though no Boolean predicate reads its labels. The common `varint` union remains ordinary CDDL membership. Section lengths match their respective sibling item collections, not one another (`def:constraints:descriptor-logic-reading`).

**Example (Valid instance)** · `ex:constraints:descriptor-combined-instance` The following instance satisfies the combined descriptor contract (`def:constraints:descriptor-grammar-reading`).

**Listing (Instance value)** · `listing:constraints:descriptor-combined-instance` The following display gives the instance value fixed by this design.

```text
[
  h'00000080', h'01',
  [h'01', [[h'01', h'aa']]],
  [h'01', [[h'00', h'']]],
  [[h'00'], [h'01', [h'01', h'bb'], h'00000000', h'0000000000000000000000000000000000000000000000000000000000000000'], [h'00', []]],
  h'00000000000000ff',
  [[h'', [h'00', []]]],
  [[h'01', [h'00', []]]]
]
```

**Argument (Why the instance holds)** · `arg:constraints:descriptor-combined-validity` This instance holds. Its head has bit 31 set under little-endian interpretation and its trailer selects `extended`; its two parameter occurrences select `empty` and `full`. All prefix extents agree. The amount is 255. Only the output section has a nonempty proof, so the existential succeeds without confusing a physical two-item section with its declared composite emptiness (`def:constraints:descriptor-truth-and-locations`).

**Example (Exact bytes)** · `ex:constraints:descriptor-combined-bytes` The following is the complete deterministic body encoding, with whitespace ignored. `58 20` is followed by 32 zero octets for the last full-parameter field. No hash claim accompanies it (`def:constraints:descriptor-grammar-reading`).

**Listing (Instance hex)** · `listing:constraints:descriptor-combined-hex` The following display gives the instance hex fixed by this design.

```text
88 44 00 00 00 80 41 01
82 41 01 81 82 41 01 41 aa
82 41 01 81 82 41 00 40
83 81 41 00
84 41 01 82 41 01 41 bb 44 00 00 00 00 58 20
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
82 41 00 80
48 00 00 00 00 00 00 00 ff
81 82 40 82 41 00 80
81 82 41 01 82 41 00 80
```

**Example (Refusal cases)** · `ex:constraints:descriptor-combined-refusals` Each next row specifies an independent complete refused instance by replacing just the listed path in the valid value. Unless mentioned otherwise, structure still matches and the allowance suffices. Distinct outcomes mean distinct classifications/obligation positions; two different false relations do not need unrelated error variants (`inv:evidence:findings-stay-specific-to-their-evidence`).

**Table (Refusal outcomes)** · `tab:constraints:descriptor-combined-refusals` The following display gives the refusal outcomes fixed by this design.

|Replacement or removal|Completed result|
|----------------------|----------------|
|`[2,0] = h'02'`|Malformed `stack-counts`: one item present, two claimed.|
|`[2,1,0,0] = h'02'`|Malformed `entry-lengths`: one payload byte present, two claimed.|
|`[2,0] = h'fd0100'`|Nonconforming prefix spelling at `stack-counts`; 1 has a shorter encoding.|
|`[2,0] = h'fd'`|Malformed truncated prefix at `stack-counts`, despite its byte-string length satisfying the structural union.|
|`[2,0] = h'ff0000000001000000'`|Malformed unbacked extent 4,294,967,296 at `stack-counts`; no wrap or host-width unsupported result.|
|`[0] = h'00000000'`|Fails `head-trailer`; the complete selected label remains `extended`.|
|`[0] = h'000080'`|Structural nonconformance at the four-byte field before any bit test.|
|`[5] = h'0000000000000100'`|Fails `amount-bound`; 256 is greater than 255.|
|`[1] = h'00'`|Fails `sections`; present sections disagree with zero flag.|
|Remove both members 6 and 7|Fails `sections`; one flag requires them. Removing only one instead fails the structural optional-group shape.|
|`[6] = []`|Fails `sections-in-count` inside `sections`; a relation between existing collections, not an unbacked extent claim.|
|`[7] = [[h'01', [h'00', []]], [h'01', [h'00', []]]]`|Fails `sections-out-count`; two sections do not pair with one output item.|
|`[7,0,0] = h''`|Fails `sections-nonempty`; both collections now contain only composite-empty members.|
|`[4] = [[h'00']]`|Structural nonconformance: no trailer arm matches; no branch label exists.|
|`[4,0] = [h'02']`|Structural nonconformance: neither parameter arm matches.|

**Caveat (Completion limits)** · `cav:constraints:descriptor-example-completion` A zero-flag companion removes both section members and holds. A pair-trailer companion clears the top head bit and replaces the trailer with `[[h'00', h''], [h'01', h'cc']]`; it holds with the other valid fields unchanged. The two displayed unions are disjoint, so ambiguity requires a separate overlapping contract, not a contrived verdict for these bytes. A contract containing an unknown operator in an unchosen `or` arm is unsupported during preparation. Exhaustion before a listed completed check remains unfinished exhaustion; missing required supplied evidence remains evidence unavailable (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`rule:cbor:unambiguous-structural-alternatives`).

## Identifiers · `sec:constraints:descriptor-identifier-entries`

**Definition (Identifier allocation)** · `def:constraints:descriptor-identifier-reading` The following entries are allocated in the wire forms' identifier table (`tab:transport:wire-identifier-suffix-table`). Each suffix is appended to `io.github.siedelweber.pntransport`; edition is 1 for every entry below. These are vocabulary allocations, not repository statement labels. Exact extension identities remain in their suppliers' controlled namespaces. The `.pn` control spelling is provisional outside this library's declared vocabulary; public registration in the CDDL control-operator registry is a separate authorized act, not performed by this design.

**Table (Exact identifier families)** · `tab:constraints:descriptor-identifier-entries` The following display gives the exact identifier families fixed by this design.

|Suffix or explicitly enumerated suffix family|Meaning|
|---------------------------------------------|-------|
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

**Notation (Grammar tokens)** · `ntn:constraints:descriptor-short-tokens` The `nat`, `key`, `tag`, `at`, `type`, `array-arity`, `leading-bytes`, `leading-byte-set` and `extension` constructors, the order/set modes and byte orders are fixed productions of `.constraints` edition 1, not independently executable operators. Their meanings cannot change under that carrier identity either. Extension `identifier`/edition pairs are written in full in the descriptor. Built-in tokens are valid only under its explicit header. That header carries `.constraints` in full; the other identities above occur in discovery and unsupported-capability reports, not in descriptor bytes, so the wire forms' rule against an abbreviation table still holds. The wire forms' list of identifiers carried in full includes `.constraints` (`def:documents:wire-identifier-syntax-and-occurrence`). No automatic shortening or namespace inference applies to supplier identities.

## Focused evidence · `sec:constraints:descriptor-focused-evidence`

**Verification (Harness and dependencies)** · `verif:constraints:descriptor-focused-controls` Descriptor implementation depends on the common account and content-backed extents (`spec:execution:allowance-accounting-design`), selected-root views (`rule:cbor:selected-root-evaluation`) and general alternative selection (`rule:cbor:unambiguous-structural-alternatives`). Its guide completes the literal compiler, typed expression plan, branch/occurrence dependencies and metered iterative evaluator in the existing owners. A depth guard is removed last on its path, after resolution, operator walks, preparation, evaluation, printing, cloning and disposal are iterative, as the accounting conversion requires. Existing declaration tests are the integration home (`ci/check.sh:341`), with lower syntax/evaluator unit controls in their owning packages; generated adapters call the same plan. The controls consume the admitted shared fixture/account support and package-owned syntax/evaluator adapters described in (`cav:transport:foundation-testing-handoff`); no separate constraint harness, checker service or production consumer dependency is needed. Independent operator and prefix vectors retain their exact bytes and refusal neighbours; account snapshots and scoped allocation faults reach the actual evaluator, with inspection outside the measured operation. Before completion the guide fixes support APIs, vector identities, selected features/profiles, assertion routes and positive/refusal/stop/cleanup controls. The declaration-test locator remains operative until an accepted successor names the declaration commands, owner support and scoped byte-prefix reader lints; pending testing policy amendments do not change predicate meaning. Extension/association syntax discovery can land here without pretending the later admitted adapter and exact-set association capabilities are available.

**Table (Operator controls)** · `tab:constraints:descriptor-focused-controls` The following display gives the operator controls fixed by this design.

|Focused control|Basic confidence supplied|
|---------------|-------------------------|
|Literal preparation table|Refuse a root mismatch before descriptor work; header/edition dispatch, acyclic singleton extraction, duplicate ID and bad arity refusal, exact source retention; an unknown operator under a false guard is unsupported. Compare discovered full identifiers to the table.|
|Prefix and extent table|The stated transition hex, truncated/nonminimal/trailing forms, an exact magnitude wider than the host index type, equal/smaller/greater claims and a recording allocator refusing any claim-sized request before backing. Distinguish earlier bounded exhaustion.|
|Operand/logic table|Both byte orders and width failure; high bit; absence/null/empty; vacuous each versus false some; guarded optional paths; two-collection existential and composite emptiness. Exercise a terminal error under `not` and `or`.|
|Order/relation table|Strict versus nonstrict order, actual equality for duplicate keys, subset versus multiset multiplicity, unequal zip lengths and a two-field tuple comparator. No received sorting.|
|Both worked contracts|Equivalent constructed, owned and borrowed values produce the stated completed results; descriptor paths and bytes stay unchanged. Include the two valid companions and the separate overlap/refusal control from the general alternative-selection facility.|
|Capability boundary|One supplied prefix decoder and one predicate with declared costs, unknown support, absent evidence and an understated permit; zero resolver calls. A supplied-association operand is discovered but unsupported until its capability exists, then wrong/missing bindings never become false. Check digest-only 32-byte requirements references against the fixed procedure/kind, reject a tuple or wrong width, and distinguish the controlled uniqueness panic from an ordinary association refusal.|
|Extension vocabulary|Retain one scalar configuration root and one nested array root without flattening either. Preserve the negative major-type argument and literal byte/text distinctions. Check zero and repeated predicate positions, a union of admitted native kinds, an absent operand, and a reached wrong kind; preparation invokes no predicate and a skipped runtime operand supplies no finding (`dec:constraints:descriptor-extension-operands`).|
|Association finding carriage|Carry the association owner's missing, wrong, duplicate and extra findings with requirements identity, type, role and binding ID; distinguish an absent role from a present empty role using supplied owner results. Two bindings with equal projections retain separate findings. Pass a terminal finding through Boolean operators without turning it into false; release the caller's temporary vector before inspecting the retained diagnosis. This exercises the carrier, not an unspecified requirements encoding (`dec:constraints:descriptor-association-findings`).|
|Logical search and reservations|Compare the prescribed serial trace, completed quantities and first refusal using a linear physical search and an indexed realization for the same entries and account. Exercise hits at the first and last entries, a miss, duplicate IDs, unlike map-key kinds and exact string equality. Vary native layouts and excess physical capacity while keeping logical resource roles and growth fixed; compare full replacement quantities and their admission points (`dec:constraints:descriptor-logical-evaluation`), (`dec:constraints:descriptor-counter-growth`).|
|Iteration and account boundary|A deep descriptor and input beyond old implementation guards, on a thread whose stack is too small for a recursive walk of that depth, uses iterative paths including failure formatting/disposal; bounded and unbounded traces agree where both finish, with no reset between operators. Exact-limit/one-short uses the accepted accounting schedule rather than a second local quota.|

**Caveat (Further evidence)** · `cav:constraints:descriptor-evidence-scope` These are parameterized controls within the existing harness, not a request for exhaustive grammar fuzzing, all collection-size combinations or an optimizer conformance framework. Those are later work if a concrete risk warrants them. This document supplies no passing build/test result. Before the input-local facility's readiness notice, every supported path, including preparation and diagnosis, has no hidden finite cap; unfinished extension and association capabilities are explicitly identified rather than advertised by syntax acceptance alone (`rule:execution:counted-library-work`), (`rule:cbor:selected-root-evaluation`).

**Decision (Publication dependencies)** · `dec:constraints:descriptor-design-prerequisites` The adopted basis and wire forms are landed at `110babf51645ad03ab200ffdb35acf4560b4ebb1`. This descriptor design and its wire identifier entries specify the contract beneath an examined guide required before dependent implementation (`rule:practice:development-order`). The supplied-association reference is part of descriptor edition 1 and its identifier allocation in the repository wire table. It changes no published descriptor encoding, but it changes the edition-1 grammar that consumer contracts may already follow: the requirements reference in an `association` binding is now the 32-byte digest alone, not a three-item name. Descriptors without an association binding keep their bytes. A later edition of the charge schedule can change charges without changing predicate truth (`spec:execution:allowance-accounting-design`). A later semantic change follows (`rule:compatibility:one-meaning-per-identifier`). The standalone CDDL-document layout and adopted invariants remain unchanged (`dec:transport:faithful-view-and-typed-name-amendment`), (`rule:practice:development-order`). The foundation facility order and notice boundaries are fixed in (`tab:transport:foundation-production-dependencies`) and (`dec:transport:foundation-readiness-notices`).

## Remaining choices · `sec:constraints:descriptor-remaining-choices`

**Open Question (Requirements declaration form)** · `open:constraints:descriptor-requirements-form` The descriptor design owns the CDDL declaration form and extraction mapping for the role information in (`def:constraints:descriptor-association-requirements`), in agreement with the Foundation design's consumer at (`sig:composition:foundation-association-interface`). Neither the association binding's fields nor ordinary CDDL structure specifies how to read role multiplicity, permitted subject contracts, sum alternatives and naming/correspondence relations. Choosing a literal declaration vocabulary or a mapping from annotated CDDL positions requires that encoding and its source-binding argument; a reader cannot infer them from field names, digest widths or supplied subjects. Requirements extraction and association-dependent descriptor readiness wait for that form. The input-local operators, configuration vocabulary and carriage of an association owner's finding do not depend on choosing it (`dec:constraints:descriptor-association-reading`), (`rule:cbor:bound-constraint-extensions`), (`rule:composition:exact-supplied-subject-association`).

**Caveat (Descriptor design limits)** · `cav:constraints:descriptor-readiness-boundaries` Public registration and supplier admission remain open under (`open:constraints:descriptor-public-registration`) and (`open:constraints:descriptor-supplier-admission`). A divergence from the adopted rules is reported and cannot silently enlarge an accepted set under an existing identifier.
