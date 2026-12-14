# Native Serde for explicit CDDL values · `guide:cddl:native-serde`

**Abstract (Buildable syntax boundary)** · `abst:cddl:guide-boundary` This guide renders the native CDDL model and text Serde contract in `pn-cddl-serde` under (`spec:cddl:native-serde-design`). Syntax preserves authored structure and received bytes, while resolution, contract admission, naming and instance checking retain their own owners (`cav:cddl:syntax-not-conformance`), (`dec:cddl:publication-handoff`).

## Interface contract · `sec:cddl:guide-interface`

**Caveat (Contract state)** · `cav:cddl:guide-contract-state` The CDDL design fixes the model and grammar contracts, event records, typed operations, `CddlTextV0`, round trips, failure distinctions and provider ownership (`dec:transport:component-guide-boundary`), (`dec:cddl:typed-entry-points`), (`dec:cddl:syntax-account-binding`). The declarations here freeze names, parameter roles and order, and result classes, apart from the renderings named below as still owed; the port's provider-associated types are frozen with the port, and a concrete provider's qualification is evidence, not a type, under (`cav:cddl:guide-binding`). A borrowed-only lane's retained-result request returns `CddlFailure::UnsupportedCapability { capability: "owned-closing" }` before acquisition; a pre-existing account-wide stop still takes precedence (`def:cddl:syntax-failures`), (`dec:execution:account-owned-closing`). Three renderings are still owed by this guide: the failure carrier of `resolve`, the coexistence of the derived and present resolved routes and the resolved-syntax owner that Foundation's accounted intake moves (`sig:cddl:guide-resolved-views`); the admission granularity of the decimal trace and the traces of the other literal conversions (`arg:cddl:guide-primitive-occurrences`); and a port result through which the adapter reports the `account-lane` and `reservation-lane` mismatches that (`dec:execution:account-capability-identity`) asks the operation owner's carrier to preserve, as for a `LiteralTarget` prepared on one lane and filled through another.

**Signature (Consumed account core)** · `sig:cddl:guide-account-core` A serial root selects the common allowance once, consumes its `Context` into `LaneAccount` and lends `&Lane<'_>` from `root`, or selects `OwnedAccount` before borrowing and lends `&Lane<'_>` from `root_lane`. A nested or forked caller passes its selected lane. `Context` remains the serial substrate and setup or observation surface; `&Context` alone is not a productive receiver. The `pn-document` adapter maps the selected lane to the leaf port, wraps `Stop` by loan and `OwnedClosingLease` by owned close, without copying a failure or selecting another balance (`dec:execution:account-shared-borrow`), (`listing:execution:account-capability-types`), (`dec:cddl:syntax-account-binding`). The CDDL package does not import the common account; direct callers supply an admitted leaf provider (`dec:execution:accounting-package-ownership`), (`sig:cddl:syntax-account-port`).

**Signature (Syntax port)** · `sig:cddl:guide-port` A `SyntaxContext` is the CBOR-independent leaf port over the selected productive receiver. Its borrowed permits, reservations and failure loans use the selected common `&Lane<'_>` in the composed adapter. The owned `Close` retains the same account's prepaid closing authority without a productive-borrow lifetime, while `ScopedClose<'a>` holds it within the productive borrow; both implement `SyntaxClose`. The scoped path lends borrowed closing authority for inspection, comparison, literal delivery into a caller-owned target and temporary resolver preparation; its resources settle in reverse acquisition order inside the caller's operation. A retained model, text or resolver table requires an owned-backed lane selected before acquisition. A borrowed-only lane's `OwnerRequired` maps to the fixed `owned-closing` unsupported-capability carrier before acquisition, without a new account stop; a pre-existing account-wide stop takes precedence. Only that retained-result setup consumes a `Context` into `OwnedAccount`, at the serial root before its productive borrow and never inside a nested or forked call; failed promotion returns the context, and the owned route waits for (`open:execution:account-owned-promotion`). No port callback holds an exclusive account guard across a nested call. The port method roles, two close routes and refusal result are frozen. The binding gives no `Send` or `Sync` guarantee (`sig:cddl:syntax-account-port`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-shared-borrow`), (`def:cddl:syntax-failures`).

```rust
// pn_cddl_serde::accounting (private module), re-exported at crate root
pub enum NaturalOp { Add, Subtract, Compare, Multiply }
pub enum Primitive { InspectOctets(usize), WriteOctets(usize), FixedScalars(usize),
    Natural { op: NaturalOp, left_limbs: usize, right_limbs: usize },
    Structural, FrameExit, IndexedAccess, Observe }
pub enum OwnedCloseCause<F> { OwnerRequired, Stopped(F) }
pub trait SyntaxContext {
    type Failure<'a>: std::fmt::Debug where Self: 'a;
    type OwnedCloseFailure<'a>: Into<OwnedCloseCause<Self::Failure<'a>>>
        + std::fmt::Debug where Self: 'a;
    type Permit<'a> where Self: 'a;
    type Reservation<'a> where Self: 'a;
    type StartedFailure: From<std::collections::TryReserveError>;
    type Close: SyntaxClose;
    type ScopedClose<'a>: SyntaxClose where Self: 'a;
    fn admit<'a>(&'a self, phase: &'static str, primitive: Primitive)
        -> Result<Self::Permit<'a>, Self::Failure<'a>>;
    fn start<'a>(&'a self, permit: Self::Permit<'a>) -> Result<(), Self::Failure<'a>>;
    fn begin_owned_close<'a>(&'a self, phase: &'static str)
        -> Result<Self::Close, Self::OwnedCloseFailure<'a>>;
    fn begin_scoped_close<'a>(&'a self, phase: &'static str)
        -> Result<Self::ScopedClose<'a>, Self::Failure<'a>>;
    fn reserve<'a>(&'a self, phase: &'static str, bytes: usize)
        -> Result<Self::Reservation<'a>, Self::Failure<'a>>;
    fn start_resource<'a>(&'a self, reservation: &mut Self::Reservation<'a>)
        -> Result<(), Self::Failure<'a>>;
    fn acquired<'a>(&'a self, reservation: Self::Reservation<'a>, close: &mut Self::Close)
        -> Result<(), Self::Failure<'a>>;
    fn acquired_scoped<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::ScopedClose<'a>) -> Result<(), Self::Failure<'a>>;
    fn failed<'a>(&'a self, reservation: Self::Reservation<'a>, cause: Self::StartedFailure)
        -> Self::Failure<'a>;
    fn admit_custody<'a>(&'a self, phase: &'static str, bytes: usize)
        -> Result<Self::Reservation<'a>, Self::Failure<'a>>;
    fn accept_custody<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::Close) -> Result<(), Self::Failure<'a>>;
    fn accept_scoped_custody<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::ScopedClose<'a>) -> Result<(), Self::Failure<'a>>;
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

**Argument (Port admission)** · `arg:cddl:guide-port-admission` The selected lane admits a complete primitive, its administrative charge and any counter growth before the matching action. `start_resource` spends an admitted request before backing; `acquired` or `acquired_scoped` records its capacity and closing obligation with the result's owned or operation-scoped close anchor. `failed` latches a returned backing cause without adding live capacity. `admit_custody` prepares already owned content with zero request delta; `accept_custody` or `accept_scoped_custody` transfers its responsibility into the corresponding close anchor, and refusal before acceptance leaves the input with its caller. The anchor holds reservation identities and their prepaid obligations in occurrence order; it adds no second balance or unpriced backing, and its single `close` settles the registered reservations in their prescribed order. `fail` records an operational cause from another started action. A host backing failure reaches `failed` as `StartedFailure::from` its returned `TryReserveError`. The resource methods carry allocation and release primitives; a caller does not submit them again through `admit`. Octet work follows the common logical blocks and cumulative counts use widening `Count`. A re-entry after its account has latched a stop returns that original stop without new admission (`dec:cddl:syntax-account-binding`), (`dec:execution:account-reservation-custody`), (`dec:execution:account-closing-transitions`), (`def:execution:account-primitive-blocks`).

**Argument (Owned-close refusal)** · `arg:cddl:guide-owned-close-refusal` `begin_owned_close` maps `OwnedCloseCause::OwnerRequired` to `CddlFailure::UnsupportedCapability { capability: "owned-closing" }`; `Stopped` borrows the provider's original cause into `Account(F)`. The operation first checks for an existing account-wide stop on its provider's account. A missing owned-closing capability returns before admission, acquisition or input consumption and does not latch a new account failure. The resulting failure carrier contains no partial resource. These are frozen mappings of (`def:cddl:syntax-failures`), (`dec:execution:account-owned-closing`), (`dec:cddl:syntax-account-binding`).

**Signature (Public model)** · `sig:cddl:guide-model` The following public model surface has private storage and no ordinary `Clone`, `PartialEq` or `Hash`. A builder is the only authoring constructor; a parser may construct through its private checked draft. `NodeId` carries an arena coordinate and no resident-width language limit. `Span` offsets refer to original bytes, while `Gap` is a rendering atom coordinate. `Cddl`, its fragments and an owned description retain close authority independently of the productive provider loan. The node, rule, comment, name, unsigned, literal, span and gap declarations are frozen under (`dec:cddl:flat-syntax-model`), (`def:cddl:model-grammar-members`), (`tab:cddl:model-families`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-cleanup`).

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
pub struct AccountedDescription<P: SyntaxContext + ?Sized> {
    text: String, close: P::Close,
}
impl<P: SyntaxContext + ?Sized> AccountedDescription<P> {
    pub fn as_str(&self) -> &str;
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
pub struct CddlBuilder<'p, P: SyntaxContext + ?Sized> { draft: Draft, close: P::Close,
    lane: &'p P }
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
    pub fn new<'p, P: SyntaxContext + ?Sized>(text: String, lane: &'p P)
        -> Result<Self, AuthoringInputFailure<'p, P>>;
    pub fn as_str(&self) -> &str;
}
impl Unsigned {
    pub fn new<'p, P: SyntaxContext + ?Sized>(text: String, lane: &'p P)
        -> Result<Self, AuthoringInputFailure<'p, P>>;
    pub fn as_str(&self) -> &str;
}
```

**Argument (Model authority)** · `arg:cddl:guide-model-authority` The source model is a depth-first postorder forest: each child precedes its parent, each node is reached once, rule order and comments retain their order, and all required repetitions are nonempty. The builder checks categories, reachability, unique ownership, grammar-valid spellings and permitted comment gaps. It renders and reparses authoring candidates to reject an alternate parse as `ModelShape`; the parser's internal finish omits that authoring reparse to avoid an unbounded loop (`dec:cddl:arena-normal-form`), (`dec:cddl:syntax-ambiguity`), (`def:cddl:comment-anchors`). `push` returns a draft handle valid only within that draft; finishing assigns canonical depth-first postorder numbering. A `Name` or `Unsigned` created from a caller-owned string remains a caller-owned authoring operand until the builder consumes it; constructor refusal returns that same string in `AuthoringInputFailure`. `push`, `rule` and `comment` preflight all transferred lexical strings in field order before accepting any custody, so refusal returns the original operand in `BuilderInputFailure`; after acceptance the draft's close anchor owns their text pages. Parsing reserves those pages before producing them, and finish transfers the draft's reservations to the model without a new request. An authored `Literal`, representation major or comment body is validated at that builder boundary; `decode_literal` validates its supplied spelling. Invalid spelling returns `ModelShape::InvalidToken`. An empty rule list, Type or Group choice list or present generic list returns `ModelShape::EmptyList`, while an empty group choice is accepted (`def:cddl:model-grammar-members`), (`dec:cddl:serde-execution`), (`dec:cddl:syntax-storage`).

**Signature (Construction and helpers)** · `sig:cddl:guide-builder` The builder takes typed nodes rather than text snippets. A failed `push` leaves the draft and its retained hold closable; failed `finish` returns no finished value. `try_clone`, `try_equal` and `describe` use the supplied provider and do not convert exhaustion into inequality. `describe` returns exactly the bytes of `write_document(model, CddlTextV0, lane)`, or for a fragment those of `write_type` or `write_group`, with the same rendering trace and retained output ownership; it adds no diagnostic text (`dec:cddl:model-equality`). `try_equal` and `try_clone` visit the normalized arena, rules and comments in declared order, comparing or copying corresponding fields in event order, sequences by length before their elements and lexical leaves by length then octets from the start; equality stops at its first difference (`dec:cddl:syntax-operation-order`). Method names, parameter roles, success and failure classes are frozen; retained-result refusal uses `UnsupportedCapability` with `owned-closing`. The owned close type follows the selected provider (`dec:cddl:syntax-account-binding`), (`def:cddl:syntax-failures`).

```rust
// pn_cddl_serde::ast; frozen
impl<'p, P: SyntaxContext + ?Sized> CddlBuilder<'p, P> {
    pub fn new(lane: &'p P) -> Result<Self, CddlOperationFailure<'p, P>>;
    pub fn push(&mut self, node: Node)
        -> Result<NodeId, BuilderInputFailure<'p, P, Node>>;
    pub fn rule(&mut self, rule: Rule)
        -> Result<(), BuilderInputFailure<'p, P, Rule>>;
    pub fn comment(&mut self, comment: Comment)
        -> Result<(), BuilderInputFailure<'p, P, Comment>>;
    pub fn finish(self) -> Result<Cddl<P>, CddlOperationFailure<'p, P>>;
    pub fn finish_type(self, root: NodeId)
        -> Result<TypeFragment<P>, CddlOperationFailure<'p, P>>;
    pub fn finish_group(self, root: NodeId)
        -> Result<GroupFragment<P>, CddlOperationFailure<'p, P>>;
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
impl<P: SyntaxContext + ?Sized> Cddl<P> {
    pub fn rules(&self) -> &[Rule];
    pub fn node(&self, id: NodeId) -> Option<&Node>;
    pub fn comments(&self) -> &[Comment];
    pub fn try_clone<'q, Q: SyntaxContext + ?Sized>(&self, lane: &'q Q)
        -> Result<Cddl<Q>, CddlOperationFailure<'q, Q>>;
    pub fn try_equal<'q, Q: SyntaxContext + ?Sized>(&self, other: &Cddl<Q>, lane: &'q P)
        -> Result<bool, CddlOperationFailure<'q, P>>;
    pub fn describe<'q>(&self, lane: &'q P)
        -> Result<AccountedDescription<P>, CddlOperationFailure<'q, P>>;
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
impl<P: SyntaxContext + ?Sized> TypeFragment<P> {
    pub fn describe<'q>(&self, lane: &'q P)
        -> Result<AccountedDescription<P>, CddlOperationFailure<'q, P>>;
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
impl<P: SyntaxContext + ?Sized> GroupFragment<P> {
    pub fn describe<'q>(&self, lane: &'q P)
        -> Result<AccountedDescription<P>, CddlOperationFailure<'q, P>>;
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
```

**Argument (Borrowed model access)** · `arg:cddl:guide-model-access` `Cddl::rules`, `node` and `comments` lend storage without performing an accounted traversal. A productive consumer using their borrowed records admits each checked handle or coordinate access on its selected lane and charges its own ordered walk; repeated access is repeated work even when the borrow points at the same backing. Syntax operations that traverse the model charge those accesses themselves. This keeps descriptor extraction's frames and resolver following in their respective owners while the syntax package retains the model (`dec:cddl:syntax-charge-mapping`), (`dec:cddl:syntax-operation-order`), (`dec:constraints:descriptor-alias-ownership`), (`dec:execution:account-shared-borrow`).

**Signature (Text and source handoff)** · `sig:cddl:guide-text` `ParsedCddl` keeps a separate immutable attachment. Borrowed reads retain the caller's source; owned reads move the caller's buffer only after custody and closing work are admitted. `into_model` settles the source attachment before returning the model; failed settlement returns the same parsed owner in `IntoModelFailure` for a reserved retry. `CddlText` is a new complete output buffer, never a rewrite of received source. `node_span`, `rule_span` and `comment_span` take the selected lane and admit one indexed access for their typed coordinate before reading the span (`dec:cddl:syntax-diagnostics`). The style, accessors and owned closing fields are frozen under (`def:cddl:retained-source`), (`dec:cddl:publication-handoff`), (`dec:cddl:syntax-account-binding`). `OwnedReadFailure::source` returns the original buffer if custody refused; after acceptance the operation carrier holds it on a failed close. A failed owned read closes transferred input by the reserved path; custody refusal leaves it with the caller (`dec:cddl:syntax-cleanup`), (`dec:execution:account-reservation-custody`).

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
pub struct OwnedReadFailure<'p, P: SyntaxContext + ?Sized + 'p> {
    pub failure: CddlOperationFailure<'p, P>,
    pub source: Option<Vec<u8>>,
}
pub struct AuthoringInputFailure<'p, P: SyntaxContext + ?Sized + 'p> {
    pub failure: CddlOperationFailure<'p, P>,
    pub text: String,
}
pub struct BuilderInputFailure<'p, P: SyntaxContext + ?Sized + 'p, T> {
    pub failure: CddlOperationFailure<'p, P>,
    pub input: Option<T>,
}
pub struct IntoModelFailure<'s, P: SyntaxContext + ?Sized> {
    parsed: ParsedCddl<'s, P>,
}
impl<'s, P: SyntaxContext + ?Sized> IntoModelFailure<'s, P> {
    pub fn close_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn retry_into_model(self) -> Result<Cddl<P>, Self>;
}
impl<P: SyntaxContext + ?Sized> CddlText<P> {
    pub fn as_bytes(&self) -> &[u8];
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
impl<'s, P: SyntaxContext + ?Sized> ParsedCddl<'s, P> {
    pub fn model(&self) -> &Cddl<P>;
    pub fn source_bytes(&self) -> &[u8];
    pub fn node_span<'p>(&self, id: NodeId, lane: &'p P)
        -> Result<Option<Span>, CddlOperationFailure<'p, P>>;
    pub fn rule_span<'p>(&self, index: usize, lane: &'p P)
        -> Result<Option<Span>, CddlOperationFailure<'p, P>>;
    pub fn comment_span<'p>(&self, index: usize, lane: &'p P)
        -> Result<Option<Span>, CddlOperationFailure<'p, P>>;
    pub fn into_model(self) -> Result<Cddl<P>, IntoModelFailure<'s, P>>;
}
```

**Signature (Typed format operations)** · `sig:cddl:guide-format` `read_document`, `write_document`, `read_type`, `write_type`, `read_group` and `write_group` are the native format entries. Borrowed input is the default; `read_owned_document` explicitly transfers an admitted owned source. Fragments use the same event and close rules. No arbitrary user `Serialize` or `DeserializeSeed` callback enters this accounted route. Their names, parameter roles and order, success types and failure classes are frozen under (`dec:cddl:typed-entry-points`), (`cav:cddl:serde-callback-boundary`), (`def:cddl:syntax-failures`). A retained result requested on a borrowed-only lane uses the `owned-closing` unsupported-capability carrier before acquisition (`dec:cddl:syntax-account-binding`).

```rust
// pn_cddl_serde::format; re-exported at crate root; frozen operation set
pub fn read_document<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], lane: &'p P)
    -> Result<ParsedCddl<'s, P>, CddlOperationFailure<'p, P>>;
pub fn read_owned_document<'p, P: SyntaxContext + ?Sized>(source: Vec<u8>, lane: &'p P)
    -> Result<ParsedCddl<'static, P>, OwnedReadFailure<'p, P>>;
pub fn write_document<'p, P: SyntaxContext + ?Sized>(model: &Cddl<P>,
    style: CddlTextStyle, lane: &'p P) -> Result<CddlText<P>, CddlOperationFailure<'p, P>>;
pub fn read_type<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], lane: &'p P)
    -> Result<TypeFragment<P>, CddlOperationFailure<'p, P>>;
pub fn write_type<'p, P: SyntaxContext + ?Sized>(model: &TypeFragment<P>,
    style: CddlTextStyle, lane: &'p P) -> Result<CddlText<P>, CddlOperationFailure<'p, P>>;
pub fn read_group<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], lane: &'p P)
    -> Result<GroupFragment<P>, CddlOperationFailure<'p, P>>;
pub fn write_group<'p, P: SyntaxContext + ?Sized>(model: &GroupFragment<P>,
    style: CddlTextStyle, lane: &'p P) -> Result<CddlText<P>, CddlOperationFailure<'p, P>>;
```

**Signature (Failures and literals)** · `sig:cddl:guide-failure` `Account` borrows the provider's original retained cause for the operation lifetime, distinct from located syntax and authored-model refusals. `SyntaxKind` distinguishes invalid UTF-8, grammar and trailing input. A fixed failure code and borrowed span are returned without allocating a diagnostic string. A line and column lookup scans the retained source from origin to the requested offset, charging newline and UTF-8 inspection even where a physical index finds the answer faster; rich expected and found text and source snippets use the same account and identify truncation, and a stop latched on the operation's account, or the ending of its action with `ActionEnded`, admits no new diagnostic work (`dec:cddl:syntax-diagnostics`). Decoding yields the exact integer, decoded text or bytes beside the caller's original span; it does not narrow wide values. A retained decoded value owns its text or magnitude page reservations through `SyntaxClose`; the borrowed `decode_literal_into` route fills a caller-owned target whose scoped closing authority stays in that operation. An integer's `magnitude_be` is its minimal big-endian magnitude, so zero is an empty magnitude with `negative` false and no decoded integer has a leading zero octet. A syntactically valid float remains printable and comparable as syntax, while decoding returns `UnsupportedLiteral` with its original span (`dec:cddl:float-literal-decoding`). The variants and two closing routes are frozen under (`def:cddl:syntax-failures`), (`dec:cddl:literal-spelling`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-cleanup`). A failed retained close returns the unclosed owner and makes its original cause available through that owner.

```rust
// pn_cddl_serde::{format,ast}; frozen variants, borrowed provider failure F
pub enum CddlFailure<F> { Syntax { kind: SyntaxKind, span: Span },
    ModelShape { reason: ModelShape, node: Option<NodeId> },
    UnsupportedLiteral { span: Span }, UnsupportedCapability { capability: &'static str },
    Account(F) }
pub enum SyntaxKind { InvalidUtf8, Grammar, TrailingInput }
pub enum ModelShape { InvalidToken, InvalidEdge, WrongCategory, DuplicateEdge,
    Cycle, Unreachable, InvalidAnchor, EmptyList, AmbiguousPrint }
pub enum DecodedValue { Integer { negative: bool, magnitude_be: Vec<u8> },
    Text(String), Bytes(Vec<u8>) }
pub struct DecodedLiteral<P: SyntaxContext + ?Sized> { value: DecodedValue, close: P::Close }
pub struct LiteralTarget<'p, P: SyntaxContext + ?Sized + 'p> {
    value: Option<DecodedValue>, close: P::ScopedClose<'p>,
}
impl<P: SyntaxContext + ?Sized> DecodedLiteral<P> {
    pub fn value(&self) -> &DecodedValue;
    pub fn close(self) -> Result<(), UnclosedSyntax<P>>;
}
impl<'p, P: SyntaxContext + ?Sized> LiteralTarget<'p, P> {
    pub fn new(lane: &'p P) -> Result<Self, CddlOperationFailure<'p, P>>;
    pub fn value(&self) -> Option<&DecodedValue>;
    pub fn close(self) -> Result<(), Self>;
}
pub fn decode_literal<'p, P: SyntaxContext + ?Sized>(literal: &Literal, span: Span, lane: &'p P)
    -> Result<DecodedLiteral<P>, CddlOperationFailure<'p, P>>;
pub fn decode_literal_into<'p, P: SyntaxContext + ?Sized>(literal: &Literal,
    span: Span, target: &mut LiteralTarget<'p, P>, lane: &'p P)
    -> Result<(), CddlOperationFailure<'p, P>>;
```

**Signature (Failed-close carriers)** · `sig:cddl:guide-operation-failure` A productive operation returns `CddlOperationFailure` when a failure path owns a partial draft, parsed model, output or decoded literal. Its `cause` retains the syntax or original borrowed provider failure. `unclosed` retains acquired resources and their original owned close anchors if prepaid settlement cannot finish; one parsed owner may retain separate model and source anchors, settled in reverse acquisition order on a failed operation. `scoped_unclosed` retains a literal target and borrowed authority inside the caller operation. `RuleTableBuildFailure` separately retains a partial resolver table and its model/source borrow. The private state records the resource category and already admitted reservations, so recovery uses the same authority and never allocates a replacement error after its account has stopped. A clean failure has neither unclosed field; it is not a completed value. `OwnedReadFailure` separately returns input if custody was refused. The carriers and retry operation are frozen as this guide's rendering of (`dec:cddl:syntax-cleanup`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-reservation-custody`).

```rust
// pn_cddl_serde::format; private state retains the original resource buffers
enum PartialState {
    Draft(Draft),
    Model { arena: Vec<Node>, rules: Vec<Rule>, comments: Vec<Comment> },
    Fragment { arena: Vec<Node>, root: NodeId, comments: Vec<Comment> },
    Parsed { arena: Vec<Node>, rules: Vec<Rule>, comments: Vec<Comment>,
        spans: SourceSpans, owned_source: Option<Vec<u8>> },
    Output(Vec<u8>),
    Literal(DecodedValue),
}
pub struct CddlOperationFailure<'p, P: SyntaxContext + ?Sized + 'p> {
    cause: CddlFailure<P::Failure<'p>>,
    unclosed: Option<UnclosedSyntax<P>>,
    scoped_unclosed: Option<ScopedUnclosedSyntax<'p, P>>,
}
pub struct UnclosedSyntax<P: SyntaxContext + ?Sized> {
    state: PartialState,
    close: P::Close,
    earlier_close: Option<P::Close>,
}
pub struct ScopedUnclosedSyntax<'p, P: SyntaxContext + ?Sized + 'p> {
    state: PartialState,
    close: P::ScopedClose<'p>,
}
impl<'p, P: SyntaxContext + ?Sized> CddlOperationFailure<'p, P> {
    pub fn cause(&self) -> &CddlFailure<P::Failure<'p>>;
    pub fn into_parts(self) -> (CddlFailure<P::Failure<'p>>,
        Option<UnclosedSyntax<P>>, Option<ScopedUnclosedSyntax<'p, P>>);
}
impl<P: SyntaxContext + ?Sized> UnclosedSyntax<P> {
    pub fn close_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn retry_close(self) -> Result<(), Self>;
}
impl<'p, P: SyntaxContext + ?Sized> ScopedUnclosedSyntax<'p, P> {
    pub fn close_failure(&self)
        -> Option<&<P::ScopedClose<'p> as SyntaxClose>::Failure>;
    pub fn retry_close(self) -> Result<(), Self>;
}
```

**Argument (Failure and ownership)** · `arg:cddl:guide-failure-ownership` On a failed read, write, builder finish or literal decode, partial drafts and buffers enter their prepaid close sequence; no finished model or publication text escapes. Borrowed input remains caller-owned and byte-identical. An owned input transferred into a failed read closes through its retained lease; custody refusal returns it to its original owner. Failed settlement retains the resource and remaining closing authority. Exhaustion, `ActionEnded`, adapter violation, cancellation and returned host-resource failure retain their distinct provider causes in `Account(F)` (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-reservation-custody`).

**Argument (Failed-close ownership)** · `arg:cddl:guide-failed-close-carrier` `CddlOperationFailure` retains the partial resource and original closing authority after failed reserved settlement. `close_failure` lends the first failed close cause in prescribed settlement order without allocating a copy; `retry_close` spends only the remaining prepaid obligation and returns the same resource on another failed settlement. A scoped temporary stays in its caller's borrowed operation scope until that scope settles it; it cannot escape as an independently retained syntax result. `OwnedReadFailure` returns original input before custody acceptance and uses the operation carrier for a failed close after acceptance (`dec:cddl:syntax-cleanup`), (`dec:cddl:syntax-account-binding`).

**Signature (Resolver table and lookup)** · `sig:cddl:guide-resolver-lookup` The adapted resolver in `resolve.rs` borrows the exact retained contract/model for the table lifetime and does not own the compiled prelude. `ScopedRuleTable::build_scoped` prepares a table whose close authority remains in the caller's borrowed operation scope; `RuleTable::build_retained` requires owned closing authority before acquisition and returns a retained table. Each table owns its resolver-entry and rule-coordinate sequences. A fresh build visits contract rules in model order, finding each name among entries already formed, then prepares every standard prelude entry in unsigned UTF-8 octet order, proper prefix first. `lookup` searches distinct contract names by first occurrence, then that ordered prelude, using the common ordered linear lookup trace. A `ResolvedRule` view names the matching entry and lends its contract rule coordinates in model order through a charged cursor, or its checked immutable prelude definition. The table itself is the explicitly supplied immutable prepared operand: it retains the model owner and optional source attachment owner with source start and extent, table recipe, logical extent and closing capability from its build. Its public `lookup` pays the prescribed singleton prepared-use boundary before name lookup; no physical cache substitutes for the supplied table. `RuleTableBuildFailure` retains a partially formed table, including its borrowed backing and original closing authority, for retry if reserved settlement fails. Table close releases its acquired sequences in reverse acquisition order after all lookup borrows end, then releases its backing loan without freeing the borrowed model or compiled prelude. The names, parameter roles, success and failure classes are frozen. Descriptor preparation in `pn-document` follows returned definitions, detects cycles and enforces the singleton literal subset (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-cleanup`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-logical-lookup`), (`dec:execution:account-logical-reuse`), (`dec:constraints:descriptor-alias-ownership`), (`def:cddl:syntax-failures`).

```rust
// pn_cddl_serde::resolve; re-exported at crate root; frozen names and result classes
pub struct RuleTable<'m, P: SyntaxContext + ?Sized> {
    model: &'m Cddl<P>, source: Option<&'m Source<'m>>,
    source_start: usize, source_extent: usize, recipe: TableRecipe,
    logical_extent: usize, entries: Vec<RuleEntry<'m>>,
    rule_coordinates: Vec<RuleCoordinate>, close: P::Close,
}
pub struct ScopedRuleTable<'m, 'p, P: SyntaxContext + ?Sized + 'p> {
    model: &'m Cddl<P>, source: Option<&'m Source<'m>>,
    source_start: usize, source_extent: usize, recipe: TableRecipe,
    logical_extent: usize, entries: Vec<RuleEntry<'m>>,
    rule_coordinates: Vec<RuleCoordinate>, close: P::ScopedClose<'p>,
}
pub enum TableRecipe { ContractThenStandardPreludeV0 }
pub enum PartialRuleTable<'m, 'p, P: SyntaxContext + ?Sized + 'p> {
    Scoped(ScopedRuleTable<'m, 'p, P>), Retained(RuleTable<'m, P>),
}
pub struct RuleTableBuildFailure<'m, 'p, P: SyntaxContext + ?Sized + 'p> {
    cause: CddlFailure<P::Failure<'p>>,
    partial: Option<PartialRuleTable<'m, 'p, P>>,
}
impl<'m, 'p, P: SyntaxContext + ?Sized> RuleTableBuildFailure<'m, 'p, P> {
    pub fn cause(&self) -> &CddlFailure<P::Failure<'p>>;
    pub fn retry_close(self) -> Result<CddlFailure<P::Failure<'p>>, Self>;
}
pub struct RuleEntry<'m> { name: &'m str, origin: RuleOrigin,
    first_coordinate: Option<usize>, last_coordinate: Option<usize>, rule_count: usize }
pub enum RuleOrigin { Contract, Prelude { descriptor: usize } }
pub struct RuleCoordinate { rule_index: usize, next: Option<usize> }
pub struct ResolvedRule<'t, 'm, P: SyntaxContext + ?Sized> {
    entry: &'t RuleEntry<'m>, coordinates: &'t [RuleCoordinate],
    provider: std::marker::PhantomData<&'m P>,
}
pub struct RuleCoordinates<'t, P: SyntaxContext + ?Sized> {
    coordinates: &'t [RuleCoordinate], next: Option<usize>,
    provider: std::marker::PhantomData<P>,
}
impl<'t, 'm, P: SyntaxContext + ?Sized> ResolvedRule<'t, 'm, P> {
    pub fn name(&self) -> &str;
    pub fn contract_rules(&self) -> RuleCoordinates<'t, P>;
    pub fn prelude_definition<'p>(&self, lane: &'p P)
        -> Result<Option<&'static CompiledPreludeDefinition>, CddlOperationFailure<'p, P>>;
}
impl<'t, P: SyntaxContext + ?Sized> RuleCoordinates<'t, P> {
    pub fn next<'p>(&mut self, lane: &'p P)
        -> Result<Option<usize>, CddlOperationFailure<'p, P>>;
}
impl<'m, P: SyntaxContext + ?Sized> RuleTable<'m, P> {
    pub fn build_retained<'p>(parsed: &'m ParsedCddl<'_, P>, lane: &'p P)
        -> Result<Self, RuleTableBuildFailure<'m, 'p, P>>;
    pub fn lookup<'p>(&self, name: &Name, lane: &'p P)
        -> Result<Option<ResolvedRule<'_, 'm, P>>, CddlOperationFailure<'p, P>>;
    pub fn close_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn close(self) -> Result<(), Self>;
}
impl<'m, 'p, P: SyntaxContext + ?Sized> ScopedRuleTable<'m, 'p, P> {
    pub fn build_scoped(parsed: &'m ParsedCddl<'_, P>, lane: &'p P)
        -> Result<Self, RuleTableBuildFailure<'m, 'p, P>>;
    pub fn lookup<'q>(&self, name: &Name, lane: &'q P)
        -> Result<Option<ResolvedRule<'_, 'm, P>>, CddlOperationFailure<'q, P>>;
    pub fn close_failure(&self)
        -> Option<&<P::ScopedClose<'p> as SyntaxClose>::Failure>;
    pub fn close(self) -> Result<(), Self>;
}
```

**Signature (Compiled prelude)** · `sig:cddl:guide-compiled-prelude` `PRELUDE_V0` is an immutable array of `CompiledPreludeDescriptor` records in unsigned UTF-8 name order. Each descriptor's coordinate is its zero-based position in that array; the entry borrows its name and stores that coordinate. A definition owns no runtime parsed syntax: its static postorder nodes and root encode the exact RFC 8610 Appendix D rule body, with static child lists, spelling and comma presence. The prelude's fixed subset uses names, representation heads, tags, arrays, group entries and type alternatives; later extensions require their own checked compiled nodes. Compile-time checks establish name order and uniqueness, node categories, child-before-parent reachability and root category. Package controls compare the compiled definitions with `packages/cddl-serde/tests/corpus/rfc8610-appendix-d-prelude.cddl`. A discrepancy is a defect of the executable definition under (`rule:practice:compiled-definitions`), not a content refusal. Each fresh table still pays the complete prelude-entry preparation trace, including shadowed and unused entries; definition checks supply no cache discount (`dec:cddl:syntax-lookup`), (`dec:execution:account-logical-reuse`). The descriptor and its access path are frozen renderings of (`dec:cddl:syntax-lookup`), (`rule:practice:compiled-definitions`).

```rust
// pn_cddl_serde::resolve; immutable executable definitions
pub struct CompiledPreludeDescriptor { pub name: &'static str,
    pub definition: &'static CompiledPreludeDefinition }
pub struct CompiledPreludeDefinition { pub assignment: Assignment,
    pub parameters: &'static [&'static str], pub nodes: &'static [CompiledPreludeNode],
    pub root: usize }
pub struct CompiledPreludeNode { pub kind: CompiledPreludeKind,
    pub children: &'static [usize] }
pub enum CompiledPreludeKind { Type, Type1, Name(&'static str),
    Representation { major: u8, additional: Option<&'static str> },
    Tagged { tag: &'static str }, Array, Group,
    GroupChoice { comma_after: &'static [bool] },
    Member { key: Option<&'static str> }, Any }
pub const PRELUDE_V0: &[CompiledPreludeDescriptor];
```

**Argument (Rule coordinates)** · `arg:cddl:guide-rule-coordinates` Each distinct contract name gets one 128-logical-byte `RuleEntry` whose name borrows the retained model; a prelude entry gets the same record with `Prelude` origin and a compiled descriptor coordinate. Contract rule coordinates occupy a separate 128-logical-byte sequence. On each contract rule in model order, append a `RuleCoordinate` containing that rule's index and an empty next link, then set the previous coordinate's next link for that entry, or its first link on the first attachment; update the entry's last link and count. The append follows the record growth trace. Write each new 128-logical-byte coordinate record, rewrite the complete previous coordinate record when its link changes and rewrite the complete 128-logical-byte entry record when its first, last or count field changes, admitting each destination-octet block before its write. The count and indices use exact natural arithmetic. `contract_rules` starts at the entry's first link; each `next` admits one fixed scalar presence check and, when present, one checked coordinate access before lending the `Cddl::rules` index and following the recorded link. It returns no coordinates for prelude entries. `prelude_definition` admits one checked descriptor access at the entry's coordinate and lends the static definition; it returns none for contract entries. Thus interleaved model rules do not masquerade as one contiguous slice of table storage. The compiled definition's body is traversed only when resolution follows it, under the resolver's iterative charged traversal (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-storage`), (`dec:cddl:syntax-charge-mapping`).

**Signature (Resolved views)** · `sig:cddl:guide-resolved-views` `ResolvedSyntax` borrows the parsed model and owns its prepared table, so neither a self-reference nor an unaccounted clone of the contract is needed. `Schema` is a derived contract view over that resolved syntax, retaining the exact source attachment through the borrow without selecting an instance-checking root. `resolve` performs explicit name preparation and reference checking after syntax reading on an owned-backed lane; `Schema::from_resolved` consumes that resolved view without parsing again. `write_schema` produces a separate `CddlText` through the native writer; it does not substitute that text for received source. These route names and success classes are frozen renderings of (`impl:cddl:resolved-schema-integration`), (`dec:cddl:typed-document-interface`), (`dec:cddl:publication-handoff`), (`dec:cddl:syntax-account-binding`). The present `parse_schema` text-to-draft route with `SchemaLimits` retains its own account until its reachable helpers are converted (`dec:cddl:syntax-extents`). Three parts are renderings this guide still owes, so the derived route's refusal path, its coexistence with the present route and its handoff to Foundation's intake are not yet buildable from it. `resolve` returns `CddlOperationFailure`, which carries neither the resolver's duplicate-definition, generic-arity and unresolved-reference refusals that (`impl:cddl:resolved-schema-integration`) retains nor the partial table of `RuleTableBuildFailure`. The present route's `Schema` built by `SchemaBuilder::finish`, its `write_schema` and the unaccounted `ResolvedSyntax` consumed by the existing `prepare_syntax` intake in `pn-document` share their names with the declarations below, and this guide does not yet say which keeps each name while both routes exist. (`dec:cbor:foundation-description-intake`) transfers resolved syntax retaining its source, resolver recipe and original resource owners into a theory, while `ResolvedSyntax` here borrows the parsed model that owns them; this guide does not yet name the owner that intake moves.

```rust
// pn_cddl_serde::{resolve,schema,publication}; explicit derived route
pub struct ResolvedSyntax<'m, 's, P: SyntaxContext + ?Sized> {
    parsed: &'m ParsedCddl<'s, P>, table: RuleTable<'m, P>,
}
pub struct Schema<'m, 's, P: SyntaxContext + ?Sized> {
    resolved: ResolvedSyntax<'m, 's, P>,
}
impl<'m, 's, P: SyntaxContext + ?Sized> ResolvedSyntax<'m, 's, P> {
    pub fn parsed(&self) -> &ParsedCddl<'s, P>;
    pub fn rules(&self) -> &RuleTable<'m, P>;
    pub fn close_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn close(self) -> Result<(), Self>;
}
impl<'m, 's, P: SyntaxContext + ?Sized> Schema<'m, 's, P> {
    pub fn from_resolved(resolved: ResolvedSyntax<'m, 's, P>) -> Self;
    pub fn resolved(&self) -> &ResolvedSyntax<'m, 's, P>;
    pub fn close_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn close(self) -> Result<(), Self>;
}
pub fn resolve<'m, 's, 'p, P: SyntaxContext + ?Sized>(
    parsed: &'m ParsedCddl<'s, P>, lane: &'p P)
    -> Result<ResolvedSyntax<'m, 's, P>, CddlOperationFailure<'p, P>>;
pub fn write_schema<'p, P: SyntaxContext + ?Sized>(
    schema: &Schema<'_, '_, P>, style: CddlTextStyle, lane: &'p P)
    -> Result<CddlText<P>, CddlOperationFailure<'p, P>>;
```

**Signature (Serde events)** · `sig:cddl:guide-serde-events` The manual `serde_core::Serialize` implementations for the model and fragments and context-bearing `DeserializeSeed` implementations use exactly (`tab:cddl:serde-event-layout`) and (`tab:cddl:serde-node-records`): `Cddl` has `arena, rules, comments`; fragments have `arena, root, comments`; `Node` is the six-category enum; `NodeId` and `Gap` are canonical unsigned decimal strings. The backend rejects duplicate, unknown and missing fields, wrong variants and wrong root category; `deserialize_any` and `deserialize_ignored_any` do not forgive them. Both sides report `is_human_readable = true`. The backend is private, so no public arbitrary Serde entry is promised (`def:cddl:serde-events`), (`dec:cddl:native-format-boundary`).

## Behavior and implementation · `sec:cddl:guide-recipe`

**Procedure (Syntax owner)** · `alg:cddl:guide-syntax-recipe` In `packages/cddl-serde/src/ast.rs`, replace recursively owned syntax with the flat postorder records above; `lex.rs` validates UTF-8 and exact leaf spellings without numeric narrowing; `parse.rs` uses explicit continuation frames and ordered grammar alternatives from RFC 8610 Appendix B. It appends each node after children, records original spans, validates end of input and does not resolve names. `comments.rs` stores exact bodies after `;` at grammar-admitted atom gaps. The parser neither relocates directives nor splits their arguments (`dec:cddl:syntax-language-extent`), (`alg:cddl:iterative-syntax`), (`dec:cddl:directive-preservation`).

**Procedure (Render and Serde)** · `alg:cddl:guide-format-recipe` In `print.rs`, traverse postorder handles with explicit frames, emit atoms and anchored comments under (`tab:cddl:text-layout`), and buffer one complete `CddlTextV0` output. `format/ser.rs` collects audited fixed-depth Serde events into a checked flat draft before that renderer; `format/de.rs` parses one flat draft and exposes it through strict visitors to the model seed. `format.rs` owns typed entry points. No recursive handle expansion, generic value intermediate, schema inference or second parser is introduced (`dec:cddl:serde-execution`), (`dec:cddl:text-style`).

**Procedure (Derived views)** · `alg:cddl:guide-derived-recipe` In `resolve.rs`, `schema.rs` and `publication.rs`, adapt resolved-schema preparation to arena access and iterative continuations while retaining its explicit refusal and source distinction. `build_scoped` prepares entries and closes their reservations inside the borrowed operation; `build_retained` first obtains owned closing authority and retains it with the table. Both visit every contract rule in model order, searching entries already formed, then every standard prelude descriptor in unsigned UTF-8 order. For each prelude descriptor, enter, read its indexed slot, ensure the next resolver slot, write its 128-octet record, increment table length and exit, including shadowed and unused entries. A supplied immutable table's `lookup` compares its own retained support key against its singleton support record by the model-owner, source-presence, optional source-owner/start/extent and recipe sequence in (`tab:cddl:guide-primitive-expansion`) before the name lookup. A physical cache selects no charge. Following an alias, detecting a cycle and enforcing a literal subset stay with descriptor preparation (`dec:constraints:descriptor-alias-ownership`). A syntax read alone does not call resolution or establish document identity. `accounting.rs` holds the leaf port and local close state; `packages/document/src/cddl_account.rs` wraps the selected common `Lane`, `Stop` and `OwnedClosingLease` without another balance (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-logical-reuse`), (`dec:execution:accounting-package-ownership`).

**Argument (Accounting and disposal)** · `arg:cddl:guide-accounting-proof` Each inspected source octet, token transition, Serde field, comparison, copied byte, allocation request and release follows (`tab:execution:account-primitive-charges`) and (`tab:execution:account-composed-charges`), with one sequential administrative admission and prescribed counter growth per primitive. Admission precedes action; cursor backtracking retains charges and the first serial refusal. A returned host, source or storage failure, cancellation, `ActionEnded` or adapter-contract violation from a started action is recorded in the provider's first-cause latch before return; re-entry returns that same cause without advancement (`dec:execution:account-started-failure`), (`dec:cddl:syntax-account-binding`). Syntax operations are serial and prescribe no forks, joins or logical suspensions; their token and model actions are finite functions of checked spans and coordinates, with no external-progress retry or global issuance counter (`dec:cddl:syntax-operation-order`), (`dec:cddl:syntax-charge-mapping`), (`tab:execution:account-finite-families`). Depth is logical syntax depth: a body root is one and each ownership edge adds one; siblings do not add. Each model, draft, copied source and output buffer holds or enlarges prepaid close authority before acquisition or growth. Temporary reservations close in reverse acquisition order; retained results close in the requesting owner's final close sequence in reservation occurrence order. Normal drop and partial-construction closure consume only reserved work. Host allocation failure remains distinct from exhaustion (`def:cddl:syntax-depth`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-closing-transitions`).

**Argument (Allowance refusal)** · `arg:cddl:guide-allowance-refusal` Exhaustion occurs when the next prescribed admission cannot fit a bounded allowance; reaching its ceiling exactly is not exhaustion, and a syntax operation that needs no further primitive completes. After a refusal, no new productive syntax work or resolver call starts under the refusing account in any lane or operation sharing it. Only closing actions admitted under that account before the refusal and the statement of its exhaustion outcome remain; work under another allowance keeps its own prescribed trace and outcome. The failed admission starts no action, while already committed charges remain committed (`dec:transport:allowance-refusal-amendment`), (`rule:execution:no-calls-after-exhaustion`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Procedure (Logical storage rendering)** · `alg:cddl:guide-storage-trace` In `ast.rs`, `parse.rs`, `print.rs`, `comments.rs` and `resolve.rs`, keep arena nodes, rule records, comment anchors, child-handle lists, resolver entries, resolver rule coordinates and continuation frames as separate logical resident sequences in their declared traversal order. Each record occupies one 128-logical-byte slot; put variable text and child lists in separate sequences and check at compile time that each concrete fixed record fits its slot. A sequence starts at zero slots, requests four slots on first insertion and doubles before the first insertion beyond capacity. Its full new capacity is one logical allocation request; replacement copies occupied slots in order as one copy run and releases the old reservation at its prescribed checkpoint. A text, retained source copy or output buffer reserves 1,024 one-byte slots for each logical page from content origin, including the final short page, only when that content is backed. A borrowed source requests no resident storage. Accepted owned-source custody records the source's logical content extent with zero allocation-request delta. Scoped tables close their entry and coordinate sequences inside the borrowed operation in reverse acquisition order; retained tables close them in that order at the requesting owner's final close sequence. The record and page sizes are logical schedule quantities; physical layout and append partition select no charge (`dec:cddl:syntax-storage`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-logical-quantities`), (`dec:execution:account-reservation-custody`).

**Table (Syntax primitive expansion)** · `tab:cddl:guide-primitive-expansion` Each row gives the admission before its logical action, in the serial order of (`dec:cddl:syntax-operation-order`); every primitive adds the common administrative charge and width growth. A composite's covered internal reads or arithmetic are not charged a second time (`dec:cddl:syntax-charge-mapping`), (`tab:execution:account-primitive-charges`), (`alg:execution:account-administrative-charge`).

|Action|Primitive sequence and refusal boundary|
|------|---------------------------------------|
|Source or lexical inspection|A source run begins when a grammar terminal first examines an octet at the current cursor and ends at its success, failure, end of source or cursor rewind; the next attempt starts a new run even when it rereads the same octets. Admit each run in 1,024-octet blocks from that run's origin before its first octet. Each UTF-8 or fixed token predicate is one fixed scalar operation; cursor length, offset and count operations use exact naturals. A failed alternative keeps its complete inspected blocks.|
|Grammar transitions|Enter each attempted RFC 8610 Appendix B production, each ordered alternative candidate and each repetition continuation with its own 4-W structural primitive, including a candidate that fails after its admitted prefix; a terminal test is one fixed scalar predicate after its source block admission. Enter each completed syntax node or contract rule application once and exit each entered frame with one 1-W frame-exit primitive. The next alternative begins only after the previous mismatch; invalid UTF-8 or the final mismatch ends the parse. No parser call-stack frame, lookahead buffer or physical token chunk adds an event.|
|Node, rule and Serde traversal|For each flat record in model order, enter one 4-W structural primitive, then one 4-W structural primitive for each field or variant check in the exact order of (`tab:cddl:serde-event-layout`) and (`tab:cddl:serde-node-records`); an option's presence check and its present value visit are separate, and each sequence element takes one continuation. A checked handle access is one 1-W indexed access; exit each entered record or continuation with one 1-W frame-exit primitive. Serialize and deserialize use the same event positions; their distinct construction or projection work remains separately charged.|
|Lexical or name equality|Compare exact UTF-8 lengths with one natural comparison; then inspect corresponding octets from origin in logical blocks, admitting the complete next block before its first octet. Early difference retains that block's full charge.|
|Copy and output|Admit one source read and one destination write per copied octet in the same logical block. Rendering has one logical write over the complete produced text from output origin, split into 1,024-octet blocks and a final shorter block; buffer append partition adds no write.|
|Record growth and close|Before first insertion request `4 * 128` logical resident bytes; before insertion beyond capacity `c`, request `2 * c * 128` bytes, move `c * 128` occupied logical bytes in order with the copy charge of one source read and one destination write per octet, and release the old reservation at its checkpoint. Each request is one 32-W primitive adding its full new capacity to the allocation dimension; each release is one 32-W primitive paid from prepaid closing work and refunds no request.|
|Text and source capacity|Reserve one 1,024-byte resident page as each backed logical page is reached, including a full page request for a short final page; a borrowed source has no request. Accepted owned-source custody records its exact content extent with zero request delta.|
|Resolver search|For each contract rule, search only formed contract entries by the common natural length compare, indexed access, name equality and natural index add; append or attach its rule coordinate in model order. A lookup searches the ordered distinct contract entries and then the ordered prelude entries with that same trace; a miss includes the final length comparison. Name equality is exact length comparison followed by paired octet blocks from origin.|
|One prelude entry|In fixed unsigned UTF-8 order, admit one 4-W structural entry, one 1-W indexed descriptor access, any next-slot growth from the record sequence rule, one 128-octet destination write for the record fields in order (borrowed name, compiled definition coordinate, prelude origin, empty contract-rule list), one exact-natural table-length addition and one 1-W frame exit. Every entry takes this trace, including shadowed and unused entries; its borrowed fields request no text or syntax-body copy.|
|Prepared table use|An explicitly supplied immutable table pays a 4-W entry, then the common default search of its singleton support sequence: compare index zero with length one as exact naturals, access slot zero, compare the retained model owners by one 4-W opaque-owner test, compare source presence by one fixed scalar operation and, when present, compare source owners by one 4-W test followed by exact-natural comparisons of start and extent; compare the recipe discriminator by one fixed scalar operation last. The sought key is this table's retained key, so it matches at slot zero; then admit one 1-W checked-slot access and one 1-W exit. No name search begins before this boundary completes.|
|Decimal integer decode|Inspect the spelling from its origin in 1,024-octet blocks; validate each sign/digit with a fixed scalar predicate. Starting with an empty big-endian magnitude, process decimal digits left to right. For each digit, set carry to its value and scan the existing magnitude from least significant octet backwards: compare the exact-natural cursor with zero, subtract one, access and read that octet, multiply it by ten and add carry as separate fixed scalar operations, take remainder and quotient by 256 as two further fixed scalar operations, and write the remainder to that slot; repeat, including the terminal cursor comparison. Compare carry with zero as a scalar. When positive, add one to the exact-natural length, acquire the next 1,024-octet page only if the new logical position crosses a page boundary, shift the old octets right by one in reverse order with one source read and destination write each, then write carry at origin. Each digit's reverse scan and shift are separate logical octet runs split into blocks from their least-significant end. Zero retains an empty magnitude and a false negative flag. Every admission precedes its read, write, arithmetic or reservation; a refused admission ends this serial decode without a value.|
|Prepared table close|Scoped or retained table close releases the rule-coordinate and entry sequences in reverse acquisition order after lookup borrows end, with each original reservation and prepaid release work.|

**Argument (Primitive occurrence map)** · `arg:cddl:guide-primitive-occurrences` The primitive positions in (`tab:cddl:guide-primitive-expansion`) expand the serial parse, render, Serde, equality, clone, builder-validation, decimal decoding and resolver traces; a fused implementation retains those admissions and their first-refusal boundaries. Each physical realization uses the same prescribed action sequence, including failed grammar prefixes and authoring render/reparse/compare, without charging a composite's covered work again. The table's field and variant map is the complete ordered design event map, including the subordinate records. The record and text growth rule applies at each logical insertion or page crossing, independent of host backing capacity. A table's own `lookup` uses its retained identity as the sought singleton support key, then pays the separately prescribed ordered name search. Two literal traces are not yet complete, so their exact charges cannot be built from this table. The decimal row fixes the order of its actions but not their admission granularity: whether each scanned octet's access, read and remainder write are admitted one by one or under the block admissions of the digit's octet run, how the first digit's empty shift is admitted, and whether taking a digit's value and clearing the sign of a zero magnitude are charged. The conversions of hexadecimal and binary integers, text escapes and byte-string spellings, which (`dec:cddl:literal-spelling`) also assigns to this package, have no row. All operations are serial and prescribe no fork or suspension (`dec:cddl:syntax-operation-order`), (`dec:cddl:syntax-charge-mapping`), (`dec:cddl:syntax-storage`), (`dec:cddl:syntax-lookup`), (`dec:execution:account-operation-traces`), (`dec:execution:account-logical-reuse`).

**Argument (Literal delegation)** · `arg:cddl:guide-literal-delegation` `decode_literal` and `decode_literal_into` use the syntax owner's same literal-token trace; the latter keeps decoded storage in the caller's scoped target. Descriptor preparation invokes that trace on its selected lane for each extracted literal, then charges its own decoded-value validation and alias traversal. It does not add another literal-token scan for the same decoding occurrence (`dec:cddl:literal-spelling`), (`alg:constraints:descriptor-charge-blocks`), (`dec:constraints:descriptor-alias-ownership`).

**Example (Fixed primitive charges)** · `ex:cddl:guide-charge-vectors` At a one-limb account state with no width growth, a started 4-W grammar entry costs 512 W administration plus 4 W base, or 516 W. A prelude entry with its next record slot already reserved has five admissions: 4 W entry, 1 W descriptor access, 128 W record write, 2 W for exact-natural addition of a one-limb table length and one, and 1 W exit. Its base is 136 W and its administration is `5 * 512 = 2,560` W, so that suffix costs 2,696 W; record growth, preceding lookup, and close are separate. A 128-octet record copy costs 256 W base plus one block administration of 512 W, or 768 W in the same one-limb state. A prepared-table use with source present, one-limb identity offsets and no growth has eleven admissions: entry 4 W, singleton length comparison 2 W, indexed access 1 W, model-owner test 4 W, source-presence comparison 1 W, source-owner test 4 W, source start and extent comparisons 2 W each, recipe comparison 1 W, checked slot 1 W and exit 1 W; its base is 23 W and its administration is `11 * 512 = 5,632` W, hence 5,655 W before name search. These are local vectors with stated account-state and slot conditions, not a whole parse or table total (`tab:execution:account-primitive-charges`), (`alg:execution:account-administrative-charge`), (`dec:cddl:syntax-lookup`).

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
|`accounting.rs`, adapter|(`dec:transport:allowance-refusal-amendment`): with an allowance one short of the trace, the last prescribed admission is refused and no later productive action starts under that account in any of its lanes; the exact-ceiling neighbour completes; the refused case records its refusal and closes from prepaid authority.|
|`resolve.rs`, `schema.rs`, `publication.rs`|(`cav:cddl:syntax-not-conformance`): syntax success cannot assert resolution or contract admission; unresolved-name neighbour reaches the existing resolver refusal.|
|`resolve.rs`, scoped and retained table owners|(`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-cleanup`): inspect every compiled prelude descriptor, including unused and shadowed names; compare one-limb entry and copy suffixes with (`ex:cddl:guide-charge-vectors`), then close entry and coordinate sequences in reverse acquisition order.|

**Table (Path to case selection)** · `tab:cddl:guide-cases` Package tests use literal expected bytes from `pn_transport_test_fixtures::text::cddl_cases` for source and spelling cases, with owner-local cases for exact arena edges, event faults and account transitions. The recorder observes a real provider and actual allocation site; it cannot itself qualify a standalone provider (`def:testing:shared-vector`), (`dec:testing:design-text-provider`), (`verif:cddl:native-serde-controls`).

|Case and vector ID|Path and expected observation|
|------------------|-----------------------------|
|`syntax_families`, owner-local corpus table|Each rule, Type2, occurrence, key/cut, generic, empty group and comment family survives model/text/model equality; output follows `CddlTextV0`.|
|`fixed_point_and_controls`, owner-local source table|For each accepted source row, writing the parsed model gives N and reading and writing N gives exactly N; an unknown control and an unresolved name parse without semantic evaluation, and their explicit resolution reaches the resolver's own refusal.|
|`descriptor_literals`, owner-local source table|An authored `.pn` control literal and an alias rule retain ordered literal spelling and node spans; `lookup` of the alias name returns a rule whose rule list holds the alias rule's index, whose `rule_span` is the authored rule's span, and a name that neither the contract nor the standard prelude defines returns `None`; an escaped text literal and a hexadecimal byte literal decode to their exact values; writing the parsed contract creates separate text and leaves the retained source unchanged.|
|`deep_iteration`, owner-local generated draft|Syntax nested beyond the old depth guard completes on a deliberately small stack under sufficient bounded and unbounded providers through read, write, Serde, `try_equal`, `try_clone`, `describe`, ordinary drop and a partial-construction failure.|
|`source_and_layout`, `cddl-source-crlf-v0`|Input `; @pn-version 1 0 0\r\nr=0x18\r\n` retains those exact bytes; normalized output is `; @pn-version 1 0 0\nr = 0x18\n`, separate from the source.|
|`literal_values`, `cddl-wide-literals-v0`|Input `r=18446744073709551616\n` yields normalized `r = 18446744073709551616\n` and decodes by the decimal trace to exact magnitude bytes `01 00 00 00 00 00 00 00 00`; decimal neighbours `0`, `24` and `256` yield empty, `18` and `01 00` magnitudes respectively, with a false negative flag for zero; owner-local neighbours also cover escaped text, hexadecimal bytes and wide occurrence bounds.|
|`float_literal`, owner-local source case|Input `r=1.5\n` parses and writes `r = 1.5\n`; decoding its number returns `CddlOperationFailure` whose cause is `CddlFailure::UnsupportedLiteral` with the original literal span, while an adjacent integer decodes exactly (`dec:cddl:float-literal-decoding`).|
|`bad_events`, owner-local event records|Unknown, duplicate and missing fields, wrong variant and root category refuse; valid neighbour succeeds.|
|`shape_and_syntax`, owner-local drafts and source|Invalid token, trailing bytes, bad edge category, duplicate edge, cycle, unreachable node, bad anchor, empty required list and authored ambiguity refuse at their respective boundaries, while an empty group choice is accepted.|
|`account_and_close`, owner-local provider controls|Default, zero, exact-ceiling, one-short and unbounded provider selections; a one-short refusal prevents later productive action under the refusing account, while the exact-ceiling case completes; returned host failure stays distinct; retained and partial resources close from prepaid authority.|
|`resolver_table_owners`, owner-local source and provider controls|A borrowed serial lane and a selected child lane prepare and close scoped tables without promotion; an owned lane retains a table beyond its productive call and closes it from its original authority. Both traces prepare shadowed and unused prelude entries, compare cold and warm physical caches, and pay the full fresh trace unless the caller explicitly supplies the immutable table; its own lookup pays the singleton support trace before name search. Failed settlement retains its table and original close authority.|
|`primitive_suffixes`, owner-local meter controls|At one-limb state, compare a started 4-W entry at 516 W, a no-growth prelude entry at 2,696 W, a 128-octet record copy at 768 W and the source-present prepared-use boundary at 5,655 W; vary physical record size and output append partition without changing charges.|
|`decimal_trace`, owner-local meter controls|Compare the charged digit scans, scalar arithmetic, reverse octet visits, carry insertion and page growth for `0`, `24`, `256` and the wide literal; refuse an admission inside a digit walk and preserve its preceding charged prefix without a decoded value.|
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
|`pn-document` package owner, sole writer: new `packages/document/src/cddl_account.rs` and its `mod cddl_account;` registration in `packages/document/src/lib.rs`|Implement the leaf port over the caller's selected `&Lane<'_>`: wrap it for productive actions, `Stop` by loan and `OwnedClosingLease` for retained close, and refuse a retained-result request on a borrowed-only lane with `OwnerRequired` before acquisition. Convert a reservation to owned close by its `into_owned` on the already owned-backed lane, without borrowing `OwnedAccount` beside the root loan. The adapter takes no `Context` and promotes nothing; retained-result setup at the serial root selects `OwnedAccount` before borrowing. Preserve reservation identity, capacity and prepaid obligations; export only on the document composition route (`dec:cddl:syntax-account-binding`), (`dec:execution:account-shared-borrow`).|
|`pn-document` package owner: `packages/document/src/{lib,evidence,publication}.rs`, `packages/document/src/evaluation/{mod,prepared,borrowed,control}.rs`, `packages/document/tests/declarations.rs`; `pn-document-derive` package owner: `packages/document-derive/src/document.rs`; `pn-envelope` package owner: `packages/envelope/src/{case,declaration,declaration_evidence}.rs`, `packages/envelope/src/theory/{mod,fragment,companion,inclusion,restraint}.rs`, `packages/envelope/tests/declarations.rs`|Migrate recursive `ast`/`syntax` matches on `Type`, `GroupEntryKind`, `OccurKind`, `Operator`, `Operation`, `RuleBody` and `Name`, and helpers `ast::entry_key` and `ast::member_key_uint`, to `Cddl::node` over `NodeId` with explicit frames; replace `lex::NumberToken` and `lex::ByteQual` value reading with `decode_literal`; use `write_document` or `try_equal` for text or model comparison; use exact `ast::Comment` gaps and bodies while contract admission interprets directives; use `read_document` through the composed adapter for parsing. `ResolvedSyntax`, `resolve::resolve`, `Schema` and `write_schema` use the explicit derived route of (`sig:cddl:guide-resolved-views`); existing `SchemaBuilder` and `parse_schema` keep their legacy account until conversion, and `RuleTable` callers move to the lane-taking build and `lookup` of (`sig:cddl:guide-resolver-lookup`). `SchemaLimits` bounds only the legacy route until reachable helpers are converted (`dec:cddl:syntax-extents`), (`dec:cddl:syntax-account-binding`).|
|Testing fixture owner: `testing/fixtures/src/lib.rs`|Add `cddl-source-crlf-v0` and `cddl-wide-literals-v0` with the exact input/output bytes in (`tab:cddl:guide-cases`), sources (`ex:cddl:source-round-trip`) and (`dec:cddl:literal-spelling`), and library-assigned fixture edition `[0, 0, 0]` under (`dec:transport:stable-identities`); keep product imports out.|
|Testing verification owner: `testing/verification/consumers/cddl-serde/Cargo.toml`, its lock and test source|Add a detached consumer only with an admitted caller-owned provider; select actual read/write/refusal/retained-close and absence of CBOR and execution edges under gate and release.|
|Shared testing guide owner: `docs/testing.md`|Index the actual `packages/cddl-serde/tests/` files, the two `cddl-*` vector IDs above, selected `test-support` feature, gate/release commands and detached consumer when those paths exist.|
|Package documentation owner: `packages/cddl-serde/README.md`|At the implementation commit, replace recursive/current-limit examples with explicit `CddlBuilder`, typed read/write, exact source handoff and a warning that parsing does not resolve or admit a contract.|
|Status entry owner: `docs/design/transport-design-status.md`|When the code lands, record the deferred entries of (`cav:cddl:guide-backlog`) in the completion record beside (`tab:transport:implementation-gaps`).|

**Argument (Dependency join)** · `arg:cddl:guide-join` The concrete port and close binding is fixed by (`dec:cddl:syntax-account-binding`). A complete build also needs actual common-account code, the integrated adapter, shared test support and admitted development roots. Unresolved: toolchain admission and qualification evidence for the selected fallible local owner provider of (`dec:execution:account-owned-provider`), which retained-result setup needs to promote a `Context` to `OwnedAccount`. Settles with (`open:execution:account-owned-promotion`). Typed document admission, descriptor preparation, scalar authors and public adapters consume this package's interface under (`dec:cddl:typed-document-interface`).

## Compatibility and conditions · `sec:cddl:guide-closure`

**Argument (Compatibility boundary)** · `arg:cddl:guide-compatibility` Recursive syntax access and print-based comparison use the flat checked model and accounted `try_equal`; callers needing resolution invoke it explicitly. `CddlTextV0` identifies the layout in this revision and does not replace original received source. From the stable release, a changed meaning takes a new style identifier; before it, library-assigned editions remain zero (`dec:cddl:text-style`), (`dec:transport:stable-identities`), (`impl:cddl:resolved-schema-integration`). Exact document identity and descriptor semantics remain with their designs.

**Caveat (Provider qualification)** · `cav:cddl:guide-binding` The CBOR-independent port, primitive schedule, owned close and failure-loan binding are fixed by (`sig:cddl:syntax-account-port`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-storage`). Unresolved: the integrated and independent providers satisfy that binding in actual read, write, original-failure and retained-close paths. Settles with (`open:cddl:concrete-account-binding`).

**Argument (Standalone qualification)** · `arg:cddl:guide-detached` A detached caller-owned provider has the same port, close, charge and failure obligations as the composed adapter, with no CBOR or execution package edge in its selected graph. A local `MeterRecorder` demonstrates local charge observations only; it does not qualify a production provider (`cav:cddl:account-adapter-assumption`), (`dec:testing:design-text-provider`).

**Open Question (Shared admission)** · `open:cddl:guide-admission` Unresolved: exact admitted tool releases, fixture and verification roots, dependency and lock records, and current-entry selections support the package and detached-consumer verification paths. Settles with (`open:testing:design-evidence`). Package root and workspace changes remain separate source ownership requests (`cav:testing:shared-tools-unresolved`), (`cav:testing:tools-open`).

**Argument (Float literal decoding)** · `arg:cddl:guide-float-literal` A float-category number remains valid CDDL syntax with its exact spelling, so parsing, rendering and model equality accept it. Exact-value decoding returns `CddlFailure::UnsupportedLiteral { span }` at the original literal span; it does not approximate the value or recast the refusal as malformed source or model shape. This keeps syntax coverage separate from the interpreter's supported value domain (`dec:cddl:float-literal-decoding`), (`cav:cddl:syntax-not-conformance`).

**Caveat (Further tests)** · `cav:cddl:guide-backlog` Two risk-backed entries in the form of (`def:testing:deferred-test`) belong to the `pn-cddl-serde` package owner. First, seeded random combinations of corpus productions, comment gaps and literal spellings through model/text/model equality and the text fixed point put (`def:cddl:round-trip-guarantees`) and (`dec:cddl:syntax-ambiguity`) at risk: an interaction of ordered alternatives, comment anchoring or comma presence could render text that reparses to another model. The selected family and fixed-point cases reach each family separately but not their combinations, which is breadth beyond the focused floor of (`verif:cddl:native-serde-controls`); the trigger is a grammar fix, a change of the text layout or a failure in those cases, and the form is a seeded generator over the fixtures. Second, sustained retention of models, parsed sources and text across many productive calls puts (`dec:cddl:syntax-cleanup`) at risk: a close reservation could leak or settle twice under churn. `account_and_close` closes each resource kind once, not under sustained churn, which the design leaves to backlog stress work; the trigger is a retention defect in the account adapter or detached consumer, the form is a long-running churn target, and the Accounting design owner joins its checks.

**Verification (Independent checks)** · `verif:cddl:guide-checks` Check the CDDL design and basis trace, interface joins, grammar/event completeness, exact file ownership and focused controls under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). Check actual implementation, backing, account transitions and selected gate/release results separately. The status entry records guide and code acceptance by their actual commits; the guide alone establishes no code result or provider qualification (`rule:practice:completion-record`), (`tab:transport:implementation-gaps`).
