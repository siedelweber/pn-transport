# Native Serde for explicit CDDL values · `guide:cddl:native-serde`

**Abstract (Buildable syntax boundary)** · `abst:cddl:guide-boundary` This guide renders the native CDDL model and text Serde contract in `pn-cddl-serde` under (`spec:cddl:native-serde-design`). Syntax preserves authored structure and received bytes, while resolution, contract admission, naming and instance checking retain their own owners (`cav:cddl:syntax-not-conformance`), (`dec:cddl:publication-handoff`).

## Interface contract · `sec:cddl:guide-interface`

**Caveat (Contract state)** · `cav:cddl:guide-contract-state` The CDDL design fixes the model and grammar, native events, `CddlTextV0`, logical actions, failure distinctions and ownership (`dec:transport:component-guide-boundary`), (`dec:cddl:typed-entry-points`), (`dec:cddl:syntax-account-binding`). The declarations below freeze names, parameter roles, order and result classes. A plain model, text, decoded literal or resolver table has ordinary ownership and needs no accounting close authority solely to free memory; an actual retained external or semantic obligation keeps its original borrowed or owned closing authority. Provider qualification remains evidence under (`cav:cddl:guide-binding`).

**Signature (Consumed account core)** · `sig:cddl:guide-account-core` A serial root selects the common allowance once and obtains `&Lane<'_>` from `LaneAccount::root` or, when actual retained closing authority is needed, from `OwnedAccount::root_lane`. Nested and forked calls pass the selected lane. `Context` remains the serial substrate and setup or observation surface; `&Context` alone is not a productive receiver. `Context::into_owned` directly constructs the local shared owner before productive borrowing and has no recoverable allocation-failure result. The `pn-document` adapter maps the selected lane to the leaf port and lends the original `Stop`, reservation identity and real closing lease without another balance (`dec:execution:account-shared-borrow`), (`dec:execution:account-owned-provider`), (`dec:cddl:syntax-account-binding`). The CDDL package imports no common account; direct callers supply an admitted leaf provider (`dec:execution:accounting-package-ownership`), (`sig:cddl:syntax-account-port`).

**Signature (Syntax port)** · `sig:cddl:guide-port` `SyntaxContext` is the CBOR-independent leaf port over the selected productive receiver. Its composed binding uses `&Lane<'_>` for every productive admission and lends the original provider failure. A plain result may return from a borrowed-only lane. Reading, building, cloning, equality, rendering, literal decoding, table preparation and resolution take no external source, sink or semantic closing obligation. For their phases `begin_owned_close` and `begin_scoped_close` return `Ok(None)`, without a hold, an owner requirement or an admission, and no provider can declare an obligation for them. A separately designed route that takes one uses `ScopedClose<'a>` within the account lifetime or `Close` when settlement must outlive it; both implement `SyntaxClose` and retain only their declared prepaid real closing work. `OwnerRequired` applies only to the latter route, after the selected receiver's stop and identity preflights and before acquisition. No port callback holds an exclusive account guard across a nested call. The binding gives no `Send` or `Sync` guarantee (`sig:cddl:syntax-account-port`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-capability-identity`).

```rust
// pn_cddl_serde::accounting (private module), re-exported at crate root
pub enum NaturalOp { Add, Subtract, Compare, Multiply }
pub enum SyntaxAction { Node, ScanOctets(usize), CompareOctets(usize),
    CopyOctets(usize), ValidateOctets(usize), EncodeOctets(usize),
    Natural { op: NaturalOp, left_octets: usize, right_octets: usize },
    CheckedSlot, OwnerComparison, Observation }
pub enum SyntaxResourceKind { Resident, Nonresident }
pub enum OwnedCloseCause<F> { OwnerRequired, Stopped(F) }
pub enum SyntaxHostCause { RequestLayout, IncompatibleBacking }
pub struct SyntaxHostFailure { pub cause: SyntaxHostCause,
    pub phase: &'static str, pub requested: Option<usize> }
pub trait SyntaxContext {
    type Failure<'a>: std::fmt::Debug where Self: 'a;
    type OwnedCloseFailure<'a>: Into<OwnedCloseCause<Self::Failure<'a>>>
        + std::fmt::Debug where Self: 'a;
    type Permit<'a> where Self: 'a;
    type Reservation<'a> where Self: 'a;
    type LaneIdentity;
    type StartedFailure: From<SyntaxHostFailure> + std::fmt::Debug;
    type Close: SyntaxClose;
    type ScopedClose<'a>: SyntaxClose where Self: 'a;
    fn admit<'a>(&'a self, phase: &'static str, action: SyntaxAction,
        proposed_depth: Option<usize>) -> Result<Self::Permit<'a>, Self::Failure<'a>>;
    fn start<'a>(&'a self, permit: Self::Permit<'a>) -> Result<(), Self::Failure<'a>>;
    fn begin_owned_close<'a>(&'a self, phase: &'static str)
        -> Result<Option<Self::Close>, Self::OwnedCloseFailure<'a>>;
    fn begin_scoped_close<'a>(&'a self, phase: &'static str)
        -> Result<Option<Self::ScopedClose<'a>>, Self::Failure<'a>>;
    fn identity(&self) -> Self::LaneIdentity;
    fn matches_account(&self, identity: &Self::LaneIdentity) -> bool;
    fn matches_lane(&self, identity: &Self::LaneIdentity) -> bool;
    fn reservation_belongs_to(&self, reservation: &Self::Reservation<'_>) -> bool;
    fn reserve<'a>(&'a self, phase: &'static str, kind: SyntaxResourceKind,
        bytes: usize)
        -> Result<Self::Reservation<'a>, Self::Failure<'a>>;
    fn start_resource<'a>(&'a self, reservation: &mut Self::Reservation<'a>)
        -> Result<(), Self::Failure<'a>>;
    fn acquired<'a>(&'a self, reservation: Self::Reservation<'a>)
        -> Result<(), Self::Failure<'a>>;
    fn acquired_with_close<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::Close) -> Result<(), Self::Failure<'a>>;
    fn acquired_scoped_with_close<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::ScopedClose<'a>) -> Result<(), Self::Failure<'a>>;
    fn failed<'a>(&'a self, reservation: Self::Reservation<'a>, cause: Self::StartedFailure)
        -> Self::Failure<'a>;
    fn admit_custody<'a>(&'a self, phase: &'static str, bytes: usize)
        -> Result<Self::Reservation<'a>, Self::Failure<'a>>;
    fn accept_custody<'a>(&'a self, reservation: Self::Reservation<'a>)
        -> Result<(), Self::Failure<'a>>;
    fn accept_custody_with_close<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::Close) -> Result<(), Self::Failure<'a>>;
    fn accept_scoped_custody_with_close<'a>(&'a self, reservation: Self::Reservation<'a>,
        close: &mut Self::ScopedClose<'a>) -> Result<(), Self::Failure<'a>>;
    fn fail<'a>(&'a self, cause: Self::StartedFailure) -> Self::Failure<'a>;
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

**Argument (Port admission)** · `arg:cddl:guide-port-admission` The selected lane admits each complete coarse action before it starts; no separate W is charged for meter bookkeeping, counter width or ordinary disposal. Each octet-run `SyntaxAction` contains one logical block of at most 1,024 octets, admitted separately before its first octet; a requested empty run uses one zero-length block, while an absent run creates no action. A whole data-natural or capacity action instead admits its full quote once. `reserve` admits the full logical capacity action, and `start_resource` commits its request quantity before acquisition. `acquired` records plain backing; its close-bearing alternatives record a genuine external or semantic obligation and its original authority, and no operation of this guide calls them. `failed` accepts only a returned request-determined refusal or admitted adapter failure, never failed memory supply. The syntax code decides `RequestLayout` from the requested layout before it attempts an allocation and `IncompatibleBacking` from backing already supplied for a transfer, and passes either as `StartedFailure::from` a `SyntaxHostFailure` with its phase and, when available, its requested logical extent. `admit_custody` charges one 20-W owner action with zero request delta; acceptance transfers the input and any separately declared real obligation, while refusal leaves the input with its caller. A real close anchor holds reservation identities and prepaid obligations; plain backing has ordinary ownership. `fail` records an independent returned operational cause from a started action. Data naturals use normalized magnitude octets and cumulative counters use exact `Count` without a limb charge. A stopped account returns its retained stop without new admission (`dec:cddl:syntax-account-binding`), (`dec:execution:account-reservation-custody`), (`dec:execution:account-admission-spend`), (`dec:execution:account-host-allocation`), (`def:execution:account-primitive-blocks`).

**Argument (Common binding)** · `arg:cddl:guide-common-binding` The composed adapter converts each leaf octet length and logical capacity to exact `Count` before admission, then quotes the row selected by `SyntaxAction`: Node, CheckedSlot and OwnerComparison are 20 W; ScanOctets is 10*B(n) W; CompareOctets and CopyOctets are 20*B(n) W; ValidateOctets and EncodeOctets are 40*B(n) W; Natural carries normalized operand magnitude lengths a and b in octets and quotes 20*B(max(a,b)) for comparison, addition or subtraction, or 40*B(a)*B(b) for multiplication, using exact `Count` arithmetic; Observation is 10 W. Candidate, terminal, prepared-use and body-coordinate actions use `CheckedSlot`, and owner, presence and recipe comparisons use `OwnerComparison`. The lengths are the data operands' lengths, not the byte width of a `Count` holding those lengths. `reserve` passes one `PrimitiveCost` of 20*B(bytes) W whose `allocation_request_bytes` or `storage_reservation_bytes` is the full request, with the capacity and the `ReservationKind` that `SyntaxResourceKind` selects (`listing:execution:account-capability-types`). Its start and acquisition preserve the common reservation's original lane identity and capacity; `failed` accepts only a request-only refusal or returned admitted adapter cause, and the adapter converts a `SyntaxHostFailure` to the common `HostResourceFailure` with the same cause and phase and its extent as `Count` (`dec:execution:account-host-allocation`). `identity`, `matches_account`, `matches_lane` and `reservation_belongs_to` use the common `LaneIdentity` and reservation membership predicates, never a pointer comparison, copied balance or newly issued root. The node action that enters a syntax node passes that node's absolute semantic depth to `admit` as `proposed_depth`; the adapter converts it to `PrimitiveCost::proposed_depth`, with `None` as zero, so the depth ceiling is checked with that action's one admission and a refusal debits neither depth nor work (`dec:execution:account-admission-spend`), (`def:cddl:syntax-depth`). For the operations of this guide the adapter returns `Ok(None)` from both close queries and gives each reservation and custody transfer a `HeldQuote` whose counts are all zero. The byte counts of `enlarge` and `settle` have no mapping to a common quote, and these operations call neither; an external adapter that takes a real obligation supplies its own action trace and typed quote, carried by `ClosingLease` or `OwnedClosingLease` with its separate failure slot. This mapping includes bookkeeping in each action and creates no separate charge (`tab:execution:account-primitive-charges`), (`dec:execution:account-natural-costs`), (`dec:execution:account-capability-identity`), (`dec:execution:account-reservation-custody`), (`dec:execution:account-shared-borrow`), (`dec:cddl:syntax-account-binding`).

**Argument (Capability refusal)** · `arg:cddl:guide-owned-close-refusal` The bound receiver's retained stop wins first. A lane-bound target checks `account-lane`, a reserved transfer checks `reservation-lane`, and a route actually retaining a closing obligation beyond the account loan checks `owned-closing`; omit inapplicable checks. A mismatch returns `CddlFailure::UnsupportedCapability` with that static identifier before admission, acquisition or input consumption, without latching an account failure. `begin_owned_close` maps `OwnedCloseCause::OwnerRequired` to `owned-closing`, while `Stopped` borrows the original provider cause into `Account(F)`. The operations of this guide take no closing obligation, so none performs the `owned-closing` preflight (`def:cddl:syntax-failures`), (`dec:execution:account-capability-identity`), (`dec:execution:account-owned-closing`), (`dec:cddl:syntax-account-binding`).

**Signature (Public model)** · `sig:cddl:guide-model` The public model has private storage and no ordinary `Clone`, `PartialEq` or `Hash`. The fixed-size values of these listings, that is `NodeId`, `Gap`, `Span`, `SyntaxAction`, `SyntaxHostFailure`, `RuleOrigin` and the enums without payload, derive `Clone`, `Copy`, `Debug`, `PartialEq` and `Eq`, so that a handle borrowed from a node passes by value to `node`. Every other public type implements `Debug` as a fixed-size summary, and none with input-sized content implements `Clone`, `PartialEq` or `Hash` (`dec:cddl:model-equality`). A builder is its authoring constructor; the parser uses a private checked draft. `NodeId` is an arena coordinate, `Span` refers to original bytes and `Gap` is a rendering atom coordinate. The model, fragments and description are plain owned memory; they retain no account loan or close ticket solely for disposal. Their finite iterative disposal is included in creation (`dec:cddl:flat-syntax-model`), (`def:cddl:model-grammar-members`), (`tab:cddl:model-families`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-cleanup`).

```rust
// pn_cddl_serde::ast; re-exported at crate root; frozen
pub struct NodeId { index: usize }
pub struct Gap { index: usize }
pub struct Span { pub start: usize, pub end: usize }
pub struct Cddl { arena: Vec<Node>, rules: Vec<Rule>, comments: Vec<Comment> }
pub struct TypeFragment { arena: Vec<Node>, root: NodeId, comments: Vec<Comment> }
pub struct GroupFragment { arena: Vec<Node>, root: NodeId, comments: Vec<Comment> }
pub struct AccountedDescription { text: String }
impl AccountedDescription {
    pub fn as_str(&self) -> &str;
}
pub struct CddlBuilder<'p, P: SyntaxContext + ?Sized> { draft: Draft,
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

**Argument (Model authority)** · `arg:cddl:guide-model-authority` The source model is a depth-first postorder forest: each child precedes its parent, each node is reached once, rule order and comments retain their order, and all required repetitions are nonempty. The builder checks categories, reachability, unique ownership, grammar-valid spellings and permitted comment gaps. It renders and reparses authoring candidates to reject an alternate parse as `ModelShape`; the parser's internal finish omits that authoring reparse (`dec:cddl:arena-normal-form`), (`dec:cddl:syntax-ambiguity`), (`def:cddl:comment-anchors`). `push` returns a draft handle valid only within that draft; finishing assigns canonical postorder numbering. A caller-owned string remains with the caller until its constructor or builder operation accepts custody; refusal returns the original operand in `AuthoringInputFailure` or `BuilderInputFailure`. Accepted draft text and parsed text have ordinary ownership, with no transfer of a plain-memory close authority. Each authored lexical field is validated at its builder boundary; invalid spelling returns `ModelShape::InvalidToken`. An empty required list returns `ModelShape::EmptyList`, while an empty group choice is accepted (`def:cddl:model-grammar-members`), (`dec:cddl:serde-execution`), (`dec:cddl:syntax-storage`).

**Signature (Construction and helpers)** · `sig:cddl:guide-builder` The builder takes typed nodes. A failed `push` leaves its plain draft with the builder; failed `finish` returns no finished model. `try_clone`, `try_equal` and `describe` take the supplied provider, and exhaustion never becomes inequality. `describe` returns exactly the bytes and rendering trace of `write_document(model, CddlTextV0, lane)`, or the corresponding fragment writer, with ordinary output ownership (`dec:cddl:model-equality`). Equality and copying visit arena, rules and comments in declared order, comparing corresponding fields in event order, sequences by length before elements and lexical leaves by length then octets; equality stops at its first difference (`dec:cddl:syntax-operation-order`). The names, roles and result classes are frozen under (`dec:cddl:syntax-account-binding`), (`def:cddl:syntax-failures`).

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
    pub fn finish(self) -> Result<Cddl, CddlOperationFailure<'p, P>>;
    pub fn finish_type(self, root: NodeId)
        -> Result<TypeFragment, CddlOperationFailure<'p, P>>;
    pub fn finish_group(self, root: NodeId)
        -> Result<GroupFragment, CddlOperationFailure<'p, P>>;
}
impl Cddl {
    pub fn rules(&self) -> &[Rule];
    pub fn node(&self, id: NodeId) -> Option<&Node>;
    pub fn comments(&self) -> &[Comment];
    pub fn try_clone<'p, P: SyntaxContext + ?Sized>(&self, lane: &'p P)
        -> Result<Cddl, CddlOperationFailure<'p, P>>;
    pub fn try_equal<'p, P: SyntaxContext + ?Sized>(&self, other: &Cddl, lane: &'p P)
        -> Result<bool, CddlOperationFailure<'p, P>>;
    pub fn describe<'p, P: SyntaxContext + ?Sized>(&self, lane: &'p P)
        -> Result<AccountedDescription, CddlOperationFailure<'p, P>>;
}
impl TypeFragment {
    pub fn describe<'p, P: SyntaxContext + ?Sized>(&self, lane: &'p P)
        -> Result<AccountedDescription, CddlOperationFailure<'p, P>>;
}
impl GroupFragment {
    pub fn describe<'p, P: SyntaxContext + ?Sized>(&self, lane: &'p P)
        -> Result<AccountedDescription, CddlOperationFailure<'p, P>>;
}
```

**Argument (Borrowed model access)** · `arg:cddl:guide-model-access` `Cddl::rules`, `node` and `comments` lend storage without performing an accounted traversal. A productive consumer using those records admits each independent model access as one 20-W node/rule action on its selected lane and charges its own ordered walk; repeated logical access is repeated work even if backing is reused. Syntax operations traversing the model charge their own prescribed accesses. Descriptor extraction and resolver following keep their actions in their respective owners (`dec:cddl:syntax-charge-mapping`), (`dec:cddl:syntax-operation-order`), (`dec:constraints:descriptor-alias-ownership`), (`dec:execution:account-shared-borrow`).

**Signature (Text and source handoff)** · `sig:cddl:guide-text` `ParsedCddl` keeps a separate immutable source attachment. Borrowed reads retain the caller's source; owned reads accept custody only after the prescribed owner action. `into_model` discards the source attachment's evidentiary claim and returns the plain model; it has no fallible close solely for owned bytes. `CddlText` is a separate complete output buffer. Span access takes one 20-W checked-slot action at the typed coordinate, and line/column lookup takes a 40-W validation run per source-origin block (`dec:cddl:syntax-diagnostics`). `OwnedReadFailure::source` returns original input before custody acceptance; after acceptance the source is plain memory, disposed with the partial result. These declarations are frozen under (`def:cddl:retained-source`), (`dec:cddl:publication-handoff`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-cleanup`).

```rust
// pn_cddl_serde::format; frozen accessors and plain ownership
pub enum CddlTextStyle { CddlTextV0 }
pub struct CddlText { bytes: Vec<u8> }
pub enum Source<'s> { Borrowed(&'s [u8]), Owned(Vec<u8>) }
pub struct SourceSpans { nodes: Vec<Span>, rules: Vec<Span>, comments: Vec<Span> }
pub struct ParsedCddl<'s> { model: Cddl, source: Source<'s>, spans: SourceSpans }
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
impl CddlText {
    pub fn as_bytes(&self) -> &[u8];
}
impl<'s> ParsedCddl<'s> {
    pub fn model(&self) -> &Cddl;
    pub fn source_bytes(&self) -> &[u8];
    pub fn node_span<'p, P: SyntaxContext + ?Sized>(&self, id: NodeId, lane: &'p P)
        -> Result<Option<Span>, CddlOperationFailure<'p, P>>;
    pub fn rule_span<'p, P: SyntaxContext + ?Sized>(&self, index: usize, lane: &'p P)
        -> Result<Option<Span>, CddlOperationFailure<'p, P>>;
    pub fn comment_span<'p, P: SyntaxContext + ?Sized>(&self, index: usize, lane: &'p P)
        -> Result<Option<Span>, CddlOperationFailure<'p, P>>;
    pub fn line_column<'p, P: SyntaxContext + ?Sized>(&self, offset: usize, lane: &'p P)
        -> Result<(usize, usize), CddlOperationFailure<'p, P>>;
    pub fn into_model(self) -> Cddl;
}
```

**Signature (Typed format operations)** · `sig:cddl:guide-format` `read_document`, `write_document`, `read_type`, `write_type`, `read_group` and `write_group` are native format entries. Borrowed input is the default; `read_owned_document` transfers an owned source after custody acceptance. Their plain results may leave a borrowed-only lane, and none of them takes a closing obligation. No arbitrary user `Serialize` or `DeserializeSeed` callback enters this accounted route. The names, roles and result classes are frozen under (`dec:cddl:typed-entry-points`), (`cav:cddl:serde-callback-boundary`), (`def:cddl:syntax-failures`), (`dec:cddl:syntax-account-binding`).

```rust
// pn_cddl_serde::format; re-exported at crate root; frozen operation set
pub fn read_document<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], lane: &'p P)
    -> Result<ParsedCddl<'s>, CddlOperationFailure<'p, P>>;
pub fn read_owned_document<'p, P: SyntaxContext + ?Sized>(source: Vec<u8>, lane: &'p P)
    -> Result<ParsedCddl<'static>, OwnedReadFailure<'p, P>>;
pub fn write_document<'p, P: SyntaxContext + ?Sized>(model: &Cddl,
    style: CddlTextStyle, lane: &'p P) -> Result<CddlText, CddlOperationFailure<'p, P>>;
pub fn read_type<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], lane: &'p P)
    -> Result<TypeFragment, CddlOperationFailure<'p, P>>;
pub fn write_type<'p, P: SyntaxContext + ?Sized>(model: &TypeFragment,
    style: CddlTextStyle, lane: &'p P) -> Result<CddlText, CddlOperationFailure<'p, P>>;
pub fn read_group<'s, 'p, P: SyntaxContext + ?Sized>(source: &'s [u8], lane: &'p P)
    -> Result<GroupFragment, CddlOperationFailure<'p, P>>;
pub fn write_group<'p, P: SyntaxContext + ?Sized>(model: &GroupFragment,
    style: CddlTextStyle, lane: &'p P) -> Result<CddlText, CddlOperationFailure<'p, P>>;
```

**Signature (Failures and literals)** · `sig:cddl:guide-failure` `Account` lends the provider's original productive stop, distinct from syntax, model-shape and unsupported-literal refusals. `UnsupportedCapability` carries `account-lane`, `reservation-lane` or `owned-closing` at their applicable preflight; a stopped bound receiver takes precedence and input custody stays unchanged (`def:cddl:syntax-failures`), (`dec:execution:account-capability-identity`). A fixed failure code and source span need no allocated diagnostic. Span access is 20 W per checked slot; line/column lookup validates UTF-8 and newlines in one 40-W run per source-origin block, and a stop permits no new productive diagnostic work (`dec:cddl:syntax-diagnostics`). Exact decoding yields integer, text or byte values. An integer's minimal big-endian magnitude is empty for zero, whose negative flag is false. Decoded values and a literal target's output and workspace are plain memory without a closing obligation. Valid float syntax decodes to located `UnsupportedLiteral` (`dec:cddl:float-literal-decoding`), (`dec:cddl:syntax-account-binding`).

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
pub struct DecodedLiteral { value: DecodedValue }
pub struct LiteralTarget<'p, P: SyntaxContext + ?Sized + 'p> {
    value: Option<DecodedValue>, workspace: [Vec<u8>; 3], lane: &'p P,
}
impl DecodedLiteral {
    pub fn value(&self) -> &DecodedValue;
}
impl<'p, P: SyntaxContext + ?Sized> LiteralTarget<'p, P> {
    pub fn new(lane: &'p P) -> Result<Self, CddlOperationFailure<'p, P>>;
    pub fn value(&self) -> Option<&DecodedValue>;
}
pub fn decode_literal<'p, P: SyntaxContext + ?Sized>(literal: &Literal, span: Span, lane: &'p P)
    -> Result<DecodedLiteral, CddlOperationFailure<'p, P>>;
pub fn decode_literal_into<'p, P: SyntaxContext + ?Sized>(literal: &Literal,
    span: Span, target: &mut LiteralTarget<'p, P>, lane: &'p P)
    -> Result<(), CddlOperationFailure<'p, P>>;
```

**Signature (Operation and closing causes)** · `sig:cddl:guide-operation-failure` `CddlOperationCause::Productive` retains a syntax failure or the original borrowed provider failure. `Closing` marks an actual real-close or real-close enlargement refusal without manufacturing a productive cause; it, the closing accessors and the retained owners are the contract of a separately declared route with a real obligation, and no operation of this guide returns them filled; ordinary logical storage-growth refusal is productive. The retained owner holds the closing failure; `closing_failure` borrows the owned route's cause and `scoped_closing_failure` borrows the borrowed route's cause. The accessor of the retaining route is `Some` for `Closing` and also when a productive failure precedes a failed real close. No conversion or equality between productive and closing provider failure types is required. Plain partial memory is disposed iteratively without a close error; `OwnedReadFailure` returns original input before custody. These declarations freeze (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-cleanup`), (`sig:execution:account-retained-return-interface`).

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
    cause: CddlOperationCause<'p, P>,
    unclosed: Option<UnclosedSyntax<P>>,
    scoped_unclosed: Option<ScopedUnclosedSyntax<'p, P>>,
}
pub enum CddlOperationCause<'p, P: SyntaxContext + ?Sized + 'p> {
    Productive(CddlFailure<P::Failure<'p>>), Closing,
}
pub struct UnclosedSyntax<P: SyntaxContext + ?Sized> {
    state: PartialState,
    close: P::Close,
}
pub struct ScopedUnclosedSyntax<'p, P: SyntaxContext + ?Sized + 'p> {
    state: PartialState,
    close: P::ScopedClose<'p>,
}
impl<'p, P: SyntaxContext + ?Sized> CddlOperationFailure<'p, P> {
    pub fn cause(&self) -> &CddlOperationCause<'p, P>;
    pub fn closing_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn scoped_closing_failure(&self)
        -> Option<&<P::ScopedClose<'p> as SyntaxClose>::Failure>;
    pub fn into_parts(self) -> (CddlOperationCause<'p, P>,
        Option<UnclosedSyntax<P>>, Option<ScopedUnclosedSyntax<'p, P>>);
}
impl<P: SyntaxContext + ?Sized> UnclosedSyntax<P> {
    pub fn close_failure(&self) -> Option<&<P::Close as SyntaxClose>::Failure>;
    pub fn retry_close(self) -> Result<(), Self>;
}
impl<'p, P: SyntaxContext + ?Sized> ScopedUnclosedSyntax<'p, P> {
    pub fn scoped_closing_failure(&self)
        -> Option<&<P::ScopedClose<'p> as SyntaxClose>::Failure>;
    pub fn retry_close(self) -> Result<(), Self>;
}
```

**Argument (Failure and ownership)** · `arg:cddl:guide-failure-ownership` Failed read, write, builder finish and literal decode expose no finished model or publication text. Plain partial drafts and buffers are disposed by their creation actions' included finite disposal. Borrowed source stays caller-owned and byte-identical; owned source remains with the caller until custody acceptance. A genuine transferred obligation retains its original authority on failure. Exhaustion, `ActionEnded`, adapter violation, cancellation, request-determined `HostResourceFailure` and returned adapter failure keep their distinct productive causes; failed memory supply has no returned outcome or cleanup contract (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-reservation-custody`), (`inv:execution:deployment-remains-supplied-by-the-consumer`).

**Argument (Failed-close ownership)** · `arg:cddl:guide-failed-close-carrier` On a separately declared route with a real obligation, a failed real close or enlargement of its prepaid closing trace returns the actual resource and closing authority. If it is the first refusal, `cause` is `Closing`; if a productive cause came first, `cause` stays `Productive` and the closing accessor exposes the later failure. `retry_close` uses only the original admitted permit and checkpoint, returns the same owner on failed or pending settlement, and grants no physical retry. A scoped obligation stays within its caller's account lifetime. Plain memory contributes no synthetic close cause; an owned input refused before custody stays with its caller (`dec:cddl:syntax-account-binding`), (`dec:execution:account-release-signals`), (`dec:cddl:syntax-cleanup`).

**Signature (Resolver table and lookup)** · `sig:cddl:guide-resolver-lookup` `RuleTable` owns its entry and coordinate sequences and borrows its model for the table lifetime, with the exact source attachment when that model was parsed. `build` takes a `ParsedCddl`, so its table has a source; `build_model` takes a model that has none, such as an authored one, and prepares the same entries by the same trace. Source presence is therefore an operand of the table's later support boundary. Its plain sequences carry no provider type or close ticket. A separately transferred real custody obligation retains its original closing authority in the composition operation carrier; it does not make ordinary table memory a real obligation. Each fresh build visits contract rules in model order, searching formed contract entries, then prepares all compiled prelude entries in unsigned UTF-8 order, including shadowed and unused entries. `lookup` pays the singleton self-support boundary, then searches distinct contract names by first occurrence followed by the prelude. `ResolvedRule` lends interleaved contract coordinates through a charged cursor or the checked immutable prelude definition. Table preparation takes no closing obligation, and its refusal disposes plain partial storage. The model and any source owner must outlive the table, and the parsed owner must outlive any `ResolvedSyntax` or derived `Schema` retaining it; no source is copied into the table. These declarations freeze (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-cleanup`), (`dec:cddl:resolved-syntax-custody`), (`dec:execution:account-logical-lookup`), (`dec:execution:account-logical-reuse`), (`dec:constraints:descriptor-alias-ownership`).

```rust
// pn_cddl_serde::resolve; re-exported at crate root; frozen names and result classes
pub struct RuleTable<'m, 's: 'm> {
    model: &'m Cddl, source: Option<&'m Source<'s>>,
    source_start: usize, source_extent: usize, recipe: TableRecipe,
    logical_extent: usize, entries: Vec<RuleEntry<'m>>,
    rule_coordinates: Vec<RuleCoordinate>,
}
pub enum TableRecipe { ContractThenStandardPreludeV0 }
pub struct RuleEntry<'m> { name: &'m str, origin: RuleOrigin,
    first_coordinate: Option<usize>, last_coordinate: Option<usize>, rule_count: usize }
pub enum RuleOrigin { Contract, Prelude { descriptor: usize } }
pub struct RuleCoordinate { rule_index: usize, next: Option<usize> }
pub struct ResolvedRule<'t, 'm> {
    entry: &'t RuleEntry<'m>, coordinates: &'t [RuleCoordinate],
}
pub struct RuleCoordinates<'t> {
    coordinates: &'t [RuleCoordinate], next: Option<usize>,
}
impl<'t, 'm> ResolvedRule<'t, 'm> {
    pub fn name(&self) -> &str;
    pub fn contract_rules(&self) -> RuleCoordinates<'t>;
    pub fn prelude_definition<'p, P: SyntaxContext + ?Sized>(&self, lane: &'p P)
        -> Result<Option<&'static CompiledPreludeDefinition>, CddlOperationFailure<'p, P>>;
}
impl<'t> RuleCoordinates<'t> {
    pub fn next<'p, P: SyntaxContext + ?Sized>(&mut self, lane: &'p P)
        -> Result<Option<usize>, CddlOperationFailure<'p, P>>;
}
impl<'m, 's: 'm> RuleTable<'m, 's> {
    pub fn build<'p, P: SyntaxContext + ?Sized>(parsed: &'m ParsedCddl<'s>, lane: &'p P)
        -> Result<Self, CddlOperationFailure<'p, P>>;
    pub fn build_model<'p, P: SyntaxContext + ?Sized>(model: &'m Cddl, lane: &'p P)
        -> Result<Self, CddlOperationFailure<'p, P>>;
    pub fn lookup<'p, P: SyntaxContext + ?Sized>(&self, name: &Name, lane: &'p P)
        -> Result<Option<ResolvedRule<'_, 'm>>, CddlOperationFailure<'p, P>>;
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

**Argument (Rule coordinates)** · `arg:cddl:guide-rule-coordinates` A distinct contract name has one 128-logical-byte entry borrowing its name from the model. Its rule coordinates occupy a separate 128-logical-byte sequence linked in model order, so interleaved rules never appear as one false contiguous slice. Each contract rule takes one 20-W rule action for binding and fixed record installation, then the formed-entry lookup; an append admits any required capacity first. Included control updates the preceding link and entry count, with no separate record write or counter-arithmetic charge. A prelude entry takes one 20-W rule action including compiled-descriptor access, four field installations and advancement, plus any required capacity acquisition; it does not traverse its definition body. `contract_rules` lends a cursor; each `next` is one independent 20-W model access including presence and checked coordinate, whether it yields an index or ends the cursor. `prelude_definition` is one independent 20-W access lending the static definition when present. Following a definition uses its own iterative traversal (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-storage`), (`dec:cddl:syntax-charge-mapping`), (`tab:execution:account-primitive-charges`).

**Signature (Resolved views)** · `sig:cddl:guide-resolved-views` `ResolvedSyntax` owns its plain prepared table and borrows `ParsedCddl`, including that owner's exact source attachment, without retaining its provider type. `Schema` consumes the resolved handle as a derived view and retains the same model and source lifetime bounds. `resolve` explicitly prepares names and checks references after syntax reading; it returns `ResolutionFailure` with separate duplicate-definition, generic-arity, unresolved-reference and operation causes and a plain partial table. `resolve` keeps the present judgments: a generic parameter hides a rule of that name within its rule; a name is sought among contract rules and then in the prelude; an undefined `$` or `$$` name is the empty choice and not a refusal; a plain definition of a name that contract rules already define refuses only when its body differs from the body formed so far; an augmentation extends that body or, when no contract rule has formed one, the prelude's; a reference sees the parameters of the plain definition or prelude rule from which the body of the rule's name starts, and none when an augmentation starts it; a generic used with another number of arguments refuses (`impl:cddl:resolved-schema-integration`), (`dec:cddl:syntax-lookup`). A separate actual obligation, when present at the composition boundary, retains its original closing authority in that boundary's operation carrier. `write_schema` writes separate text through the native writer. The final crate root exports these derived names; the recursive text-to-draft path lives under `legacy_schema` with its `SchemaBuilder`, `SchemaLimits`, `parse_schema` and writer until its reachable helpers are converted. `pn-document` intake moves the resolved handle's table and any separately retained actual custody authority into its theory while borrowing the caller's parsed model and source, whose owner outlives that theory. This transfers neither source bytes nor an implicit model clone. These names and ownership relations freeze (`impl:cddl:resolved-schema-integration`), (`dec:cddl:resolved-syntax-custody`), (`dec:cddl:typed-document-interface`), (`dec:cddl:publication-handoff`), (`dec:cddl:syntax-account-binding`).

```rust
// pn_cddl_serde::{resolve,schema,publication}; explicit derived route
pub struct ResolvedSyntax<'m, 's: 'm> {
    parsed: &'m ParsedCddl<'s>, table: RuleTable<'m, 's>,
}
pub struct Schema<'m, 's: 'm> {
    resolved: ResolvedSyntax<'m, 's>,
}
pub enum ResolutionKind<'m> { DuplicateDefinition { name: &'m str, span: Span },
    GenericArity { name: &'m str, span: Span },
    UnresolvedReference { name: &'m str, span: Span } }
pub enum ResolutionCause<'m, 'p, P: SyntaxContext + ?Sized + 'p> {
    Contract(ResolutionKind<'m>), Operation(CddlOperationFailure<'p, P>),
}
pub struct ResolutionFailure<'m, 's: 'm, 'p, P: SyntaxContext + ?Sized + 'p> {
    cause: ResolutionCause<'m, 'p, P>,
    partial: Option<RuleTable<'m, 's>>,
}
impl<'m, 's: 'm, 'p, P: SyntaxContext + ?Sized> ResolutionFailure<'m, 's, 'p, P> {
    pub fn cause(&self) -> &ResolutionCause<'m, 'p, P>;
    pub fn partial(&self) -> Option<&RuleTable<'m, 's>>;
}
impl<'m, 's: 'm> ResolvedSyntax<'m, 's> {
    pub fn parsed(&self) -> &ParsedCddl<'s>;
    pub fn rules(&self) -> &RuleTable<'m, 's>;
}
impl<'m, 's: 'm> Schema<'m, 's> {
    pub fn from_resolved(resolved: ResolvedSyntax<'m, 's>) -> Self;
    pub fn resolved(&self) -> &ResolvedSyntax<'m, 's>;
}
pub fn resolve<'m, 's, 'p, P: SyntaxContext + ?Sized>(
    parsed: &'m ParsedCddl<'s>, lane: &'p P)
    -> Result<ResolvedSyntax<'m, 's>, ResolutionFailure<'m, 's, 'p, P>>
    where 's: 'm;
pub fn write_schema<'p, P: SyntaxContext + ?Sized>(
    schema: &Schema<'_, '_>, style: CddlTextStyle, lane: &'p P)
    -> Result<CddlText, CddlOperationFailure<'p, P>>;
```

**Signature (Serde events)** · `sig:cddl:guide-serde-events` The manual `serde_core::Serialize` implementations for the model and fragments and context-bearing `DeserializeSeed` implementations use exactly (`tab:cddl:serde-event-layout`) and (`tab:cddl:serde-node-records`): `Cddl` has `arena, rules, comments`; fragments have `arena, root, comments`; `Node` is the six-category enum; `NodeId` and `Gap` are canonical unsigned decimal strings. The backend rejects duplicate, unknown and missing fields, wrong variants and wrong root category; `deserialize_any` and `deserialize_ignored_any` do not forgive them. Both sides report `is_human_readable = true`. The backend is private, so no public arbitrary Serde entry is promised (`def:cddl:serde-events`), (`dec:cddl:native-format-boundary`).

## Behavior and implementation · `sec:cddl:guide-recipe`

**Procedure (Syntax owner)** · `alg:cddl:guide-syntax-recipe` `packages/cddl-serde/src/ast.rs` owns the flat postorder records above; `lex.rs` validates UTF-8 and exact leaf spellings without numeric narrowing; `parse.rs` uses explicit continuation frames and ordered grammar alternatives from RFC 8610 Appendix B. It appends each node after children, records original spans, validates end of input and does not resolve names. `comments.rs` stores exact bodies after `;` at grammar-admitted atom gaps. The parser neither relocates directives nor splits their arguments (`dec:cddl:syntax-language-extent`), (`alg:cddl:iterative-syntax`), (`dec:cddl:directive-preservation`).

**Procedure (Render and Serde)** · `alg:cddl:guide-format-recipe` In `print.rs`, traverse postorder handles with explicit frames, emit atoms and anchored comments under (`tab:cddl:text-layout`), and buffer one complete `CddlTextV0` output. `format/ser.rs` collects audited fixed-depth Serde events into a checked flat draft before that renderer; `format/de.rs` parses one flat draft and exposes it through strict visitors to the model seed. `format.rs` owns typed entry points. No recursive handle expansion, generic value intermediate, schema inference or second parser is introduced (`dec:cddl:serde-execution`), (`dec:cddl:text-style`).

**Procedure (Derived views)** · `alg:cddl:guide-derived-recipe` In `resolve.rs`, `schema.rs` and `publication.rs`, use arena access and iterative continuations while retaining explicit resolver refusals and exact source loans. The table constructor prepares contract rules in model order, searching entries already formed, then every compiled prelude descriptor in unsigned UTF-8 order. Each prelude entry takes one 20-W rule action and any separate capacity acquisition. A supplied immutable table's `lookup` pays its self-support boundary before the ordered name search; physical caching selects no charge. `resolve` then forms each name's body from retained syntax coordinates in one resolution-child sequence, copying no body, and checks references with one explicit walk; its own table is workspace of that preparation, so only a later independent `lookup` pays the support boundary. `print.rs` supplies the projection that compares repeated plain definitions; it is neither model equality nor document identity. Alias following, cycle detection and singleton restrictions belong to descriptor preparation (`dec:constraints:descriptor-alias-ownership`). A syntax read alone does not resolve or name a contract. `accounting.rs` owns the leaf port; `packages/document/src/cddl_account.rs` binds it to the selected common lane and passes actual closing authority only for real obligations (`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-account-binding`), (`dec:execution:account-logical-reuse`), (`dec:execution:accounting-package-ownership`).

**Argument (Accounting and disposal)** · `arg:cddl:guide-accounting-proof` Each prescribed node, data block, data-natural operation and capacity request uses the exact coarse charge in (`tab:execution:account-primitive-charges`), with the action and block boundary fixed before admission. The full charge commits on admission; a refused admission debits nothing. Counter arithmetic, identity checks and bookkeeping are included, and cursor backtracking keeps earlier charges and the first serial refusal. A request-only host-interface refusal, returned adapter failure, cancellation, `ActionEnded` or adapter-contract violation retains its own cause under (`dec:execution:account-started-failure`); failed memory supply has no library outcome (`inv:execution:deployment-remains-supplied-by-the-consumer`). Syntax operations are serial with no forks or logical suspensions; token and model actions are finite functions of checked spans and coordinates (`dec:cddl:syntax-operation-order`), (`dec:cddl:syntax-charge-mapping`), (`tab:execution:account-finite-families`). Depth is semantic: a body root is one, each ownership edge adds one and siblings do not add. Plain memory disposal is included in creation. Only a genuine external or semantic close has a declared prepaid finite trace; it retains its original owner and checkpoint (`def:cddl:syntax-depth`), (`dec:cddl:syntax-cleanup`), (`dec:execution:account-cleanup-reservation`).

**Argument (Allowance refusal)** · `arg:cddl:guide-allowance-refusal` Exhaustion occurs when the next prescribed admission cannot fit a bounded allowance; reaching its ceiling exactly is not exhaustion, and a syntax operation that needs no further primitive completes. After a refusal, no new productive syntax work or resolver call starts under the refusing account in any lane or operation sharing it. Only closing actions admitted under that account before the refusal and the statement of its exhaustion outcome remain; work under another allowance keeps its own prescribed trace and outcome. The failed admission starts no action, while already committed charges remain committed (`rule:execution:no-calls-after-exhaustion`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`).

**Procedure (Logical storage rendering)** · `alg:cddl:guide-storage-trace` In `ast.rs`, `parse.rs`, `print.rs`, `comments.rs` and `resolve.rs`, keep arena nodes, rules, comments, child handles, resolver entries and coordinates, and continuation frames in separate logical resident sequences. Each record occupies an abstract 128-byte capacity slot; concrete records need a safe representation, while variable text has its own logical sequence. All variable child handles of one arena, those of rule lists and of nested child lists alike, occupy one logical sequence in installation order, in which a range identifies each node's handles; the lists in the node records request no logical capacity of their own. A reached node's record capacity precedes its child-handle capacity, and attaching the handles belongs to the node's builder action. When an ordered alternative is rewound, each sequence returns to the length it had at that alternative's start and keeps its admitted capacity; the abandoned records cause no further move or request. A sequence starts empty, requests four slots on first insertion and doubles before insertion beyond capacity. Acquiring c logical bytes costs 20*B(c) W and starts the full c-byte allocation request; a replacement moves its occupied span of 128*n bytes as one 20*B(128*n)-W copy run when n is nonzero. Its old plain backing needs no release charge or hold. Backed text, copied source and output acquire 1,024-byte logical pages at 20 W per page from content origin; a borrowed source acquires none. Owned-source custody takes one 20-W owner action with zero request delta. Literal integer conversion acquires three workspace buffers, each of capacity 1024*ceil((L+1)/1024) for raw spelling length L, before its digit blocks. These capacities and charges come from (`dec:cddl:syntax-storage`), (`alg:cddl:literal-actions`), (`dec:execution:account-logical-quantities`), (`dec:execution:account-reservation-custody`).

**Table (Syntax action expansion)** · `tab:cddl:guide-primitive-expansion` Each action commits its complete charge at admission, before touching the first logical operand. B(n)=max(1,ceil(n/1024)) for a prescribed run or capacity, with no action for an absent run; a requested empty run costs one block. Data-natural actions and whole capacity requests admit their full quote once. The prices and block rule are (`tab:execution:account-primitive-charges`), (`def:execution:account-primitive-blocks`); action order is (`dec:cddl:syntax-operation-order`), (`dec:cddl:syntax-charge-mapping`), (`alg:cddl:literal-actions`), (`dec:cddl:syntax-lookup`).

|Action|Primitive sequence and refusal boundary|
|------|---------------------------------------|
|Source and token inspection|For each token attempted, admit its 20-W recognition action, then scan a nonempty ignored prefix at 10 W per block from that run's origin, then validate UTF-8 and the spelling of the attempted raw token span in 40-W blocks from its origin, each block admitted before the octets it inspects. An absent prefix has no scan. End of input takes its recognition action and the scan of any nonempty ignored prefix before it, and no validation. A failed token keeps the full charge of every block it reached, and a token attempted again after an ordered alternative rewinds takes all of these actions afresh. Fixed token predicates and cursor arithmetic belong to the token's own 20-W recognition action, which is separate from these block runs.|
|Grammar, model and Serde|Each token recognition, syntax production node, builder-record installation and independent model or Serde event access takes one 20-W node/rule action; trying an alternative or continuing a repetition is control within those actions and takes none of its own. Fixed fields, depth transition, cursor control and exit are included. A separate grammar child or rendering event has its own occurrence. Visit Serde fields and variants in (`tab:cddl:serde-event-layout`) and (`tab:cddl:serde-node-records`) order.|
|Equality and clone|Compare a data-natural length with one 20*B(max(a,b))-W whole comparison using normalized octet lengths a and b. When lengths match, compare corresponding UTF-8 or model octets in 20-W blocks from that comparison's origin; an early difference keeps its admitted block. A distinct clone or move run costs 20 W per block.|
|Rendering|Encode the entire produced text in one 40-W-per-block run from output origin, plus the independently prescribed node and comment actions. The whole produced text is one logical output write, whatever its buffer appends; these operations buffer it as `CddlText` and dispatch no external sink, so no delivery action is added.|
|Record capacity|First insertion acquires 512 logical bytes for 20 W. Growth from c to 2c slots acquires 2c*128 bytes for 20*B(2c*128) W, then moves the occupied n*128-byte span as one 20*B(n*128)-W run when n is nonzero. Old plain storage is disposed without a release charge. All child handles of one arena share one such sequence, and a rewound alternative restores each sequence's length but keeps its capacity.|
|Text and source capacity|Each backed 1,024-byte output or source page takes one 20-W capacity action before its first octet; borrowed source acquires none. Owned-source custody takes one 20-W owner action and zero allocation-request delta.|
|Resolver search|For each contract rule admit one 20-W rule action, then search formed contract names: one 20-W candidate before each equality, a 20-W terminal check on a miss, data-natural UTF-8 length comparison and 20-W matching-octet blocks from name origin. Lookup searches contract entries by first occurrence, then compiled prelude entries in unsigned UTF-8 order.|
|One prelude entry|One 20-W rule action includes descriptor access, the four borrowed record fields and advancement; required 128-byte sequence growth is separate. Its body is not traversed at preparation. Every shadowed or unused entry takes the same rule action.|
|Body formation in `resolve`|After fresh table preparation, and without a prepared-use boundary for internal access, visit contract rules in model order: one 20-W rule action, the resolver search for the name, then one 20-W slot action for each appended body coordinate, any capacity first. A rule that forms or extends a body appends one coordinate for its whole right side, and the first augmentation of a prelude name appends the prelude body's coordinate before its own. A plain definition of a name that already has a body renders that body first and the incoming one second through the accounted writer, compares their complete lengths as data naturals and, when these are equal, their octets in 20-W blocks; equality leaves the body in place. That rendering omits comments, writes `, ` between group entries and no trailing comma, and otherwise keeps the native layout and exact spelling. No equality shortcut removes either rendering.|
|Reference check in `resolve`|Then visit distinct contract names in table order, one 20-W rule action each, and walk the name's body depth first in grammar field order: 20 W for each Type, Type1, Type2, Group, GroupChoice or GroupEntry node, with one 128-byte-slot continuation sequence shared by the walk. Field tests, member-key records and body dispatch add no node; control names, barewords and literal keys are no references. A reference visits its generic arguments in source order, then searches the parameter names in scope in declaration order, and on a miss the prepared table's names, each by the resolver search with its terminal check, and compares the parameter and argument counts by one whole data-natural comparison. It never walks the definition it finds.|
|Prepared table use|First admit one 20-W prepared-use action including entry, checked access and exit, then one 20-W singleton candidate. Compare model owners at 20 W, source presence at 20 W and, when present, source owners at 20 W and start and extent as separate whole data-natural comparisons. Compare recipe at 20 W last. Successful support use precedes the separate name search.|
|Integer literal|Admit category 20 W, then validate the entire raw spelling, with its sign or radix prefix, in forward 40-W blocks from its first octet. For spelling length L acquire current, product and sum buffers in that order, each of capacity 1024*ceil((L+1)/1024) at 20*B(capacity) W. Group d digits into a leading block of ((d-1) mod 1024)+1 and successive 1,024-digit blocks. Per digit block admit one whole 40*B(a)*B(b)-W multiplication of normalized current magnitude by its compiled radix power, form the block value within that action, then admit one whole 20*B(max(product,value))-W addition; rotate the three roles without a copy. For nonzero result acquire output pages at 20 W each and copy magnitude forward at 20 W per block. Zero has empty magnitude and no output page or copy.|
|Text and byte literal|The raw spelling includes both quotes and any `h` or `b64` qualifier, and validation and decoding both take their blocks from its first octet. After the same 20-W category action and 40-W-per-block validation, decode forward at 40 W per block. Carry an incomplete escape or encoding group across a block boundary; the pass handles unqualified, hexadecimal and base64 bytes and exact text escapes without another scan or output-write charge. Acquire each logical output page at 20 W before its first emitted octet. A prescribed empty decode run takes one block.|
|Plain disposal and real close|Dispose ordinary buffers, model and table sequences iteratively under their creating actions with no further W, hold or fallible close. No operation in this table takes a closing obligation. A separately declared external or semantic obligation follows only its own admitted close trace at its recorded checkpoint, retaining its owner and separate closing cause on failure.|

**Argument (Action occurrence map)** · `arg:cddl:guide-primitive-occurrences` The table expands serial parse, render, Serde, equality, clone, builder validation, exact literal decoding and resolver actions. A fused implementation preserves the prescribed admissions and first-refusal boundaries, including failed grammar prefixes and authoring render/reparse/compare; included local work does not acquire another action. Integer radices ten, sixteen and two use compiled powers of 426, 513 and 129 octets respectively, with no power-computation action. The first, possibly short, digit block multiplies zero by the full power. Each block value is formed from its digits inside its multiplication action and normalized before the subsequent addition quote; there is no per-digit tariff. Text escapes and byte encodings use their declared validation and decode passes. All these traces are serial with no fork or suspension (`alg:cddl:literal-actions`), (`dec:cddl:syntax-charge-mapping`), (`dec:cddl:syntax-operation-order`), (`dec:execution:account-operation-traces`).

**Argument (Literal delegation)** · `arg:cddl:guide-literal-delegation` `decode_literal` and `decode_literal_into` use the same syntax-owned action trace; the target retains its bound lane. `decode_literal_into` returns that lane's retained stop first and then compares the supplied lane with it, refusing a substituted lane as `account-lane` (`dec:execution:account-capability-identity`). `LiteralTarget::new` binds the lane and starts empty output and workspace roles; it admits no action and requests no capacity, and its `Result` returns only an already retained stop or a capability mismatch, without a new latch. Each `decode_literal_into` takes the same category, validation, workspace and result actions as `decode_literal`, with no constructor charge and no discount for a reused target (`alg:cddl:literal-actions`). Descriptor preparation invokes that trace on its selected lane for each extracted literal, then charges its own decoded-value validation and alias traversal. It adds no second token scan for the same decoding occurrence (`dec:cddl:literal-spelling`), (`alg:constraints:descriptor-charge-blocks`), (`dec:constraints:descriptor-alias-ownership`).

**Example (Fixed action charges)** · `ex:cddl:guide-charge-vectors` A first prelude rule on an empty sequence costs 20 W rule action plus 20*B(512)=20 W for four 128-byte slots, or 40 W before name comparison. Moving four occupied 128-byte records as one CDDL replacement run costs 20*B(512)=20 W; its eight-slot replacement capacity costs 20*B(1024)=20 W, with no release debit. Self-support use with source and start/extent magnitudes of at most 1,024 octets costs 20 W prepared use + 20 W candidate + six 20-W comparisons = 160 W; without source it costs 20 + 20 + three 20-W comparisons = 100 W, before name search. Integer decoding alone costs 180 W for `0` and 220 W each for `24`, `256` and decimal 2^64: category 20 + validation 40 + three workspace capacities 60 + multiplication 40 + addition 20, with output capacity 20 and copy 20 only for nonzero magnitude. A 1,025-digit integer beginning and ending with `1` and containing 1,023 zeros has two digit blocks: category 20 + validation 80 + three 2,048-byte workspace capacities 120 + two blocks of multiplication and addition at 120 + output capacity 20 + copy 20 = 380 W in radix ten, sixteen or two. The byte literal `h'00'` has five raw octets and one output octet and costs category 20 + validation 40 + decoding 40 + output capacity 20 = 120 W. A one-block token without an ignored prefix costs recognition 20 + validation 40 = 60 W per attempt, so two ordered attempts cost 120 W, before grammar and model actions. Five child handles in one arena cost initial capacity 20 + replacement capacity 20 + move 20*B(512)=20, or 60 W, however they are distributed among nodes. Checking a one-octet reference without parameters that hits the table's first entry with matching arity costs empty-parameter terminal 20 + candidate 20 + length 20 + octets 20 + arity 20 = 100 W, after its syntax node and without table preparation; an independent `lookup` with a source pays its 160-W support boundary before its name search. These local vectors exclude preceding parse and caller validation (`verif:cddl:syntax-action-accounts`), (`tab:execution:account-primitive-charges`), (`alg:cddl:literal-actions`), (`dec:cddl:syntax-charge-mapping`), (`dec:cddl:syntax-storage`), (`dec:cddl:syntax-lookup`).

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
|`accounting.rs`, adapter|(`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`): one-short refuses the next prescribed admission without debiting it; exact ceiling completes if no further action is needed. The refusing account admits no later productive action in any of its lanes; plain disposal and earlier admitted real closing remain.|
|`resolve.rs`, `schema.rs`, `publication.rs`|(`cav:cddl:syntax-not-conformance`): syntax success cannot assert resolution or contract admission; unresolved-name neighbour reaches the existing resolver refusal.|
|`resolve.rs`, table owners|(`dec:cddl:syntax-lookup`), (`dec:cddl:syntax-cleanup`): prepare every compiled prelude descriptor including shadowed and unused names; compare the 40-W first entry, 20-W four-record move and 160/100-W prepared-use boundaries, then dispose plain sequences after lookup loans end.|

**Table (Path to case selection)** · `tab:cddl:guide-cases` Package tests use literal expected bytes from `pn_transport_test_fixtures::text::cddl_cases` for source and spelling cases, with owner-local cases for arena edges, event refusals and account transitions. A recorder reads the real provider's action trace and logical capacity requests; it does not qualify a standalone provider by itself (`def:testing:shared-vector`), (`dec:testing:design-text-provider`), (`verif:cddl:syntax-action-accounts`).

|Case and vector ID|Path and expected observation|
|------------------|-----------------------------|
|`syntax_families`, owner-local corpus table|Each rule, Type2, occurrence, key/cut, generic, empty group and comment family survives model/text/model equality; output follows `CddlTextV0`.|
|`fixed_point_and_controls`, owner-local source table|For each accepted source row, writing the parsed model gives N and reading and writing N gives exactly N; an unknown control and an unresolved name parse without semantic evaluation, and their explicit resolution reaches the resolver's own refusal.|
|`descriptor_literals`, owner-local source table|An authored `.pn` control literal and an alias rule retain ordered literal spelling and node spans; `lookup` of the alias name returns a rule whose rule list holds the alias rule's index, whose `rule_span` is the authored rule's span, and a name that neither the contract nor the standard prelude defines returns `None`; an escaped text literal and a hexadecimal byte literal decode to their exact values; writing the parsed contract creates separate text and leaves the retained source unchanged.|
|`deep_iteration`, owner-local generated draft|Deep syntax completes on a deliberately small stack under sufficient bounded and unbounded providers through read, write, Serde, `try_equal`, `try_clone`, `describe`, ordinary drop and a partial-construction failure.|
|`source_and_layout`, `cddl-source-crlf-v0`|Input `; @pn-version 1 0 0\r\nr=0x18\r\n` retains those exact bytes; normalized output is `; @pn-version 1 0 0\nr = 0x18\n`, separate from the source.|
|`literal_values`, `cddl-wide-literals-v0`|Input `r=18446744073709551616\n` yields normalized `r = 18446744073709551616\n` and exact magnitude `01 00 00 00 00 00 00 00 00`; decimal `0`, `24` and `256` yield empty, `18` and `01 00` magnitudes, with a false negative flag for zero. Decoding alone costs 180, 220, 220 and 220 W respectively; owner-local neighbours cover escapes, hexadecimal, binary, byte strings and wide occurrence bounds.|
|`float_literal`, owner-local source case|Input `r=1.5\n` parses and writes `r = 1.5\n`; decoding returns `CddlOperationFailure` with `Productive(CddlFailure::UnsupportedLiteral)` at original span 2–5, while an adjacent integer decodes exactly (`dec:cddl:float-literal-decoding`).|
|`bad_events`, owner-local event records|Unknown, duplicate and missing fields, wrong variant and root category refuse; valid neighbour succeeds.|
|`shape_and_syntax`, owner-local drafts and source|Invalid token, trailing bytes, bad edge category, duplicate edge, cycle, unreachable node, bad anchor, empty required list and authored ambiguity refuse at their respective boundaries, while an empty group choice is accepted.|
|`account_and_close`, owner-local provider controls|Default, zero, exact-ceiling, one-short and unbounded selections; one-short refuses its next action with no debit and prevents later productive action under that account, while an exact ceiling completes when no further action is needed. RequestLayout, IncompatibleBacking and admitted adapter failures stay distinct; for every phase of this guide's operations both close queries return `None`, no owned preflight or close quote is requested and acquisition completes through `acquired`. `ActionEnded` keeps its identity and bound, a repeated call after it advances nothing, and partial plain storage is disposed without a release admission.|
|`resolver_table_owners`, owner-local source and provider controls|Borrowed serial and child lanes prepare and dispose plain tables; retained tables survive the productive call while their parsed model and source owner remains alive. Fresh preparation includes shadowed and unused prelude entries; an explicitly supplied table pays 160 W when `build` prepared it from a parsed model or 100 W when `build_model` prepared it from an authored one, before name search.|
|`resolution_trace`, owner-local source and account controls|A one-octet reference without parameters that hits the first entry costs 100 W after its node, with no support boundary inside `resolve`. Two equal plain definitions of one name, also when they differ only in comments or optional commas, resolve after two renderings; `a = int`, `a /= tstr`, `a = int` refuses as `DuplicateDefinition`. The first augmentation of a prelude name keeps the prelude's alternatives first, a reference in an augmentation sees the first definition's parameters, and recursive references end.|
|`action_suffixes`, owner-local account controls|Compare a first prelude rule plus capacity at 40 W, a four-record move at 20 W, an eight-record capacity at 20 W and prepared self-support at 160/100 W. Check a one-block token without an ignored prefix at 60 W for one attempt and 120 W for two ordered attempts, and five child handles at 60 W for one node and for several. Rewind an alternative and require that the next insertions within the kept capacity request nothing. Vary physical record layout and append partition without changing charges.|
|`literal_blocks`, owner-local account controls|Check `0` at 180 W, `24`, `256` and 2^64 at 220 W each and `h'00'` at 120 W; `LiteralTarget::new` admits and requests nothing, and a fresh and a reused target take the same trace. In radix ten, sixteen and two, a 1,025-digit value of one, 1,023 zeros and one takes 380 W with two digit blocks and three 2,048-byte workspace roles; its magnitude lengths are 426, 513 and 129 octets respectively, each ending in 127 zero octets and `01`. Refuse each action in turn without a debit for the refused action.|
|`closing_causes`, owner-local type control|A provider with deliberately distinct productive, borrowed-closing and owned-closing cause types satisfies the port, and `closing_failure` and `scoped_closing_failure` each have their own route's type, without a conversion. An executable control of a real close belongs to an admitted operation that takes such an obligation.|
|`detached_provider`, detached consumer control|An admitted caller-owned provider reads, writes, refuses and disposes retained plain model/text after the call; its selected graph has no CBOR or execution package edge.|

**Procedure (Verification selections)** · `alg:cddl:guide-verification` From repository root use `ci/check.sh` steps `lint-cddl-notation`, `test-document-declarations`, `test-document-declarations-release`, `test-envelope-declarations` and `test-envelope-declarations-release` for their selected graphs, and the admitted CDDL package gate and release selections under (`tab:testing:shared-support-commands`). The detached `testing/verification/consumers/cddl-serde` manifest selects locked, offline gate and release tests after an admitted provider exists. Package controls read action traces and logical capacity requests under (`verif:cddl:syntax-action-accounts`); deep syntax uses a deliberately small stack under bounded and unbounded providers. Compiler, target, tool provenance, exit results and wall times belong to the execution record; no passing run is claimed here (`verif:cddl:native-serde-controls`), (`rule:practice:documentation-verification`).

**Argument (Evidence limit)** · `arg:cddl:guide-evidence-limit` A model/text/model witness tests the finite selected grammar rows and renderer, not all grammar strings. The small-stack case tests the converted reachable traversals; a recording callback tests charge order but cannot prove a production standalone provider's retained lifetime. The detached consumer and actual account adapter are separate required joins before claiming their boundaries work (`cav:cddl:account-adapter-assumption`), (`prin:practice:review-confidence`).

## Files and integration requests · `sec:cddl:guide-integration`

**Procedure (Exclusive source)** · `alg:cddl:guide-owned-files` The `pn-cddl-serde` implementation belongs in `packages/cddl-serde/src/ast.rs`, `parse.rs`, `lex.rs`, `print.rs`, `resolve.rs`, `schema.rs`, `publication.rs`, `legacy_schema.rs`, `comments.rs`, `format.rs`, `format/ser.rs`, `format/de.rs`, `accounting.rs` and `test_support.rs`, the last compiled only under `test-support` for the local recording provider. `packages/cddl-serde/tests/schema_values.rs` exercises the flat model, and `packages/cddl-serde/tests/native_format.rs` exercises the cases of (`tab:cddl:guide-cases`) other than the detached consumer. The reachable native path uses one iterative parser, printer and resolved-schema meaning. The exact corpus transcription at `packages/cddl-serde/tests/corpus/rfc8610-abnf.txt` supplies an input when a grammar production needs extension (`impl:cddl:existing-syntax-owner`), (`dec:cddl:production-handoff`).

**Table (Shared-file requests)** · `tab:cddl:guide-shared-requests` The owning integrator for each path applies the concrete edit once the interface it depends on is frozen here or, for an unresolved join, settled; this guide changes none of them (`dec:cddl:package-surface`), (`rule:testing:shared-file-owner`).

|Owning repository role and path|Exact requested edit|
|-------------------------------|--------------------|
|`pn-cddl-serde` package root owner: `packages/cddl-serde/src/lib.rs`|Retain `ast` as the model owner and its `syntax` alias, add `pub mod format; pub mod legacy_schema; mod accounting;` and `#[cfg(feature = "test-support")] pub mod test_support;`, and re-export the accepted `Cddl`, builder, fragments, literal decoder, text/source wrappers, syntax port, failures and six typed operations from those modules. Replace the root re-exports `comments::{Comment, CommentPosition, CommentValue}` and `lex::{Span, SyntaxError}` with the `ast` `Comment` and `Span` and the `format` failures, since the crate root cannot export two `Comment` or `Span` types. For the same reason re-export the derived `RuleTable`, `ResolvedSyntax`, `Schema`, `resolve` and `write_schema` of (`sig:cddl:guide-resolver-lookup`) and (`sig:cddl:guide-resolved-views`) in place of the present `resolve`, `schema` and `publication` root re-exports, whose text-to-draft items are reached through `legacy_schema`.|
|`pn-cddl-serde` package manifest owner: `packages/cddl-serde/Cargo.toml`|Add workspace `serde_core` with `features = ["alloc"]` to normal dependencies; include native format in ordinary features; add `[features] test-support = []` for the local recorder support only, and `pn-transport-test-fixtures` as a development dependency of the package tests; do not add `pn-cbor-serde`, `pn-document`, CBOR or derive dependencies.|
|Workspace dependency owner: root `Cargo.toml`, `Cargo.lock`|Join the package's `serde_core` alloc selection to the existing workspace pin and update the lock only if resolution changes; retain the one admitted Serde source.|
|`pn-document` package owner, sole writer: new `packages/document/src/cddl_account.rs` and its `mod cddl_account;` registration in `packages/document/src/lib.rs`|Implement the leaf port over the selected `&Lane<'_>` using (`arg:cddl:guide-common-binding`): map coarse action quotes to `PrimitiveCost`, exact logical capacities to `Count`, resident and nonresident requests to the matching request field of that `PrimitiveCost` and `ReservationKind`, and leaf identities to the account and reservation lane predicates. Lend original productive and separate closing causes. Return `Ok(None)` from both close queries for the phases of the syntax operations, which need no owned authority. The adapter takes no productive `&Context`, copies no balance and preserves reservation identity, capacity and checkpoint (`dec:cddl:syntax-account-binding`), (`dec:execution:account-shared-borrow`).|
|`pn-document` package owner: `packages/document/src/{lib,evidence,publication}.rs`, `packages/document/src/evaluation/{mod,prepared,borrowed,control}.rs`, `packages/document/tests/declarations.rs`; `pn-document-derive` package owner: `packages/document-derive/src/document.rs`; `pn-envelope` package owner: `packages/envelope/src/{case,declaration,declaration_evidence}.rs`, `packages/envelope/src/theory/{mod,fragment,companion,inclusion,restraint}.rs`, `packages/envelope/tests/declarations.rs`|Use `Cddl::node` over `NodeId` with explicit frames in place of recursive `ast`/`syntax` matching; read values through `decode_literal`, compare through `try_equal` and retain exact comment gaps and received source. `resolve::resolve`, `ResolvedSyntax`, `Schema` and `write_schema` are the derived route of (`sig:cddl:guide-resolved-views`); `legacy_schema::{SchemaBuilder,SchemaLimits,parse_schema,write_schema}` is the separate text-to-draft route. Foundation intake takes the resolved handle with its borrowed parsed owner and transferred table, preserving that owner's source lifetime under (`dec:cddl:resolved-syntax-custody`). Document, Derive and Envelope callers follow those names and use the selected common lane for each productive call (`dec:cddl:syntax-extents`), (`dec:cddl:syntax-account-binding`).|
|Testing fixture owner: `testing/fixtures/src/lib.rs`|Add `cddl-source-crlf-v0` and `cddl-wide-literals-v0` with the exact input/output bytes in (`tab:cddl:guide-cases`), sources (`ex:cddl:source-round-trip`) and (`dec:cddl:literal-spelling`), and library-assigned fixture edition `[0, 0, 0]` under (`dec:transport:stable-identities`); keep product imports out.|
|Testing verification owner: `testing/verification/consumers/cddl-serde/Cargo.toml`, its lock and test source|Add a detached consumer only with an admitted caller-owned provider; select actual read, write, request-only refusal and plain result disposal after the call, with both close queries returning `None` and no CBOR or execution edge.|
|Shared testing guide owner: `docs/testing.md`|Index the actual `packages/cddl-serde/tests/` files, the two `cddl-*` vector IDs above, selected `test-support` feature, gate/release commands and detached consumer when those paths exist.|
|Package documentation owner: `packages/cddl-serde/README.md`|Show explicit `CddlBuilder`, typed read/write, exact source handoff and the distinction between parsing and contract admission.|
|Status entry owner: `docs/design/transport-design-status.md`|Record the deferred entries of (`cav:cddl:guide-backlog`) in the completion record beside (`tab:transport:implementation-gaps`).|

**Argument (Dependency join)** · `arg:cddl:guide-join` The concrete leaf binding is fixed by (`dec:cddl:syntax-account-binding`) and (`arg:cddl:guide-common-binding`). A complete build also needs the common-account implementation, document adapter, shared test support and admitted development roots. `pn_cbor_serde::account` is present without `OwnedAccount` and `LaneIdentity::matches_account`, and its charges are not those of (`tab:execution:account-primitive-charges`). No operation of this guide takes a closing obligation, so none needs an owned-backed lane or its promotion (`dec:cddl:syntax-account-binding`). Typed document admission and descriptor preparation consume this package's interface under (`dec:cddl:typed-document-interface`).

## Compatibility and conditions · `sec:cddl:guide-closure`

**Argument (Compatibility boundary)** · `arg:cddl:guide-compatibility` Recursive syntax access and print-based comparison use the flat checked model and accounted `try_equal`; callers needing resolution invoke it explicitly. `CddlTextV0` identifies the layout in this revision and does not replace original received source. From the stable release, a changed meaning takes a new style identifier; before it, library-assigned editions remain zero (`dec:cddl:text-style`), (`dec:transport:stable-identities`), (`impl:cddl:resolved-schema-integration`). Exact document identity and descriptor semantics remain with their designs.

**Caveat (Provider qualification)** · `cav:cddl:guide-binding` The CBOR-independent port, coarse action mapping, plain ownership and real-closing cause binding are fixed by (`sig:cddl:syntax-account-port`), (`dec:cddl:syntax-account-binding`), (`dec:cddl:syntax-storage`). Unresolved: the integrated and independent providers satisfy the binding in actual read, write, original-failure, plain disposal and declared real-close paths. Settles with (`open:cddl:concrete-account-binding`).

**Argument (Standalone qualification)** · `arg:cddl:guide-detached` A detached caller-owned provider has the same coarse actions, exact logical capacities, original-stop behavior and empty close queries as the composed adapter, with no CBOR or execution package edge. A local recorder supplies charge observations only and does not qualify a production provider (`cav:cddl:account-adapter-assumption`), (`dec:testing:design-text-provider`).

**Open Question (Shared admission)** · `open:cddl:guide-admission` Unresolved: exact admitted tool releases, fixture and verification roots, dependency and lock records, and current-entry selections support the package and detached-consumer verification paths. Settles with (`open:testing:design-evidence`). Package root and workspace changes remain separate source ownership requests (`cav:testing:shared-tools-unresolved`), (`cav:testing:tools-open`).

**Argument (Float literal decoding)** · `arg:cddl:guide-float-literal` A float-category number remains valid CDDL syntax with its exact spelling, so parsing, rendering and model equality accept it. Exact-value decoding returns `CddlOperationCause::Productive(CddlFailure::UnsupportedLiteral { span })` at the original literal span; it does not approximate the value or recast the refusal as malformed source or model shape. This keeps syntax coverage separate from the interpreter's supported value domain (`dec:cddl:float-literal-decoding`), (`cav:cddl:syntax-not-conformance`).

**Caveat (Further tests)** · `cav:cddl:guide-backlog` Two risk-backed entries in the form of (`def:testing:deferred-test`) belong to the `pn-cddl-serde` package owner. Seeded combinations of corpus productions, comment gaps and literal spellings through model/text/model equality and the text fixed point put (`def:cddl:round-trip-guarantees`) and (`dec:cddl:syntax-ambiguity`) at risk; the trigger is a grammar or layout change or failure in the focused cases, and the form is a seeded generator over fixtures. Sustained retention of parsed sources, models and text across many productive calls puts finite ordinary disposal and any separately declared real close under (`dec:cddl:syntax-cleanup`) at risk; the trigger is a retention or actual-close defect in the account adapter or detached consumer, and the form is a long-running churn target with the Accounting owner joining its real-close checks. No close reservation is invented for plain syntax memory.

**Verification (Independent checks)** · `verif:cddl:guide-checks` Check the CDDL design and basis trace, interface joins, grammar/event completeness, exact file ownership and focused controls under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). Check actual implementation, backing, account transitions and selected gate/release results separately. The status entry records guide and code acceptance by their actual commits; the guide alone establishes no code result or provider qualification (`rule:practice:completion-record`), (`tab:transport:implementation-gaps`).
