# Native Serde for explicit CDDL values · `guide:cddl:native-serde`

**Abstract (Buildable syntax boundary)** · `abst:cddl:guide-boundary` This guide specifies the native CDDL model and text Serde change in `pn-cddl-serde` designed by (`spec:cddl:native-serde-design`) against `eb441d267b2d21c3c3714518b5a44a129341c499`. It specifies code to build; the implementation record is (`tab:transport:implementation-gaps`). Syntax preserves authored structure and received bytes, while resolution, contract admission, naming and instance checking retain their own owners (`cav:cddl:syntax-not-conformance`), (`dec:cddl:publication-handoff`).

## Interface contract · `sec:cddl:guide-interface`

**Caveat (Contract state)** · `cav:cddl:guide-contract-state` The CDDL design fixes the model and grammar contracts, the event records, the six typed operations, `CddlTextV1`, the round trips and the failure distinctions, including the located float decoding refusal (`tab:transport:design-waits`), (`dec:transport:component-guide-boundary`), (`dec:cddl:float-literal-decoding`). The declarations in this section that render those fixed contracts are this guide's frozen Interface contract: the node, rule, comment, name, unsigned, literal, span and gap records of (`sig:cddl:guide-model`); the builder and helper method set of (`sig:cddl:guide-builder`); the `CddlTextStyle`, `CddlText` and `ParsedCddl` accessors of (`sig:cddl:guide-text`); the borrowed operation set of (`sig:cddl:guide-format`); the `CddlFailure`, `SyntaxKind`, `ModelShape` and `DecodedLiteral` variants of (`sig:cddl:guide-failure`); the resolver lookup of (`sig:cddl:guide-resolver-lookup`); and the event layout of (`sig:cddl:guide-serde-events`). The provider-generic signatures of (`sig:cddl:guide-builder`), (`sig:cddl:guide-text`), (`sig:cddl:guide-format`) and (`sig:cddl:guide-resolver-lookup`) are partial freezes: their names, parameter roles and order, and result classes are frozen. Unresolved: the syntax port, provider lifetime and parameterization, its retained close fields and failure payload, and the owned read's failure ownership. Settles with (`open:cddl:concrete-account-binding`). The detached provider, the account adapter and shared admission remain evidence conditions (`open:cddl:guide-detached`), (`open:cddl:guide-admission`). A consumer may build on the frozen declarations and their method names, but may not treat an unresolved provider parameterization as settled.

**Signature (Consumed account core)** · `sig:cddl:guide-account-core` `pn_cbor_serde::account::{Allowance, Ceilings, begin, Count}` and the ten failure classes are consumed from (`sig:execution:allowance-guide-selection`), (`sig:execution:allowance-guide-failure-fixed`) in [the account guide](allowance-extents.md) at `1194a056c34ad10392bedf83da8ab50a56a48815`. The accepted account contract has `Allowance::{Bounded(Ceilings), Unbounded}`, `Ceilings { work, resolver_calls, allocation_request_bytes, storage_reservation_bytes, depth: Count }`, and `begin(Option<Allowance>) -> Context`. Its `Count`, `Context`, `Stop`, permits, leases, snapshots and failure payloads follow (`listing:execution:allowance-guide-count-proposal`), (`listing:execution:allowance-guide-capability-proposal`) and (`listing:execution:allowance-guide-failure-proposal`); their retained label spellings do not make those design-fixed declarations proposals (`dec:execution:allowance-guide-contract-status`). The CDDL package has no dependency on this core: `pn-document` owns the composed adapter and direct syntax callers provide an admitted provider (`dec:execution:accounting-package-ownership`), (`sig:cddl:syntax-account-port`).

**Signature (Proposed syntax port)** · `sig:cddl:guide-port-proposal` The following is the proposed CBOR-independent seam. It names each transfer so the CDDL and Accounting owners can decide one binding to the fixed common account. `Primitive` describes one actual syntax action and its resident operand lengths; the provider computes the common widening cumulative charge and owns the only balance. `Close` retains the provider and prepaid release authority after a productive borrow ends. Unresolved: the exact associated types, lifetimes, port failure carrier, re-entry and `Send` status. Settles with (`open:cddl:concrete-account-binding`). The common account's own `Count`, `Stop`, `ClosingLease` and failure classes are fixed by (`listing:execution:account-count-types`), (`listing:execution:account-capability-types`) and (`listing:execution:account-error-types`).

```rust
// pn_cddl_serde::accounting (private module), re-exported at crate root; unresolved
pub enum NaturalOp { Add, Subtract, Compare, Multiply }
pub enum Primitive { InspectOctets(usize), WriteOctets(usize), FixedScalars(usize),
    Natural { op: NaturalOp, left_limbs: usize, right_limbs: usize },
    Structural, FrameExit, IndexedAccess, Allocate { requested: usize },
    Release, AdapterDispatch, Observe }
pub trait SyntaxContext {
    type Failure: std::fmt::Debug;
    type Close<'a>: SyntaxClose<Failure = Self::Failure> + 'a where Self: 'a;
    fn admit(&self, phase: &'static str, primitive: Primitive) -> Result<(), Self::Failure>;
    fn observe_depth(&self, depth: usize) -> Result<(), Self::Failure>;
    fn hold_close<'a>(&'a self, phase: &'static str, bytes: usize)
        -> Result<Self::Close<'a>, Self::Failure>;
    fn failure(&self) -> Option<&Self::Failure>;
}
pub trait SyntaxClose {
    type Failure: std::fmt::Debug;
    fn enlarge(&mut self, bytes: usize) -> Result<(), Self::Failure>;
    fn settle(&mut self, bytes: usize);
    fn close(self) -> Result<(), Self::Failure>;
}
```

**Argument (Port admission)** · `arg:cddl:guide-port-admission` The provider must compute and charge the full primitive plus its administrative cost before the matching read, state transition or allocation request; a failed admission latches its original cause and starts no action. Octet runs split into 1,024-octet blocks, and `InspectOctets` and `WriteOctets` are only the relevant components of a block; a copy admits both. The `usize` arguments describe one resident action, never a cumulative counter or a language ceiling. The provider widens totals using its fixed `Count` and checks semantic depth separately. A retained close handle cannot mint productive allowance or reset the provider, and `settle` uses only prepaid credit. Unresolved: the mapping of these proposed event variants to exact primitive charges. Settles with (`open:cddl:concrete-account-binding`) and (`open:execution:account-operation-sequences`); the primitive schedule itself is fixed by (`tab:execution:account-primitive-charges`), (`dec:execution:account-widening-naturals`), (`dec:cddl:syntax-extents`).

**Signature (Public model)** · `sig:cddl:guide-model` The following public model surface has private storage and no ordinary `Clone`, `PartialEq` or `Hash`. A builder is the only authoring constructor; a parser may construct through its private checked draft. `NodeId` carries an arena coordinate and no resident-width language limit. `Span` offsets refer to original bytes, while `Gap` is a rendering atom coordinate. The node, rule, comment, name, unsigned, literal, span and gap declarations are frozen under (`dec:cddl:flat-syntax-model`), (`def:cddl:model-grammar-members`), (`tab:cddl:model-families`). Unresolved: the `'p` and `P` parameters and private retained-close fields of `Cddl`, the fragments and `CddlBuilder`. Settles with (`open:cddl:concrete-account-binding`); the cleanup obligation remains (`dec:cddl:syntax-cleanup`).

```rust
// pn_cddl_serde::ast; re-exported at crate root; frozen except provider parameters and close fields
pub struct NodeId { index: usize }
pub struct Gap { index: usize }
pub struct Span { pub start: usize, pub end: usize }
pub struct Cddl<'p, P: SyntaxContext + ?Sized> { arena: Vec<Node>, rules: Vec<Rule>,
    comments: Vec<Comment>, close: P::Close<'p> }
pub struct TypeFragment<'p, P: SyntaxContext + ?Sized> { arena: Vec<Node>, root: NodeId,
    comments: Vec<Comment>, close: P::Close<'p> }
pub struct GroupFragment<'p, P: SyntaxContext + ?Sized> { arena: Vec<Node>, root: NodeId,
    comments: Vec<Comment>, close: P::Close<'p> }
pub struct CddlBuilder<'p, P: SyntaxContext + ?Sized> { draft: Draft, context: &'p P }
pub struct Comment { pub gap: Gap, pub body: String }
pub struct Rule { pub name: Name, pub parameters: Option<Vec<Name>>,
    pub assignment: Assignment, pub body: RuleBody }
pub enum Assignment { Plain, TypeExtension, GroupExtension }
pub enum RuleBody { Type(NodeId), Group(NodeId) }
pub enum Node { Type(TypeNode), Type1(Type1Node), Type2(Type2Node),
    Group(GroupNode), GroupChoice(GroupChoiceNode), GroupEntry(GroupEntryNode) }
pub struct TypeNode { pub choices: Vec<NodeId> }
pub struct Type1Node { pub target: NodeId, pub operation: Option<Operation> }
pub struct Operation { pub operator: Operator, pub operand: NodeId }
pub enum Operator { InclusiveRange, ExclusiveRange, Control(Name) }
pub struct Type2Node { pub kind: Type2Kind }
pub enum Type2Kind { Literal(Literal), Name { name: Name, arguments: Option<Vec<NodeId>> },
    Parenthesized(NodeId), Map(NodeId), Array(NodeId), Unwrap { name: Name,
    arguments: Option<Vec<NodeId>> }, EnumInline(NodeId),
    EnumGroup { name: Name, arguments: Option<Vec<NodeId>> },
    Tagged { number: Option<Unsigned>, inner: NodeId },
    Representation { major: String, additional: Option<Unsigned> }, Any }
pub struct GroupNode { pub choices: Vec<NodeId> }
pub struct GroupChoiceNode { pub entries: Vec<GroupItem> }
pub struct GroupItem { pub entry: NodeId, pub comma: bool }
pub struct GroupEntryNode { pub occurrence: Option<Occurrence>, pub kind: GroupEntryKind }
pub enum GroupEntryKind { Member { key: Option<MemberKey>, value: NodeId }, Inline(NodeId) }
pub enum MemberKey { Type { key: NodeId, cut: bool }, Bareword(Name), Literal(Literal) }
pub enum Occurrence { Optional, OneOrMore,
    Bounded { lower: Option<Unsigned>, upper: Option<Unsigned> } }
pub enum Literal { Number { category: NumberCategory, spelling: String },
    Text { content: String }, Bytes { qualifier: String, content: String } }
pub enum NumberCategory { Integer, Float }
pub struct Name { text: String }
pub struct Unsigned { text: String }
impl Gap { pub fn at(index: usize) -> Self; }
impl Name {
    pub fn new<P: SyntaxContext + ?Sized>(text: String, context: &P)
        -> Result<Self, CddlFailure<P::Failure>>;
    pub fn as_str(&self) -> &str;
}
impl Unsigned {
    pub fn new<P: SyntaxContext + ?Sized>(text: String, context: &P)
        -> Result<Self, CddlFailure<P::Failure>>;
    pub fn as_str(&self) -> &str;
}
```

**Argument (Model authority)** · `arg:cddl:guide-model-authority` The source model is a depth-first postorder forest: each child precedes its parent, each node is reached once, rule order and comments retain their order, and all required repetitions are nonempty. The builder checks categories, reachability, unique ownership, grammar-valid spellings and permitted comment gaps. It renders and reparses authoring candidates to reject an alternate parse as `ModelShape`; the parser's internal finish omits that authoring reparse to avoid an unbounded loop (`dec:cddl:arena-normal-form`), (`dec:cddl:syntax-ambiguity`), (`def:cddl:comment-anchors`). `push` returns a draft handle that is valid only for later pushes, rules and fragment roots of the same draft; finishing assigns the canonical depth-first postorder numbering, so a draft handle does not index the finished model. `Literal`, `Type2Kind::Representation` and `Comment` are plain records, so their wrapper check runs at the builder boundary: `push` and `comment` refuse an invalid literal spelling or qualifier, a non-digit or multi-digit `major` and a comment body containing a line ending as `ModelShape::InvalidToken`, and `decode_literal` checks its argument the same way, so an unchecked spelling reaches neither a finished model nor a decoded value. An empty rule list, an empty Type or Group choice list and a present empty generic parameter or argument list refuse as `ModelShape::EmptyList`, while an empty group choice is accepted (`def:cddl:model-grammar-members`), (`tab:cddl:serde-event-layout`).

**Signature (Construction and helpers)** · `sig:cddl:guide-builder` The builder takes typed nodes rather than text snippets. A failed `push` leaves the draft and its retained hold closable; failed `finish` returns no finished value. `try_clone`, `try_equal` and `describe` use the caller's same provider and do not convert exhaustion into inequality. The method set, argument roles and success types are frozen under (`dec:cddl:model-equality`). Unresolved: the provider parameterization and port failure payload of these methods. Settles with (`open:cddl:concrete-account-binding`); located syntax failures follow (`def:cddl:syntax-failures`).

```rust
// pn_cddl_serde::ast; frozen method set, unresolved provider parameters
impl<'p, P: SyntaxContext + ?Sized> CddlBuilder<'p, P> {
    pub fn new(context: &'p P) -> Result<Self, CddlFailure<P::Failure>>;
    pub fn push(&mut self, node: Node) -> Result<NodeId, CddlFailure<P::Failure>>;
    pub fn rule(&mut self, rule: Rule) -> Result<(), CddlFailure<P::Failure>>;
    pub fn comment(&mut self, comment: Comment) -> Result<(), CddlFailure<P::Failure>>;
    pub fn finish(self) -> Result<Cddl<'p, P>, CddlFailure<P::Failure>>;
    pub fn finish_type(self, root: NodeId)
        -> Result<TypeFragment<'p, P>, CddlFailure<P::Failure>>;
    pub fn finish_group(self, root: NodeId)
        -> Result<GroupFragment<'p, P>, CddlFailure<P::Failure>>;
}
impl<'p, P: SyntaxContext + ?Sized> Cddl<'p, P> {
    pub fn rules(&self) -> &[Rule];
    pub fn node(&self, id: NodeId) -> Option<&Node>;
    pub fn comments(&self) -> &[Comment];
    pub fn try_clone<'q, Q: SyntaxContext + ?Sized>(&self, context: &'q Q)
        -> Result<Cddl<'q, Q>, CddlFailure<Q::Failure>>;
    pub fn try_equal<Q: SyntaxContext + ?Sized>(&self, other: &Cddl<'_, Q>, context: &P)
        -> Result<bool, CddlFailure<P::Failure>>;
    pub fn describe(&self, context: &P) -> Result<String, CddlFailure<P::Failure>>;
}
```

**Signature (Text and source handoff)** · `sig:cddl:guide-text` `ParsedCddl` keeps a separate immutable attachment. Borrowed reads retain the caller's source; owned reads move the caller's buffer and reserve its closing work before ownership transfer. `into_model` consumes the attachment and discards its source claim; `CddlText` is a new complete output buffer, never a rewrite of the received source. `CddlTextStyle` and the accessors `as_bytes`, `model`, `source_bytes`, `node_span`, `rule_span`, `comment_span` and `into_model` are frozen under (`def:cddl:retained-source`) and (`dec:cddl:publication-handoff`). Unresolved: the provider parameters, close fields, `Source::Owned` and `source_close` at the retained lease join. Settles with (`open:cddl:concrete-account-binding`).

```rust
// pn_cddl_serde::format; frozen accessors, unresolved provider parameters and owned source
pub enum CddlTextStyle { CddlTextV1 }
pub struct CddlText<'p, P: SyntaxContext + ?Sized> { bytes: Vec<u8>, close: P::Close<'p> }
pub enum Source<'s> { Borrowed(&'s [u8]), Owned(Vec<u8>) }
pub struct SourceSpans { nodes: Vec<Span>, rules: Vec<Span>, comments: Vec<Span> }
pub struct ParsedCddl<'s, 'p, P: SyntaxContext + ?Sized> {
    model: Cddl<'p, P>, source: Source<'s>, spans: SourceSpans,
    source_close: Option<P::Close<'p>>,
}
impl<'p, P: SyntaxContext + ?Sized> CddlText<'p, P> { pub fn as_bytes(&self) -> &[u8]; }
impl<'s, 'p, P: SyntaxContext + ?Sized> ParsedCddl<'s, 'p, P> {
    pub fn model(&self) -> &Cddl<'p, P>;
    pub fn source_bytes(&self) -> &[u8];
    pub fn node_span(&self, id: NodeId) -> Option<Span>;
    pub fn rule_span(&self, index: usize) -> Option<Span>;
    pub fn comment_span(&self, index: usize) -> Option<Span>;
    pub fn into_model(self) -> Cddl<'p, P>;
}
```

**Signature (Typed format operations)** · `sig:cddl:guide-format` `read_document`, `write_document`, `read_type`, `write_type`, `read_group` and `write_group` are the only native format entries. Borrowed input is the default; `read_owned_document` explicitly transfers an owned source. Fragments use the same event and close rules. No arbitrary user `Serialize` or `DeserializeSeed` callback enters this accounted route. The six borrowed operations are frozen in name, argument order and success type under (`dec:cddl:typed-entry-points`) and (`cav:cddl:serde-callback-boundary`). Unresolved: their provider parameterization and the owned read's failure ownership. Settles with (`open:cddl:concrete-account-binding`).

```rust
// pn_cddl_serde::format; re-exported at crate root; frozen operation set, unresolved provider parameters
pub fn read_document<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], context: &'p P)
    -> Result<ParsedCddl<'s, 'p, P>, CddlFailure<P::Failure>>;
pub fn read_owned_document<'p, P: SyntaxContext + ?Sized>(source: Vec<u8>, context: &'p P)
    -> Result<ParsedCddl<'static, 'p, P>, CddlFailure<P::Failure>>;
pub fn write_document<'p, P: SyntaxContext + ?Sized>(model: &Cddl<'_, P>,
    style: CddlTextStyle, context: &'p P) -> Result<CddlText<'p, P>, CddlFailure<P::Failure>>;
pub fn read_type<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], context: &'p P)
    -> Result<TypeFragment<'p, P>, CddlFailure<P::Failure>>;
pub fn write_type<'p, P: SyntaxContext + ?Sized>(model: &TypeFragment<'_, P>,
    style: CddlTextStyle, context: &'p P) -> Result<CddlText<'p, P>, CddlFailure<P::Failure>>;
pub fn read_group<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], context: &'p P)
    -> Result<GroupFragment<'p, P>, CddlFailure<P::Failure>>;
pub fn write_group<'p, P: SyntaxContext + ?Sized>(model: &GroupFragment<'_, P>,
    style: CddlTextStyle, context: &'p P) -> Result<CddlText<'p, P>, CddlFailure<P::Failure>>;
```

**Signature (Failures and literals)** · `sig:cddl:guide-failure` The caller receives the original provider failure inside `Account`, distinct from located syntax and authored-model refusals. `SyntaxKind` distinguishes invalid UTF-8, grammar and trailing input. A location can be returned without formatting; rich diagnostics consume account. Decoding yields the exact integer, decoded text or bytes beside the caller's original span; it does not narrow wide values. An integer's `magnitude_be` is its minimal big-endian magnitude, so zero is an empty magnitude with `negative` false and no decoded integer has a leading zero octet. A syntactically valid float remains printable and comparable as syntax, while `decode_literal` returns `UnsupportedLiteral` with its original span, as fixed by (`dec:cddl:float-literal-decoding`). The CDDL failure variants below are frozen under (`def:cddl:syntax-failures`) and (`dec:cddl:literal-spelling`). The common account's ten failure classes and their `Stop` and owned payloads are fixed by (`listing:execution:account-capability-types`) and (`listing:execution:account-error-types`). Unresolved: the syntax port's provider payload type `F` and its transfer into `Account(F)`. Settles with (`open:cddl:concrete-account-binding`).

```rust
// pn_cddl_serde::{format,ast}; frozen variants, unresolved payload F
pub enum CddlFailure<F> { Syntax { kind: SyntaxKind, span: Span },
    ModelShape { reason: ModelShape, node: Option<NodeId> },
    UnsupportedLiteral { span: Span }, Account(F) }
pub enum SyntaxKind { InvalidUtf8, Grammar, TrailingInput }
pub enum ModelShape { InvalidToken, InvalidEdge, WrongCategory, DuplicateEdge,
    Cycle, Unreachable, InvalidAnchor, EmptyList, AmbiguousPrint }
pub enum DecodedLiteral { Integer { negative: bool, magnitude_be: Vec<u8> },
    Text(String), Bytes(Vec<u8>) }
pub fn decode_literal<P: SyntaxContext + ?Sized>(literal: &Literal, span: Span, context: &P)
    -> Result<DecodedLiteral, CddlFailure<P::Failure>>;
```

**Argument (Failure and ownership)** · `arg:cddl:guide-failure-ownership` On any failed read, write, builder finish or literal decode, partial drafts and buffers close under their retained reservation before returning; no finished model or publication text escapes. Borrowed input remains caller-owned and byte-identical. Unresolved: whether an owned read failure returns or closes the transferred input under the retained syntax lease. Settles with (`open:cddl:concrete-account-binding`). A provider's original exhaustion, adapter violation, cancellation or returned host-resource failure stays distinguishable through `Account(F)` and does not become `Syntax` (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`dec:cddl:syntax-cleanup`).

**Signature (Resolver lookup)** · `sig:cddl:guide-resolver-lookup` The adapted resolver in `resolve.rs` owns lookup of a type name in the exact retained contract and returns its resolved definition with its source coordinates. Descriptor preparation in `pn-document` follows the returned definitions with its own metered frames, detects cycles and enforces its singleton literal subset, so this package takes on no descriptor semantics (`dec:constraints:descriptor-alias-ownership`), (`dec:cddl:typed-document-interface`). The adapted `RuleTable::build` borrows the retained model, `ParsedCddl::model`, so the table answers for exactly the parsed contract while `ParsedCddl` keeps its source. `lookup` answers as the existing `get` does, the contract's own rule before the standard prelude with every `/=` and `//=` folded into `body`, and admits its name comparisons through the provider before making them (`dec:cddl:syntax-charge-mapping`). `rules` lists, in model order, the indices in `Cddl::rules` of the plain rule and each augmentation that define the name, and is empty for a prelude rule; `Cddl::rules` gives each authored body handle and `ParsedCddl::rule_span` its source coordinates, so the lookup needs no second span type or source copy. `lookup` and `rules` are a partial freeze: their names, parameter roles and order, and result classes are frozen. Unresolved: the provider parameterization and account failure carrier of `lookup` and of the adapted `RuleTable::build`. Settles with (`open:cddl:concrete-account-binding`).

```rust
// pn_cddl_serde::resolve; re-exported at crate root; partial freeze
impl ResolvedRule {
    pub fn rules(&self) -> &[usize];
}
impl RuleTable {
    pub fn lookup<P: SyntaxContext + ?Sized>(&self, name: &Name, context: &P)
        -> Result<Option<&ResolvedRule>, CddlFailure<P::Failure>>;
}
```

**Signature (Serde events)** · `sig:cddl:guide-serde-events` The manual `serde_core::Serialize` implementations for the model and fragments and context-bearing `DeserializeSeed` implementations use exactly (`tab:cddl:serde-event-layout`) and (`tab:cddl:serde-node-records`): `Cddl` has `arena, rules, comments`; fragments have `arena, root, comments`; `Node` is the six-category enum; `NodeId` and `Gap` are canonical unsigned decimal strings. The backend rejects duplicate, unknown and missing fields, wrong variants and wrong root category; `deserialize_any` and `deserialize_ignored_any` do not forgive them. Both sides report `is_human_readable = true`. The backend is private, so no public arbitrary Serde entry is promised (`def:cddl:serde-events`), (`dec:cddl:native-format-boundary`).

## Behavior and implementation · `sec:cddl:guide-recipe`

**Procedure (Syntax owner)** · `alg:cddl:guide-syntax-recipe` In `packages/cddl-serde/src/ast.rs`, replace recursively owned syntax with the flat postorder records above; `lex.rs` validates UTF-8 and exact leaf spellings without numeric narrowing; `parse.rs` uses explicit continuation frames and ordered grammar alternatives from RFC 8610 Appendix B. It appends each node after children, records original spans, validates end of input and does not resolve names. `comments.rs` stores exact bodies after `;` at grammar-admitted atom gaps. The parser neither relocates directives nor splits their arguments (`dec:cddl:syntax-language-extent`), (`alg:cddl:iterative-syntax`), (`dec:cddl:directive-preservation`).

**Procedure (Render and Serde)** · `alg:cddl:guide-format-recipe` In `print.rs`, traverse postorder handles with explicit frames, emit atoms and anchored comments under (`tab:cddl:text-layout`), and buffer one complete `CddlTextV1` output. `format/ser.rs` collects audited fixed-depth Serde events into a checked flat draft before that renderer; `format/de.rs` parses one flat draft and exposes it through strict visitors to the model seed. `format.rs` owns typed entry points. No recursive handle expansion, generic value intermediate, schema inference or second parser is introduced (`dec:cddl:serde-execution`), (`dec:cddl:text-style`).

**Procedure (Derived views)** · `alg:cddl:guide-derived-recipe` In `resolve.rs`, `schema.rs` and `publication.rs`, adapt existing resolved-schema preparation to arena access and iterative continuations while retaining its explicit refusal and source distinction. The adapted resolver supplies the accounted name lookup of (`sig:cddl:guide-resolver-lookup`) over the borrowed retained model; following an alias, detecting a cycle and enforcing a literal subset stay with descriptor preparation (`dec:constraints:descriptor-alias-ownership`). A syntax read alone does not call resolution or establish document identity. `accounting.rs` holds the leaf port and local close state; `pn-document/src/cddl_account.rs` supplies the composed common-account adapter using the same account selected for the outer operation. Exact adapter code waits for the account join; no private fallback meter may fill the gap (`impl:cddl:resolved-schema-integration`), (`dec:cddl:production-handoff`), (`dec:execution:accounting-package-ownership`).

**Argument (Accounting and disposal)** · `arg:cddl:guide-accounting-proof` Each inspected source octet, token transition, Serde field, comparison, copied byte, allocation request and release follows the primitive and composed charges in (`tab:execution:account-primitive-charges`) and (`tab:execution:account-composed-charges`), including administrative width growth. Admission precedes action, cursor backtracking never refunds a charge, and a latched refusal stops productive work. The syntax driver records a returned host, source or storage failure, cancellation or adapter-contract violation from a started action in the provider's first-cause latch before return, which on the composed route is the common account's latch; later productive calls return that cause, while prepaid closing remains available (`dec:execution:account-started-failure`). Unresolved: the syntax port route that records such a cause. Settles with (`open:cddl:concrete-account-binding`). Depth is logical syntax depth: a body root is one and each ownership edge adds one; siblings do not add. Each model, draft, copied source and output buffer holds or enlarges prepaid close authority before acquisition or growth. Normal drop and partial-construction unwinding use iterative reserved closure without fresh productive allowance. Host allocation failure remains distinct from exhaustion (`dec:cddl:syntax-charge-mapping`), (`def:cddl:syntax-depth`), (`dec:cddl:syntax-cleanup`).

**Caveat (No asynchronous protocol)** · `cav:cddl:guide-no-async` The syntax entry points are synchronous and expose no poll, wake or cancellation handle. A provider-origin cancellation is retained as its own failure class; the package does not invent an execution scheduler or copy an allowance into a new account (`dec:cddl:typed-entry-points`), (`def:cddl:syntax-failures`).

## Trace and focused evidence · `sec:cddl:guide-evidence`

**Table (Implementation trace)** · `tab:cddl:guide-trace` Each row identifies the code region, its governing reason and the narrow assertion or validation boundary. Assertions must cite an already adopted invariant and include a valid neighbour plus a deliberately broken control; untrusted text and model drafts receive ordinary refusals (`rule:practice:assertion-labels`), (`rule:practice:compiled-definitions`).

|Region|Reason and check|
|------|----------------|
|`ast.rs`, builder finish|(`dec:cddl:arena-normal-form`): check private postorder forest and categories before publication; reject malformed caller draft as `ModelShape`, with valid adjacent node and duplicate/cyclic edge controls.|
|`parse.rs`, `lex.rs`|(`alg:cddl:iterative-syntax`): validate source extent and complete grammar before success; broken UTF-8 and trailing input must reach located refusal, while valid neighbours parse.|
|`lex.rs`, `decode_literal`|(`dec:cddl:literal-spelling`): decode exact spelling to its exact value without a machine-width conversion; the wide-integer neighbour decodes to its minimal magnitude, while a malformed escape in a caller-built literal refuses as `ModelShape::InvalidToken` and a valid float literal returns `UnsupportedLiteral` at its span (`dec:cddl:float-literal-decoding`).|
|`print.rs`, `comments.rs`|(`inv:representation:faithful-representation-retains-presentation`): preserve authored literal/comma/comment content; compare valid spelling neighbours and deliberately changed spelling without treating resolved equality as model equality.|
|`format/{ser,de}.rs`|(`dec:cddl:serde-execution`): strict event categories and visitor fields; valid record neighbour and duplicate/wrong-field control return a refusal.|
|`accounting.rs`, adapter|(`inv:execution:exhaustion-cannot-masquerade-as-completion`): after a one-short admission no action or completed value; exact neighbour completes, with recorded latch and prepaid close.|
|`resolve.rs`, `schema.rs`, `publication.rs`|(`cav:cddl:syntax-not-conformance`): syntax success cannot assert resolution or contract admission; unresolved-name neighbour reaches the existing resolver refusal.|

**Table (Path to case selection)** · `tab:cddl:guide-cases` Package tests use literal expected bytes from `pn_transport_test_fixtures::text::cddl_cases` for source and spelling cases, with owner-local cases for exact arena edges, event faults and account transitions. The two vector identifiers below are requested additions, not claims that fixture code already exists. The recorder observes a real provider and actual allocation site; it cannot itself qualify a standalone provider (`def:testing:shared-vector`), (`dec:testing:design-text-provider`), (`verif:cddl:native-serde-controls`).

|Case and vector ID|Changed path and expected observation|
|------------------|-------------------------------------|
|`syntax_families`, owner-local corpus table|Each rule, Type2, occurrence, key/cut, generic, empty group and comment family survives model/text/model equality; output follows `CddlTextV1`.|
|`fixed_point_and_controls`, owner-local source table|For each accepted source row, writing the parsed model gives N and reading and writing N gives exactly N; an unknown control and an unresolved name parse without semantic evaluation, and their explicit resolution reaches the resolver's own refusal.|
|`descriptor_literals`, owner-local source table|An authored `.pn` control literal and an alias rule retain ordered literal spelling and node spans; `lookup` of the alias name returns a rule whose `rules` holds the alias rule's index, whose `rule_span` is the authored rule's span, and an undefined name returns `None`; an escaped text literal and a hexadecimal byte literal decode to their exact values; writing the parsed contract creates separate text and leaves the retained source unchanged.|
|`deep_iteration`, owner-local generated draft|Syntax nested beyond the old depth guard completes on a deliberately small stack under sufficient bounded and unbounded providers through read, write, Serde, `try_equal`, `try_clone`, `describe`, ordinary drop and a partial-construction failure.|
|`source_and_layout`, `cddl-source-crlf-v1`|Input `; @pn-version 1 0 0\r\nr=0x18\r\n` retains those exact bytes; normalized output is `; @pn-version 1 0 0\nr = 0x18\n`, separate from the source.|
|`literal_values`, `cddl-wide-literals-v1`|Input `r=18446744073709551616\n` yields normalized `r = 18446744073709551616\n` and decodes the integer to exact magnitude bytes `01 00 00 00 00 00 00 00 00`; owner-local neighbours cover escaped text, hexadecimal bytes and wide occurrence bounds.|
|`float_literal`, owner-local source row|Input `r=1.5\n` parses and writes `r = 1.5\n`; decoding its number returns `CddlFailure::UnsupportedLiteral` with the original literal span, while an adjacent integer decodes exactly (`dec:cddl:float-literal-decoding`).|
|`bad_events`, owner-local event records|Unknown, duplicate and missing fields, wrong variant and root category refuse; valid neighbour succeeds.|
|`shape_and_syntax`, owner-local drafts and source|Invalid token, trailing bytes, bad edge category, duplicate edge, cycle, unreachable node, bad anchor, empty required list and authored ambiguity refuse at their respective boundaries, while an empty group choice is accepted.|
|`account_and_close`, owner-local provider controls|Default, zero, exact, one-short and unbounded provider selections; one-short latches without later action; returned host failure stays distinct; retained and partial resources close from prepaid authority.|
|`detached_provider`, detached consumer control|An admitted caller-owned provider reads, writes, refuses and closes retained model/text after the call; selected graph has no CBOR or execution package edge.|

**Procedure (Verification selections)** · `alg:cddl:guide-verification` From repository root use the current `ci/check.sh` entry for the selected change and run `cargo +nightly test -p pn-cddl-serde --features test-support --offline --locked --profile gate` and its `--release` selection as required by (`tab:testing:shared-support-commands`). Because the change migrates the existing syntax callers in (`tab:cddl:guide-shared-requests`), the combined check also runs the Document and Envelope gate and release rows of (`tab:testing:shared-support-commands`), whose `derive` selection compiles the `pn-document-derive` caller. Add the detached `testing/verification/consumers/cddl-serde` manifest's locked, offline gate and release tests when its actual admitted provider exists. Run focused deep syntax on a deliberately small stack and under bounded and unbounded providers, including equality, clone, diagnostics and drop. Exact compiler, target, tool provenance, exit results and wall times belong to the execution record; no passing run is claimed here (`verif:cddl:native-serde-controls`), (`rule:practice:documentation-verification`).

**Argument (Evidence limit)** · `arg:cddl:guide-evidence-limit` A model/text/model witness tests the finite selected grammar rows and renderer, not all grammar strings. The small-stack case tests the converted reachable traversals; a recording callback tests charge order but cannot prove a production standalone provider's retained lifetime. The detached consumer and actual account adapter are separate required joins before claiming their boundaries work (`cav:cddl:account-adapter-assumption`), (`prin:practice:review-confidence`).

## Files and integration requests · `sec:cddl:guide-integration`

**Procedure (Exclusive source)** · `alg:cddl:guide-owned-files` The `pn-cddl-serde` source owner edits `packages/cddl-serde/src/ast.rs`, `parse.rs`, `lex.rs`, `print.rs`, `resolve.rs`, `schema.rs`, `publication.rs`, `comments.rs`, and adds `format.rs`, `format/ser.rs`, `format/de.rs`, `accounting.rs` and `test_support.rs`, the last compiled only under `test-support` for the local recording provider. It adapts the existing `packages/cddl-serde/tests/schema_values.rs` to the flat model and adds `packages/cddl-serde/tests/native_format.rs` for the cases of (`tab:cddl:guide-cases`) other than the detached consumer. This replaces the reachable recursive, depth-limited route while retaining one parser, printer and resolved-schema meaning. The exact corpus transcription at `packages/cddl-serde/tests/corpus/rfc8610-abnf.txt` is an input to extend only if a missing grammar production is found (`impl:cddl:existing-syntax-owner`), (`dec:cddl:production-handoff`).

**Table (Shared-file requests)** · `tab:cddl:guide-shared-requests` The owning integrator for each path applies the concrete edit once the interface it depends on is frozen here or, for an unresolved join, settled; this guide changes none of them (`dec:cddl:package-surface`), (`rule:testing:shared-file-owner`).

|Owning repository role and path|Exact requested edit|
|-------------------------------|--------------------|
|`pn-cddl-serde` package root owner: `packages/cddl-serde/src/lib.rs`|Retain `ast` as the model owner and its `syntax` alias, add `pub mod format; mod accounting;` and `#[cfg(feature = "test-support")] pub mod test_support;`, and re-export the accepted `Cddl`, builder, fragments, literal decoder, text/source wrappers, syntax port, failures and six typed operations from those modules. Replace the root re-exports `comments::{Comment, CommentPosition, CommentValue}` and `lex::{Span, SyntaxError}` with the `ast` `Comment` and `Span` and the `format` failures, since the crate root cannot export two `Comment` or `Span` types; retain the explicit `ResolvedSyntax`/`Schema` preparation route.|
|`pn-cddl-serde` package manifest owner: `packages/cddl-serde/Cargo.toml`|Add workspace `serde_core` with `features = ["alloc"]` to normal dependencies; include native format in ordinary features; add `[features] test-support = []` for the local recorder support only, and `pn-transport-test-fixtures` as a development dependency of the package tests; do not add `pn-cbor-serde`, `pn-document`, CBOR or derive dependencies.|
|Workspace dependency owner: root `Cargo.toml`, `Cargo.lock`|Join the package's `serde_core` alloc selection to the existing workspace pin and update the lock only if resolution changes; retain the one admitted Serde source.|
|`pn-document` package owner, sole writer: new `packages/document/src/cddl_account.rs` and its `mod cddl_account;` registration in `packages/document/src/lib.rs`|After the account binding is accepted, implement the accepted `SyntaxContext` port over the existing common account context, forwarding primitive admission, latched failure and owned prepaid closing; export it only on the document composition route. Do not select another allowance.|
|`pn-document` package owner: `packages/document/src/{lib,evidence,publication}.rs`, `packages/document/src/evaluation/{mod,prepared,borrowed,control}.rs`, `packages/document/tests/declarations.rs`; `pn-document-derive` package owner: `packages/document-derive/src/document.rs`; `pn-envelope` package owner: `packages/envelope/src/{case,declaration,declaration_evidence}.rs`, `packages/envelope/src/theory/{mod,fragment}.rs`, `packages/envelope/tests/declarations.rs`|In the same complete build as the syntax change, migrate each use of changed syntax access: recursive `ast`/`syntax` matches on `Type`, `GroupEntryKind`, `OccurKind`, `Operator`, `Operation`, `RuleBody` and `Name`, and the helpers `ast::entry_key` and `ast::member_key_uint`, become `Cddl::node` lookups over `NodeId` with an explicit frame stack; `lex::NumberToken` and `lex::ByteQual` value reading becomes `decode_literal`; `printer` text comparison becomes `write_document` or `try_equal`; `Comment`, `CommentPosition` and `CommentValue` become the `ast` `Comment` gap and exact body, with directive interpretation left to contract admission; `parse::parse` becomes `read_document` through the composed adapter, so these call sites wait for the account binding. `ResolvedSyntax`, `RuleTable`, `resolve::resolve`, `Schema`, `SchemaBuilder`, `parse_schema` and `write_schema` keep their meaning on the resolved route, and `SchemaLimits` bounds only that route until its reachable helpers are converted (`dec:cddl:syntax-extents`). The `pn-document` package owner joins these edits with the other changes requested of the same `evaluation` files.|
|Testing fixture owner: `testing/fixtures/src/lib.rs`|Add `cddl-source-crlf-v1` and `cddl-wide-literals-v1` with the exact input/output bytes in (`tab:cddl:guide-cases`), sources (`ex:cddl:source-round-trip`) and (`dec:cddl:literal-spelling`), and edition `[1, 0, 0]`; keep product imports out.|
|Testing verification owner: `testing/verification/consumers/cddl-serde/Cargo.toml`, its lock and test source|Add a detached consumer only with an admitted caller-owned provider; select actual read/write/refusal/retained-close and absence of CBOR and execution edges under gate and release.|
|Shared testing guide owner: `docs/testing.md`|At the code commit that creates the cases, add index rows for the actual `packages/cddl-serde/tests/` files, the two `cddl-*` vector IDs above, selected `test-support` feature, gate/release commands and detached consumer; do not state those files exist in the guide-only change.|
|Package documentation owner: `packages/cddl-serde/README.md`|At the implementation commit, replace recursive/current-limit examples with explicit `CddlBuilder`, typed read/write, exact source handoff and a warning that parsing does not resolve or admit a contract.|
|Status entry owner: `docs/design/transport-design-status.md`|When the code lands, record the deferred entries of (`cav:cddl:guide-backlog`) in the completion record beside (`tab:transport:implementation-gaps`).|

**Argument (Dependency join)** · `arg:cddl:guide-join` Complete build requires the concrete CDDL port/close binding, actual common-account code, accepted shared test support and admitted development roots. The text package remains independently usable only after its standalone provider is qualified by actual detached evidence. Typed document admission, descriptor preparation, scalar authors and later public adapters consume this package's accepted interface and must re-examine any changed signature; their own guide contracts do not settle this package's open account port (`open:cddl:concrete-account-binding`), (`dec:cddl:typed-document-interface`).

## Compatibility, conditions and examination · `sec:cddl:guide-closure`

**Argument (Compatibility boundary)** · `arg:cddl:guide-compatibility` Existing recursive syntax access and print-based comparison must migrate to the flat checked model and accounted `try_equal`, with callers that need resolution invoking it explicitly. `CddlTextV1` identifies the new layout; it does not rename an old received contract or replace original source. Exact document identity and descriptor semantics remain with their designs. Public registration of `.pn`, registry publication and compatibility notices are separate authorized acts, not side effects of this syntax change (`dec:cddl:text-style`), (`impl:cddl:resolved-schema-integration`), (`rule:compatibility:one-meaning-per-identifier`).

**Open Question (Binding and ownership)** · `open:cddl:guide-binding` The Accounting and CDDL design owners must join the CBOR-independent syntax port to the fixed common account, including primitive-to-cost mapping, the port failure carrier, retained close authority, provider re-entry and thread traits, and owned-input failure ownership. The account's `Count`, `Context`, `Stop`, `ClosingLease` and ten failure classes are fixed in (`sec:execution:account-concrete-interface`) and (`sig:execution:account-error-interface`); they do not themselves determine the CDDL leaf port. Unresolved: the concrete syntax port and lease binding. Settles with (`open:cddl:concrete-account-binding`). The account operation sequence, element layout and growth policy remain separately open under (`open:execution:account-operation-sequences`); builder/code acceptance that relies on either waits for its provider join.

**Open Question (Standalone qualification)** · `open:cddl:guide-detached` The CDDL and Testing design owners must accept an admitted caller-owned standalone provider and actual detached read/write/refusal/retained-close evidence, including its selected dependency graph. A local `MeterRecorder` demonstrates local charge observations only; it cannot close this condition (`cav:cddl:account-adapter-assumption`), (`dec:testing:design-text-provider`).

**Open Question (Shared admission)** · `open:cddl:guide-admission` The tool-admission owner and testing integration owner must supply exact admitted tool releases, fixture and verification roots, dependency and lock records, and current-entry selections before the test and detached-consumer shared edits are claimed as implemented. Package root and workspace changes remain requests until their sole owners apply them (`cav:testing:shared-tools-unresolved`), (`cav:testing:tools-open`).

**Argument (Float literal decoding)** · `arg:cddl:guide-float-literal` A float-category number remains valid CDDL syntax with its exact spelling, so parsing, rendering and model equality accept it. Exact-value decoding returns `CddlFailure::UnsupportedLiteral { span }` at the original literal span; it does not approximate the value or recast the refusal as malformed source or model shape. This keeps syntax coverage separate from the interpreter's supported value domain (`dec:cddl:float-literal-decoding`), (`cav:cddl:syntax-not-conformance`).

**Caveat (Further tests)** · `cav:cddl:guide-backlog` Two risk-backed entries in the form of (`def:testing:deferred-test`) belong to the `pn-cddl-serde` package owner. First, seeded random combinations of corpus productions, comment gaps and literal spellings through model/text/model equality and the text fixed point put (`def:cddl:round-trip-guarantees`) and (`dec:cddl:syntax-ambiguity`) at risk: an interaction of ordered alternatives, comment anchoring or comma presence could render text that reparses to another model. The selected family and fixed-point rows reach each family separately but not their combinations, which is breadth beyond the focused floor of (`verif:cddl:native-serde-controls`); the trigger is a grammar fix, a new style identifier or a failure in those rows, and the form is a seeded generator over the fixture rows. Second, sustained retention of models, parsed sources and text across many productive calls puts (`dec:cddl:syntax-cleanup`) at risk: a close reservation could leak or settle twice under churn. `account_and_close` closes each resource kind once, not under sustained churn, which the design leaves to backlog stress work; the trigger is a retention defect in the account adapter or detached consumer, the form is a long-running churn target, and the Accounting design owner joins its review.

**Verification (Separate examination)** · `verif:cddl:guide-examination` Independent guide examination checks the CDDL design and basis trace, interface joins, grammar/event completeness, exact file ownership and the focused controls above under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). A later code examination checks actual implementation, real backing, account transitions and selected gate/release results. The status entry records guide and code acceptance by their actual commits; this guide's existence is neither a code result nor a readiness notice (`rule:practice:completion-record`), (`tab:transport:implementation-gaps`).
