# Native Serde for explicit CDDL values · `guide:cddl:native-serde`

**Abstract (Buildable syntax boundary)** · `abst:cddl:guide-boundary` This guide renders the native CDDL model and text Serde contract in `pn-cddl-serde` under (`spec:cddl:native-serde-design`). Syntax preserves authored structure and received bytes, while resolution, contract admission, naming and instance checking retain their own owners (`cav:cddl:syntax-not-conformance`), (`dec:cddl:publication-handoff`).

## Interface contract · `sec:cddl:guide-interface`

**Caveat (Contract state)** · `cav:cddl:guide-contract-state` The CDDL design fixes the model and grammar contracts, event records, typed operations, `CddlTextV0`, round trips, failure distinctions and provider ownership (`dec:transport:component-guide-boundary`), (`dec:cddl:typed-entry-points`), (`dec:cddl:syntax-account-binding`). The Rust declarations here are frozen in full: names, field spellings, lifetimes, parameter roles and order, and result types. Their provider-associated types belong to the frozen port of (`sig:cddl:guide-port`), so no signature here is a partial freeze. Two renderings this guide owes are not supplied: the retained-failure carrier of (`cav:cddl:guide-failed-close-carrier`) and the complete primitive occurrence map of (`cav:cddl:guide-primitive-limit`). Unresolved: production qualification of the common binding and a standalone provider through actual read, write, original-failure and retained-close evidence. Settles with (`open:cddl:concrete-account-binding`).

**Signature (Consumed account core)** · `sig:cddl:guide-account-core` Composed roots select `pn_cbor_serde::account::{Allowance, Ceilings, begin, Count}` once, then lend the selected account's `Lane` through the `pn-document` adapter. The binding wraps `Stop` by loan and `OwnedClosingLease` by owned close, without copying a failure or selecting another balance (`sig:execution:account-selection-interface`), (`listing:execution:account-capability-types`), (`dec:cddl:syntax-account-binding`). The CDDL package has no dependency on this core; direct syntax callers supply an admitted provider (`dec:execution:accounting-package-ownership`), (`sig:cddl:syntax-account-port`).

**Signature (Syntax port)** · `sig:cddl:guide-port` The CBOR-independent `SyntaxContext` port has provider-associated borrowed permits, reservations and failure loans, plus an owned `Close` without a productive-borrow lifetime. A permit separates admission from start and backing success or failure; custody acceptance and release completion are separate signals. An uncompleted permit never asserts acquisition or release. `SyntaxClose` enlarges before growth, settles only prepaid work and returns its unclosed owner on a failed close. The `pn-document` adapter borrows the common `Lane`, wraps `Stop` without copying its payload and wraps `OwnedClosingLease` for retained resources. Setup promotes `Context` to `OwnedAccount` before a productive borrow; promotion failure returns the context and a borrowed-only owner is refused before retaining a result. The binding is local and gives no `Send` or `Sync` guarantee (`sig:cddl:syntax-account-port`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-reservation-custody`).

```rust
// pn_cddl_serde::accounting (private module), re-exported at crate root; frozen roles
pub enum NaturalOp { Add, Subtract, Compare, Multiply }
pub enum Primitive { InspectOctets(usize), WriteOctets(usize), FixedScalars(usize),
    Natural { op: NaturalOp, left_limbs: usize, right_limbs: usize },
    Structural, FrameExit, IndexedAccess, Observe }
pub trait SyntaxContext {
    type Failure<'a>: std::fmt::Debug where Self: 'a;
    type Permit<'a> where Self: 'a;
    type Reservation<'a> where Self: 'a;
    type StartedFailure: From<std::collections::TryReserveError>;
    type Close: SyntaxClose;
    fn admit<'a>(&'a self, phase: &'static str, primitive: Primitive)
        -> Result<Self::Permit<'a>, Self::Failure<'a>>;
    fn start<'a>(&'a self, permit: Self::Permit<'a>) -> Result<(), Self::Failure<'a>>;
    fn reserve<'a>(&'a self, phase: &'static str, bytes: usize)
        -> Result<Self::Reservation<'a>, Self::Failure<'a>>;
    fn start_resource<'a>(&'a self, reservation: &mut Self::Reservation<'a>)
        -> Result<(), Self::Failure<'a>>;
    fn acquired<'a>(&'a self, reservation: Self::Reservation<'a>)
        -> Result<Self::Close, Self::Failure<'a>>;
    fn failed<'a>(&'a self, reservation: Self::Reservation<'a>, cause: Self::StartedFailure)
        -> Self::Failure<'a>;
    fn admit_custody<'a>(&'a self, phase: &'static str, bytes: usize)
        -> Result<Self::Reservation<'a>, Self::Failure<'a>>;
    fn accept_custody<'a>(&'a self, reservation: Self::Reservation<'a>)
        -> Result<Self::Close, Self::Failure<'a>>;
    fn fail<'a>(&'a self, cause: Self::StartedFailure) -> Self::Failure<'a>;
    fn observe_depth<'a>(&'a self, depth: usize) -> Result<(), Self::Failure<'a>>;
    fn failure<'a>(&'a self) -> Option<Self::Failure<'a>>;
}
pub trait SyntaxClose: Sized {
    type Failure: std::fmt::Debug;
    fn failure(&self) -> Option<&Self::Failure>;
    fn enlarge(&mut self, bytes: usize) -> Result<(), &Self>;
    fn settle(&mut self, bytes: usize) -> Result<(), &Self>;
    fn close(self) -> Result<(), Self>;
}
```

**Argument (Port admission)** · `arg:cddl:guide-port-admission` The provider admits a complete primitive, its administrative charge and any counter growth before the matching action. `start_resource` spends an admitted request before backing; `acquired` adds retained capacity only after backing succeeds, while `failed` latches the returned cause without adding live capacity. `admit_custody` prepares already owned content with zero request delta, then `accept_custody` transfers its responsibility; refusal before acceptance leaves ownership with the caller. `fail` records an operational cause from another started action. A host backing failure reaches `failed` as `StartedFailure::from` the returned `TryReserveError`. Releasing a retained resource settles its prepaid release work through `settle`, releases the backing, then consumes `close` as the release-completion signal; a failed `close` returns the unclosed owner with its remaining obligation (`dec:execution:account-owned-closing`). The resource methods carry the allocation and release primitives, so a syntax caller does not also submit them through `admit`. A copied octet has one source inspection and one destination write in the same logical block. `usize` addresses a resident action; the logical quantity and cumulative counters use widening `Count`. A nested call reuses the provider without a held mutable guard and a latched re-entry returns the original stop. A retained close cannot admit productive work (`dec:cddl:syntax-account-binding`), (`dec:execution:account-reservation-custody`), (`def:execution:account-primitive-blocks`).

**Signature (Public model)** · `sig:cddl:guide-model` The following public model surface has private storage and no ordinary `Clone`, `PartialEq` or `Hash`. A builder is the only authoring constructor; a parser may construct through its private checked draft. `NodeId` carries an arena coordinate and no resident-width language limit. `Span` offsets refer to original bytes, while `Gap` is a rendering atom coordinate. `Cddl` and its fragments retain owned close authority independently of the productive provider loan. The node, rule, comment, name, unsigned, literal, span and gap declarations are frozen under (`dec:cddl:flat-syntax-model`), (`def:cddl:model-grammar-members`), (`tab:cddl:model-families`), (`dec:cddl:syntax-account-binding`).

```rust
// pn_cddl_serde::ast; re-exported at crate root; frozen
pub struct NodeId { index: usize }
pub struct Gap { index: usize }
pub struct Span { pub start: usize, pub end: usize }
pub struct Cddl<P: SyntaxContext + ?Sized> { arena: Vec<Node>, rules: Vec<Rule>,
    comments: Vec<Comment>, close: P::Close }
pub struct TypeFragment<P: SyntaxContext + ?Sized> { arena: Vec<Node>, root: NodeId,
    comments: Vec<Comment>, close: P::Close }
pub struct GroupFragment<P: SyntaxContext + ?Sized> { arena: Vec<Node>, root: NodeId,
    comments: Vec<Comment>, close: P::Close }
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
    pub fn new<'p, P: SyntaxContext + ?Sized>(text: String, context: &'p P)
        -> Result<Self, CddlFailure<P::Failure<'p>>>;
    pub fn as_str(&self) -> &str;
}
impl Unsigned {
    pub fn new<'p, P: SyntaxContext + ?Sized>(text: String, context: &'p P)
        -> Result<Self, CddlFailure<P::Failure<'p>>>;
    pub fn as_str(&self) -> &str;
}
```

**Argument (Model authority)** · `arg:cddl:guide-model-authority` The source model is a depth-first postorder forest: each child precedes its parent, each node is reached once, rule order and comments retain their order, and all required repetitions are nonempty. The builder checks categories, reachability, unique ownership, grammar-valid spellings and permitted comment gaps. It renders and reparses authoring candidates to reject an alternate parse as `ModelShape`; the parser's internal finish omits that authoring reparse to avoid an unbounded loop (`dec:cddl:arena-normal-form`), (`dec:cddl:syntax-ambiguity`), (`def:cddl:comment-anchors`). `push` returns a draft handle that is valid only for later pushes, rules and fragment roots of the same draft; finishing assigns the canonical depth-first postorder numbering, so a draft handle does not index the finished model. `Literal`, `Type2Kind::Representation` and `Comment` are plain records, so their wrapper check is made at the builder boundary: `push` and `comment` refuse an invalid literal spelling or qualifier, a non-digit or multi-digit `major` and a comment body containing a line ending as `ModelShape::InvalidToken`, and `decode_literal` checks its argument the same way, so an unchecked spelling reaches neither a finished model nor a decoded value. An empty rule list, an empty Type or Group choice list and a present empty generic parameter or argument list refuse as `ModelShape::EmptyList`, while an empty group choice is accepted (`def:cddl:model-grammar-members`), (`tab:cddl:serde-event-layout`).

**Signature (Construction and helpers)** · `sig:cddl:guide-builder` The builder takes typed nodes rather than text snippets. A failed `push` leaves the draft and its retained hold closable; failed `finish` returns no finished value. `try_clone`, `try_equal` and `describe` use the supplied provider and do not convert exhaustion into inequality. `try_equal` and `try_clone` visit the normalized arena, rules and comments in declared order, comparing or copying corresponding fields in event order, sequences by length before their elements and lexical leaves by length then octets from the start; equality stops at its first difference (`dec:cddl:syntax-operation-order`). The method set and its signatures are frozen; the owned close type follows the selected provider (`dec:cddl:model-equality`), (`dec:cddl:syntax-account-binding`), (`def:cddl:syntax-failures`).

```rust
// pn_cddl_serde::ast; frozen
impl<'p, P: SyntaxContext + ?Sized> CddlBuilder<'p, P> {
    pub fn new(context: &'p P) -> Result<Self, CddlFailure<P::Failure<'p>>>;
    pub fn push(&mut self, node: Node) -> Result<NodeId, CddlFailure<P::Failure<'p>>>;
    pub fn rule(&mut self, rule: Rule) -> Result<(), CddlFailure<P::Failure<'p>>>;
    pub fn comment(&mut self, comment: Comment) -> Result<(), CddlFailure<P::Failure<'p>>>;
    pub fn finish(self) -> Result<Cddl<P>, CddlFailure<P::Failure<'p>>>;
    pub fn finish_type(self, root: NodeId)
        -> Result<TypeFragment<P>, CddlFailure<P::Failure<'p>>>;
    pub fn finish_group(self, root: NodeId)
        -> Result<GroupFragment<P>, CddlFailure<P::Failure<'p>>>;
}
impl<P: SyntaxContext + ?Sized> Cddl<P> {
    pub fn rules(&self) -> &[Rule];
    pub fn node(&self, id: NodeId) -> Option<&Node>;
    pub fn comments(&self) -> &[Comment];
    pub fn try_clone<'q, Q: SyntaxContext + ?Sized>(&self, context: &'q Q)
        -> Result<Cddl<Q>, CddlFailure<Q::Failure<'q>>>;
    pub fn try_equal<'q, Q: SyntaxContext + ?Sized>(&self, other: &Cddl<Q>, context: &'q P)
        -> Result<bool, CddlFailure<P::Failure<'q>>>;
    pub fn describe<'q>(&self, context: &'q P) -> Result<String, CddlFailure<P::Failure<'q>>>;
}
```

**Signature (Text and source handoff)** · `sig:cddl:guide-text` `ParsedCddl` keeps a separate immutable attachment. Borrowed reads retain the caller's source; owned reads move the caller's buffer only after custody and closing work are admitted. `into_model` consumes the attachment and discards its source claim; `CddlText` is a new complete output buffer, never a rewrite of received source. `node_span`, `rule_span` and `comment_span` take the provider and admit one indexed access for their typed coordinate before reading the span (`dec:cddl:syntax-diagnostics`). The style, accessors and owned closing fields are frozen under (`def:cddl:retained-source`), (`dec:cddl:publication-handoff`), (`dec:cddl:syntax-account-binding`). `OwnedReadFailure::source` contains the original buffer if custody refused, and contains a retained buffer with `source_close` if closing failed; both are absent after successful reserved closure. Its `failure` borrows the provider's original cause. A failed owned read closes transferred input by the reserved path; custody refusal leaves it with the caller (`dec:cddl:syntax-cleanup`), (`dec:execution:account-reservation-custody`).

```rust
// pn_cddl_serde::format; frozen accessors and owned close
pub enum CddlTextStyle { CddlTextV0 }
pub struct CddlText<P: SyntaxContext + ?Sized> { bytes: Vec<u8>, close: P::Close }
pub enum Source<'s> { Borrowed(&'s [u8]), Owned(Vec<u8>) }
pub struct SourceSpans { nodes: Vec<Span>, rules: Vec<Span>, comments: Vec<Span> }
pub struct ParsedCddl<'s, P: SyntaxContext + ?Sized> {
    model: Cddl<P>, source: Source<'s>, spans: SourceSpans,
    source_close: Option<P::Close>,
}
pub struct OwnedReadFailure<'p, P: SyntaxContext + ?Sized> {
    pub failure: CddlFailure<P::Failure<'p>>,
    pub source: Option<Vec<u8>>,
    pub source_close: Option<P::Close>,
}
impl<P: SyntaxContext + ?Sized> CddlText<P> { pub fn as_bytes(&self) -> &[u8]; }
impl<'s, P: SyntaxContext + ?Sized> ParsedCddl<'s, P> {
    pub fn model(&self) -> &Cddl<P>;
    pub fn source_bytes(&self) -> &[u8];
    pub fn node_span<'p>(&self, id: NodeId, context: &'p P)
        -> Result<Option<Span>, CddlFailure<P::Failure<'p>>>;
    pub fn rule_span<'p>(&self, index: usize, context: &'p P)
        -> Result<Option<Span>, CddlFailure<P::Failure<'p>>>;
    pub fn comment_span<'p>(&self, index: usize, context: &'p P)
        -> Result<Option<Span>, CddlFailure<P::Failure<'p>>>;
    pub fn into_model(self) -> Cddl<P>;
}
```

**Signature (Typed format operations)** · `sig:cddl:guide-format` `read_document`, `write_document`, `read_type`, `write_type`, `read_group` and `write_group` are the native format entries. Borrowed input is the default; `read_owned_document` explicitly transfers an admitted owned source. Fragments use the same event and close rules. No arbitrary user `Serialize` or `DeserializeSeed` callback enters this accounted route. The operation set and its signatures are frozen under (`dec:cddl:typed-entry-points`), (`cav:cddl:serde-callback-boundary`), (`dec:cddl:syntax-account-binding`).

```rust
// pn_cddl_serde::format; re-exported at crate root; frozen operation set
pub fn read_document<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], context: &'p P)
    -> Result<ParsedCddl<'s, P>, CddlFailure<P::Failure<'p>>>;
pub fn read_owned_document<'p, P: SyntaxContext + ?Sized>(source: Vec<u8>, context: &'p P)
    -> Result<ParsedCddl<'static, P>, OwnedReadFailure<'p, P>>;
pub fn write_document<'p, P: SyntaxContext + ?Sized>(model: &Cddl<P>,
    style: CddlTextStyle, context: &'p P) -> Result<CddlText<P>, CddlFailure<P::Failure<'p>>>;
pub fn read_type<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], context: &'p P)
    -> Result<TypeFragment<P>, CddlFailure<P::Failure<'p>>>;
pub fn write_type<'p, P: SyntaxContext + ?Sized>(model: &TypeFragment<P>,
    style: CddlTextStyle, context: &'p P) -> Result<CddlText<P>, CddlFailure<P::Failure<'p>>>;
pub fn read_group<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], context: &'p P)
    -> Result<GroupFragment<P>, CddlFailure<P::Failure<'p>>>;
pub fn write_group<'p, P: SyntaxContext + ?Sized>(model: &GroupFragment<P>,
    style: CddlTextStyle, context: &'p P) -> Result<CddlText<P>, CddlFailure<P::Failure<'p>>>;
```

**Signature (Failures and literals)** · `sig:cddl:guide-failure` `Account` borrows the provider's original retained cause for the operation lifetime, distinct from located syntax and authored-model refusals. `SyntaxKind` distinguishes invalid UTF-8, grammar and trailing input. A fixed failure code and borrowed span are returned without allocating a diagnostic string. A line and column lookup scans the retained source from origin to the requested offset, charging newline and UTF-8 inspection even where a physical index finds the answer faster; rich expected and found text and source snippets use the same account and identify truncation, and an operational stop, including `ActionEnded`, admits no new diagnostic work (`dec:cddl:syntax-diagnostics`). Decoding yields the exact integer, decoded text or bytes beside the caller's original span; it does not narrow wide values. An integer's `magnitude_be` is its minimal big-endian magnitude, so zero is an empty magnitude with `negative` false and no decoded integer has a leading zero octet. A syntactically valid float remains printable and comparable as syntax, while `decode_literal` returns `UnsupportedLiteral` with its original span (`dec:cddl:float-literal-decoding`). The variants are frozen under (`def:cddl:syntax-failures`), (`dec:cddl:literal-spelling`), (`dec:cddl:syntax-account-binding`). A failed retained close returns the unclosed owner and makes its original cause available through that owner.

```rust
// pn_cddl_serde::{format,ast}; frozen variants, borrowed provider failure F
pub enum CddlFailure<F> { Syntax { kind: SyntaxKind, span: Span },
    ModelShape { reason: ModelShape, node: Option<NodeId> },
    UnsupportedLiteral { span: Span }, Account(F) }
pub enum SyntaxKind { InvalidUtf8, Grammar, TrailingInput }
pub enum ModelShape { InvalidToken, InvalidEdge, WrongCategory, DuplicateEdge,
    Cycle, Unreachable, InvalidAnchor, EmptyList, AmbiguousPrint }
pub enum DecodedLiteral { Integer { negative: bool, magnitude_be: Vec<u8> },
    Text(String), Bytes(Vec<u8>) }
pub fn decode_literal<'p, P: SyntaxContext + ?Sized>(literal: &Literal, span: Span, context: &'p P)
    -> Result<DecodedLiteral, CddlFailure<P::Failure<'p>>>;
```

**Argument (Failure and ownership)** · `arg:cddl:guide-failure-ownership` On a failed read, write, builder finish or literal decode, partial drafts and buffers enter their prepaid close sequence; no finished model or publication text escapes. Borrowed input remains caller-owned and byte-identical. An owned input transferred into a failed read closes through its retained lease; custody refusal returns it to its original owner. Failed settlement retains the resource and remaining closing authority. Exhaustion, `ActionEnded`, adapter violation, cancellation and returned host-resource failure retain their distinct provider causes in `Account(F)` (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-reservation-custody`).

**Caveat (Incomplete failed-close carrier)** · `cav:cddl:guide-failed-close-carrier` `SyntaxClose::close` and `OwnedReadFailure` retain their unclosed owners. When reserved settlement of a partial builder draft, parsed model or text buffer fails, the returned failure must retain that resource and its remaining closing authority (`dec:cddl:syntax-cleanup`). The ordinary `CddlFailure` signatures above carry immediate productive failures only and have no place for such a resource, and this guide declares no other carrier, so that failure path is not buildable from it. Its concrete Rust rendering belongs to this guide, not to the provider qualification that remains open (`open:cddl:concrete-account-binding`).

**Signature (Resolver lookup)** · `sig:cddl:guide-resolver-lookup` The adapted resolver in `resolve.rs` owns lookup of a type name in the exact retained contract and returns its resolved definition with source coordinates. Descriptor preparation in `pn-document` follows returned definitions with its own metered frames, detects cycles and enforces its singleton literal subset (`dec:constraints:descriptor-alias-ownership`), (`dec:cddl:typed-document-interface`). `RuleTable::build` borrows `ParsedCddl::model`; a fresh build visits contract rules in model order, finding each name among contract entries already formed, then prepares the entire standard prelude in unsigned UTF-8 octet order, proper prefix first. Every prelude entry pays its preparation even when no later lookup asks for it. `lookup` searches distinct contract names by first occurrence, then that ordered prelude, using the common logical lookup prefix. Name equality compares exact UTF-8 lengths with a natural comparison, then corresponding octets from origin until a difference, admitting the complete next comparison block first. A supplied immutable prepared table pays the common prepared-use boundary and lookup; a physical cache does not discount fresh preparation. `rules` lists, in model order, the indices in `Cddl::rules` of the plain rule and each augmentation that define the name, and is empty for a prelude rule; `ParsedCddl::rule_span` gives their source coordinates. `lookup` and `rules` are frozen (`dec:cddl:syntax-lookup`), (`dec:execution:account-logical-lookup`), (`dec:execution:account-logical-reuse`). This guide declares neither the signature of `RuleTable::build` nor the closing authority of the table's resident resolver entries (`dec:cddl:syntax-storage`).

```rust
// pn_cddl_serde::resolve; re-exported at crate root; frozen
impl ResolvedRule {
    pub fn rules(&self) -> &[usize];
}
impl RuleTable {
    pub fn lookup<'p, P: SyntaxContext + ?Sized>(&self, name: &Name, context: &'p P)
        -> Result<Option<&ResolvedRule>, CddlFailure<P::Failure<'p>>>;
}
```

**Signature (Serde events)** · `sig:cddl:guide-serde-events` The manual `serde_core::Serialize` implementations for the model and fragments and context-bearing `DeserializeSeed` implementations use exactly (`tab:cddl:serde-event-layout`) and (`tab:cddl:serde-node-records`): `Cddl` has `arena, rules, comments`; fragments have `arena, root, comments`; `Node` is the six-category enum; `NodeId` and `Gap` are canonical unsigned decimal strings. The backend rejects duplicate, unknown and missing fields, wrong variants and wrong root category; `deserialize_any` and `deserialize_ignored_any` do not forgive them. Both sides report `is_human_readable = true`. The backend is private, so no public arbitrary Serde entry is promised (`def:cddl:serde-events`), (`dec:cddl:native-format-boundary`).

## Behavior and implementation · `sec:cddl:guide-recipe`

**Procedure (Syntax owner)** · `alg:cddl:guide-syntax-recipe` In `packages/cddl-serde/src/ast.rs`, replace recursively owned syntax with the flat postorder records above; `lex.rs` validates UTF-8 and exact leaf spellings without numeric narrowing; `parse.rs` uses explicit continuation frames and ordered grammar alternatives from RFC 8610 Appendix B. It appends each node after children, records original spans, validates end of input and does not resolve names. `comments.rs` stores exact bodies after `;` at grammar-admitted atom gaps. The parser neither relocates directives nor splits their arguments (`dec:cddl:syntax-language-extent`), (`alg:cddl:iterative-syntax`), (`dec:cddl:directive-preservation`).

**Procedure (Render and Serde)** · `alg:cddl:guide-format-recipe` In `print.rs`, traverse postorder handles with explicit frames, emit atoms and anchored comments under (`tab:cddl:text-layout`), and buffer one complete `CddlTextV0` output. `format/ser.rs` collects audited fixed-depth Serde events into a checked flat draft before that renderer; `format/de.rs` parses one flat draft and exposes it through strict visitors to the model seed. `format.rs` owns typed entry points. No recursive handle expansion, generic value intermediate, schema inference or second parser is introduced (`dec:cddl:serde-execution`), (`dec:cddl:text-style`).

**Procedure (Derived views)** · `alg:cddl:guide-derived-recipe` In `resolve.rs`, `schema.rs` and `publication.rs`, adapt resolved-schema preparation to arena access and iterative continuations while retaining its explicit refusal and source distinction. Fresh resolver preparation visits every contract rule in model order and the full standard prelude in its fixed order. Only an explicitly supplied immutable prepared table takes the prepared-use route. Following an alias, detecting a cycle and enforcing a literal subset stay with descriptor preparation (`dec:constraints:descriptor-alias-ownership`). A syntax read alone does not call resolution or establish document identity. `accounting.rs` holds the leaf port and local close state; `packages/document/src/cddl_account.rs` wraps the selected common `Lane`, `Stop` and `OwnedClosingLease` without another balance (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-account-binding`), (`dec:execution:accounting-package-ownership`).

**Argument (Accounting and disposal)** · `arg:cddl:guide-accounting-proof` Each inspected source octet, token transition, Serde field, comparison, copied byte, allocation request and release follows (`tab:execution:account-primitive-charges`) and (`tab:execution:account-composed-charges`), with one sequential administrative admission and prescribed counter growth per primitive. Admission precedes action; cursor backtracking retains charges and the first serial refusal. A returned host, source or storage failure, cancellation, `ActionEnded` or adapter-contract violation from a started action is recorded in the provider's first-cause latch before return; re-entry returns that same cause without advancement (`dec:execution:account-started-failure`), (`dec:cddl:syntax-account-binding`). Syntax operations are serial and prescribe no forks, joins or logical suspensions; their token and model actions are finite functions of checked spans and coordinates, with no external-progress retry or global issuance counter (`dec:cddl:syntax-operation-order`), (`dec:cddl:syntax-charge-mapping`), (`tab:execution:account-finite-families`). Depth is logical syntax depth: a body root is one and each ownership edge adds one; siblings do not add. Each model, draft, copied source and output buffer holds or enlarges prepaid close authority before acquisition or growth. Temporary reservations close in reverse acquisition order; retained results close in the requesting owner's final close sequence in reservation occurrence order. Normal drop and partial-construction closure consume only reserved work. Host allocation failure remains distinct from exhaustion (`def:cddl:syntax-depth`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-closing-transitions`).

**Procedure (Logical storage rendering)** · `alg:cddl:guide-storage-trace` In `ast.rs`, `parse.rs`, `print.rs`, `comments.rs` and `resolve.rs`, keep arena nodes, rule records, comment anchors, child-handle lists, resolver entries and continuation frames as separate logical resident sequences in their declared traversal order. Each record occupies one 128-logical-byte slot; put variable text and child lists in separate sequences and check at compile time that each concrete fixed record fits its slot. A sequence starts at zero slots, requests four slots on first insertion and doubles before the first insertion beyond capacity. Its full new capacity is one logical allocation request; replacement copies occupied slots in order as one copy run and releases the old reservation at its prescribed checkpoint. A text, retained source copy or output buffer reserves 1,024 one-byte slots for each logical page from content origin, including the final short page, only when that content is backed. A borrowed source requests no resident storage. Accepted owned-source custody records the source's logical content extent with zero allocation-request delta. The record and page sizes are logical schedule quantities; physical layout and append partition select no charge (`dec:cddl:syntax-storage`), (`dec:execution:account-logical-quantities`), (`dec:execution:account-reservation-custody`).

**Table (Syntax primitive expansion)** · `tab:cddl:guide-primitive-expansion` Each row gives the admission before its logical action, in the serial order of (`dec:cddl:syntax-operation-order`); every primitive adds the common administrative charge and width growth. A composite's covered internal reads or arithmetic are not charged a second time (`dec:cddl:syntax-charge-mapping`), (`tab:execution:account-primitive-charges`), (`alg:execution:account-administrative-charge`).

|Action|Primitive sequence and refusal boundary|
|------|---------------------------------------|
|Source or lexical inspection|Admit contiguous source octets in blocks of at most 1,024 from the run's origin before the first octet of each block; admit fixed scalar predicates and exact natural cursor arithmetic as their separate actions. Parsing tries ordered alternatives and retains the charge for every failed prefix.|
|Node, rule and Serde traversal|Admit one 4-W structural entry for each syntax node, contract rule application, alternative candidate or traversal continuation; admit field and variant checks in declared event order and one 1-W exit for each frame. A checked handle access is one 1-W indexed access.|
|Lexical or name equality|Compare exact UTF-8 lengths with one natural comparison; then inspect corresponding octets from origin in logical blocks, admitting the complete next block before its first octet. Early difference retains that block's full charge.|
|Copy and output|Admit one source read and one destination write per copied octet in the same logical block. Rendering has one logical write over the complete produced text from output origin, split into 1,024-octet blocks and a final shorter block; buffer append partition adds no write.|
|Record growth and close|Before first insertion request `4 * 128` logical resident bytes; before insertion beyond capacity `c`, request `2 * c * 128` bytes, move `c * 128` occupied logical bytes in order with the copy charge of one source read and one destination write per octet, and release the old reservation at its checkpoint. Each request is one 32-W primitive adding its full new capacity to the allocation dimension; each release is one 32-W primitive paid from prepaid closing work and refunds no request.|
|Text and source capacity|Reserve one 1,024-byte resident page as each backed logical page is reached, including a full page request for a short final page; a borrowed source has no request. Accepted owned-source custody records its exact content extent with zero request delta.|
|Resolver search|For each contract rule, search formed contract entries by the common length-compare, indexed-access, name-equality and index-add trace; prepare all standard prelude entries in fixed UTF-8 order. A lookup searches the ordered contract then prelude candidates using the same trace; a miss includes the final length comparison.|

**Caveat (Primitive trace limit)** · `cav:cddl:guide-primitive-limit` The table fixes block and storage expansion but does not assign a distinct primitive occurrence to every RFC 8610 grammar transition, every Serde field visit or each standard prelude entry's preparation, and gives no fixed charge vectors. That complete primitive sequence for each typed operation is this guide's rendering of the serial design trace, and a supported accounting route requires both the prescription and its unambiguous expansion (`dec:execution:account-operation-traces`). Without that sequence the syntax operations have no qualified account schedule, and the table's family rows do not form one.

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
|`syntax_families`, owner-local corpus table|Each rule, Type2, occurrence, key/cut, generic, empty group and comment family survives model/text/model equality; output follows `CddlTextV0`.|
|`fixed_point_and_controls`, owner-local source table|For each accepted source row, writing the parsed model gives N and reading and writing N gives exactly N; an unknown control and an unresolved name parse without semantic evaluation, and their explicit resolution reaches the resolver's own refusal.|
|`descriptor_literals`, owner-local source table|An authored `.pn` control literal and an alias rule retain ordered literal spelling and node spans; `lookup` of the alias name returns a rule whose `rules` holds the alias rule's index, whose `rule_span` is the authored rule's span, and a name that neither the contract nor the standard prelude defines returns `None`; an escaped text literal and a hexadecimal byte literal decode to their exact values; writing the parsed contract creates separate text and leaves the retained source unchanged.|
|`deep_iteration`, owner-local generated draft|Syntax nested beyond the old depth guard completes on a deliberately small stack under sufficient bounded and unbounded providers through read, write, Serde, `try_equal`, `try_clone`, `describe`, ordinary drop and a partial-construction failure.|
|`source_and_layout`, `cddl-source-crlf-v0`|Input `; @pn-version 1 0 0\r\nr=0x18\r\n` retains those exact bytes; normalized output is `; @pn-version 1 0 0\nr = 0x18\n`, separate from the source.|
|`literal_values`, `cddl-wide-literals-v0`|Input `r=18446744073709551616\n` yields normalized `r = 18446744073709551616\n` and decodes the integer to exact magnitude bytes `01 00 00 00 00 00 00 00 00`; owner-local neighbours cover escaped text, hexadecimal bytes and wide occurrence bounds.|
|`float_literal`, owner-local source row|Input `r=1.5\n` parses and writes `r = 1.5\n`; decoding its number returns `CddlFailure::UnsupportedLiteral` with the original literal span, while an adjacent integer decodes exactly (`dec:cddl:float-literal-decoding`).|
|`bad_events`, owner-local event records|Unknown, duplicate and missing fields, wrong variant and root category refuse; valid neighbour succeeds.|
|`shape_and_syntax`, owner-local drafts and source|Invalid token, trailing bytes, bad edge category, duplicate edge, cycle, unreachable node, bad anchor, empty required list and authored ambiguity refuse at their respective boundaries, while an empty group choice is accepted.|
|`account_and_close`, owner-local provider controls|Default, zero, exact, one-short and unbounded provider selections; one-short latches without later action; returned host failure stays distinct; retained and partial resources close from prepaid authority.|
|`detached_provider`, detached consumer control|An admitted caller-owned provider reads, writes, refuses and closes retained model/text after the call; selected graph has no CBOR or execution package edge.|

**Procedure (Verification selections)** · `alg:cddl:guide-verification` From repository root use the current `ci/check.sh` entry and run `cargo +nightly test -p pn-cddl-serde --features test-support --offline --locked --profile gate` and its `--release` selection as required by (`tab:testing:shared-support-commands`). The combined check also selects the Document and Envelope gate and release commands for their syntax callers, including the `derive` selection that compiles `pn-document-derive` (`tab:cddl:guide-shared-requests`). The detached `testing/verification/consumers/cddl-serde` manifest selects locked, offline gate and release tests after an admitted provider exists. Focused deep syntax is exercised on a deliberately small stack under bounded and unbounded providers, including equality, clone, diagnostics and drop. Exact compiler, target, tool provenance, exit results and wall times belong to the execution record; no passing run is claimed here (`verif:cddl:native-serde-controls`), (`rule:practice:documentation-verification`).

**Argument (Evidence limit)** · `arg:cddl:guide-evidence-limit` A model/text/model witness tests the finite selected grammar rows and renderer, not all grammar strings. The small-stack case tests the converted reachable traversals; a recording callback tests charge order but cannot prove a production standalone provider's retained lifetime. The detached consumer and actual account adapter are separate required joins before claiming their boundaries work (`cav:cddl:account-adapter-assumption`), (`prin:practice:review-confidence`).

## Files and integration requests · `sec:cddl:guide-integration`

**Procedure (Exclusive source)** · `alg:cddl:guide-owned-files` The `pn-cddl-serde` implementation belongs in `packages/cddl-serde/src/ast.rs`, `parse.rs`, `lex.rs`, `print.rs`, `resolve.rs`, `schema.rs`, `publication.rs`, `comments.rs`, `format.rs`, `format/ser.rs`, `format/de.rs`, `accounting.rs` and `test_support.rs`, the last compiled only under `test-support` for the local recording provider. `packages/cddl-serde/tests/schema_values.rs` exercises the flat model, and `packages/cddl-serde/tests/native_format.rs` exercises the cases of (`tab:cddl:guide-cases`) other than the detached consumer. The reachable native path uses one iterative parser, printer and resolved-schema meaning. The exact corpus transcription at `packages/cddl-serde/tests/corpus/rfc8610-abnf.txt` supplies an input when a grammar production needs extension (`impl:cddl:existing-syntax-owner`), (`dec:cddl:production-handoff`).

**Table (Shared-file requests)** · `tab:cddl:guide-shared-requests` The owning integrator for each path applies the concrete edit once the interface it depends on is frozen here or, for an unresolved join, settled; this guide changes none of them (`dec:cddl:package-surface`), (`rule:testing:shared-file-owner`).

|Owning repository role and path|Exact requested edit|
|-------------------------------|--------------------|
|`pn-cddl-serde` package root owner: `packages/cddl-serde/src/lib.rs`|Retain `ast` as the model owner and its `syntax` alias, add `pub mod format; mod accounting;` and `#[cfg(feature = "test-support")] pub mod test_support;`, and re-export the accepted `Cddl`, builder, fragments, literal decoder, text/source wrappers, syntax port, failures and six typed operations from those modules. Replace the root re-exports `comments::{Comment, CommentPosition, CommentValue}` and `lex::{Span, SyntaxError}` with the `ast` `Comment` and `Span` and the `format` failures, since the crate root cannot export two `Comment` or `Span` types; retain the explicit `ResolvedSyntax`/`Schema` preparation route.|
|`pn-cddl-serde` package manifest owner: `packages/cddl-serde/Cargo.toml`|Add workspace `serde_core` with `features = ["alloc"]` to normal dependencies; include native format in ordinary features; add `[features] test-support = []` for the local recorder support only, and `pn-transport-test-fixtures` as a development dependency of the package tests; do not add `pn-cbor-serde`, `pn-document`, CBOR or derive dependencies.|
|Workspace dependency owner: root `Cargo.toml`, `Cargo.lock`|Join the package's `serde_core` alloc selection to the existing workspace pin and update the lock only if resolution changes; retain the one admitted Serde source.|
|`pn-document` package owner, sole writer: new `packages/document/src/cddl_account.rs` and its `mod cddl_account;` registration in `packages/document/src/lib.rs`|Wrap the selected common `Lane` for productive actions, `Stop` by loan and `OwnedClosingLease` for retained close; promote `Context` to `OwnedAccount` before borrowing, return the context on promotion refusal and refuse borrowed-only owners before acquiring retained results. Preserve reservation identity, capacity and prepaid obligations; export only on the document composition route (`dec:cddl:syntax-account-binding`).|
|`pn-document` package owner: `packages/document/src/{lib,evidence,publication}.rs`, `packages/document/src/evaluation/{mod,prepared,borrowed,control}.rs`, `packages/document/tests/declarations.rs`; `pn-document-derive` package owner: `packages/document-derive/src/document.rs`; `pn-envelope` package owner: `packages/envelope/src/{case,declaration,declaration_evidence}.rs`, `packages/envelope/src/theory/{mod,fragment}.rs`, `packages/envelope/tests/declarations.rs`|Migrate recursive `ast`/`syntax` matches on `Type`, `GroupEntryKind`, `OccurKind`, `Operator`, `Operation`, `RuleBody` and `Name`, and helpers `ast::entry_key` and `ast::member_key_uint`, to `Cddl::node` over `NodeId` with explicit frames; replace `lex::NumberToken` and `lex::ByteQual` value reading with `decode_literal`; use `write_document` or `try_equal` for text or model comparison; use exact `ast::Comment` gaps and bodies while contract admission interprets directives; use `read_document` through the composed adapter for parsing. `ResolvedSyntax`, `RuleTable`, `resolve::resolve`, `Schema`, `SchemaBuilder`, `parse_schema` and `write_schema` retain their resolved-route meaning; `SchemaLimits` bounds only that route until reachable helpers are converted (`dec:cddl:syntax-extents`), (`dec:cddl:syntax-account-binding`).|
|Testing fixture owner: `testing/fixtures/src/lib.rs`|Add `cddl-source-crlf-v0` and `cddl-wide-literals-v0` with the exact input/output bytes in (`tab:cddl:guide-cases`), sources (`ex:cddl:source-round-trip`) and (`dec:cddl:literal-spelling`), and library-assigned fixture edition `[0, 0, 0]` under (`dec:transport:stable-identities`); keep product imports out.|
|Testing verification owner: `testing/verification/consumers/cddl-serde/Cargo.toml`, its lock and test source|Add a detached consumer only with an admitted caller-owned provider; select actual read/write/refusal/retained-close and absence of CBOR and execution edges under gate and release.|
|Shared testing guide owner: `docs/testing.md`|Index the actual `packages/cddl-serde/tests/` files, the two `cddl-*` vector IDs above, selected `test-support` feature, gate/release commands and detached consumer when those paths exist.|
|Package documentation owner: `packages/cddl-serde/README.md`|At the implementation commit, replace recursive/current-limit examples with explicit `CddlBuilder`, typed read/write, exact source handoff and a warning that parsing does not resolve or admit a contract.|
|Status entry owner: `docs/design/transport-design-status.md`|When the code lands, record the deferred entries of (`cav:cddl:guide-backlog`) in the completion record beside (`tab:transport:implementation-gaps`).|

**Argument (Dependency join)** · `arg:cddl:guide-join` The concrete port and close binding is fixed by (`dec:cddl:syntax-account-binding`). A complete build also needs actual common-account code, the integrated adapter, shared test support and admitted development roots. Unresolved: the integrated and standalone providers have actual read, write, original-failure and retained-close qualification. Settles with (`open:cddl:concrete-account-binding`). Unresolved: the fallible local shared-owner implementation that makes the adapter's `Context` to `OwnedAccount` promotion usable. Settles with (`open:execution:account-owned-promotion`). Typed document admission, descriptor preparation, scalar authors and public adapters consume this package's interface under (`dec:cddl:typed-document-interface`).

## Compatibility, conditions and examination · `sec:cddl:guide-closure`

**Argument (Compatibility boundary)** · `arg:cddl:guide-compatibility` Recursive syntax access and print-based comparison use the flat checked model and accounted `try_equal`; callers needing resolution invoke it explicitly. `CddlTextV0` identifies the layout in this revision and does not replace original received source. From the stable release, a changed meaning takes a new style identifier; before it, library-assigned editions remain zero (`dec:cddl:text-style`), (`dec:transport:stable-identities`), (`impl:cddl:resolved-schema-integration`). Exact document identity and descriptor semantics remain with their designs.

**Caveat (Provider qualification)** · `cav:cddl:guide-binding` The CBOR-independent port, primitive schedule, owned close and failure-loan binding are fixed by (`sig:cddl:syntax-account-port`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-storage`). Unresolved: the integrated and independent providers satisfy that binding in actual read, write, original-failure and retained-close paths. Settles with (`open:cddl:concrete-account-binding`).

**Open Question (Standalone qualification)** · `open:cddl:guide-detached` Unresolved: an admitted caller-owned provider passes actual detached read, write, original-refusal and retained-close checks with a selected dependency graph excluding CBOR and execution packages. Settles with (`open:cddl:concrete-account-binding`). A local `MeterRecorder` demonstrates local charge observations only; it does not qualify a production provider (`cav:cddl:account-adapter-assumption`), (`dec:testing:design-text-provider`).

**Open Question (Shared admission)** · `open:cddl:guide-admission` Unresolved: exact admitted tool releases, fixture and verification roots, dependency and lock records, and current-entry selections support the package and detached-consumer verification paths. Settles with (`open:testing:design-evidence`). Package root and workspace changes remain separate source ownership requests (`cav:testing:shared-tools-unresolved`), (`cav:testing:tools-open`).

**Argument (Float literal decoding)** · `arg:cddl:guide-float-literal` A float-category number remains valid CDDL syntax with its exact spelling, so parsing, rendering and model equality accept it. Exact-value decoding returns `CddlFailure::UnsupportedLiteral { span }` at the original literal span; it does not approximate the value or recast the refusal as malformed source or model shape. This keeps syntax coverage separate from the interpreter's supported value domain (`dec:cddl:float-literal-decoding`), (`cav:cddl:syntax-not-conformance`).

**Caveat (Further tests)** · `cav:cddl:guide-backlog` Two risk-backed entries in the form of (`def:testing:deferred-test`) belong to the `pn-cddl-serde` package owner. First, seeded random combinations of corpus productions, comment gaps and literal spellings through model/text/model equality and the text fixed point put (`def:cddl:round-trip-guarantees`) and (`dec:cddl:syntax-ambiguity`) at risk: an interaction of ordered alternatives, comment anchoring or comma presence could render text that reparses to another model. The selected family and fixed-point rows reach each family separately but not their combinations, which is breadth beyond the focused floor of (`verif:cddl:native-serde-controls`); the trigger is a grammar fix, a change of the text layout or a failure in those rows, and the form is a seeded generator over the fixture rows. Second, sustained retention of models, parsed sources and text across many productive calls puts (`dec:cddl:syntax-cleanup`) at risk: a close reservation could leak or settle twice under churn. `account_and_close` closes each resource kind once, not under sustained churn, which the design leaves to backlog stress work; the trigger is a retention defect in the account adapter or detached consumer, the form is a long-running churn target, and the Accounting design owner joins its review.

**Verification (Separate examination)** · `verif:cddl:guide-examination` Independent guide examination checks the CDDL design and basis trace, interface joins, grammar/event completeness, exact file ownership and focused controls under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). Code examination checks actual implementation, backing, account transitions and selected gate/release results. The status entry records guide and code acceptance by their actual commits; the guide alone establishes no code result or provider qualification (`rule:practice:completion-record`), (`tab:transport:implementation-gaps`).
