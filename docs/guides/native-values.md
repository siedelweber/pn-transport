# Faithful native values · `guide:cbor:native-values`

## Interface contract · `sec:cbor:native-guide-interface`

**Decision (Contract boundary)** · `dec:cbor:native-guide-contract` This guide renders the native value design in `pn-cbor-serde`. The design fixes the grammar, storage roles, action order and core signatures; this guide gives the concrete modules, cursor states and primitive expansion (`dec:cbor:native-values-faithful-delivery`), (`dec:transport:component-guide-boundary`), (`dec:execution:account-operation-traces`).

**Signature (Account selection)** · `sig:cbor:native-guide-account-selection` `pn_cbor_serde::account` supplies `Lane`, `Count`, permits, stops and any real closing authority. A serial root comes from `LaneAccount::root` or `OwnedAccount::root_lane`; nested calls pass their selected lane. Every productive port takes `&Lane<'_>`, except that an incremental decoder's methods use the lane bound at its construction (`alg:cbor:native-values-incremental-input`). `Context` is setup and observation, and the lane determines where a fixed charge is recorded (`dec:execution:account-shared-borrow`). Plain owned values, paths, plans and output need no `OwnedClosingLease`; only an actual obligation whose settlement outlives the borrowed account requires owned closing authority (`alg:cbor:native-values-copy-drop`).

**Signature (Native handles)** · `sig:cbor:native-guide-handles` `pn_cbor_serde::value::native` owns the flat representation and its borrowed views. A `ReadView<'input>` retains a complete `EncodedInput<'input>`; `ValueView<'value>` owns its independent plain `ValuePath` and borrows only source or store backing. A cursor additionally retains `LaneIdentity<'account>`. Every public type implements `Debug`, which prints fixed metadata such as a kind, an extent or a position and never source octets, payload content or children, so a derived `Debug` that reaches borrowed bytes does not satisfy it. `NativeKind`, `FloatBits`, `Scalar` and `MalformedReason` also implement `Clone`, `Copy`, `PartialEq` and `Eq`, comparing float width and bits; no other public type here has a cloning or equality contract, and no universal tree equality is implied (`sig:cbor:native-values-handles`), (`def:cbor:native-values-equalities`), (`dec:cbor:native-values-cursor-binding`), (`def:cbor:native-values-retained-context`).

**Listing (Native handle declarations)** · `listing:cbor:native-guide-handles` The module path and concrete accessor forms render (`sig:cbor:native-values-accessors`), (`dec:cbor:native-values-path-custody`) and (`dec:cbor:native-values-cursor-binding`).

```rust
// pn_cbor_serde::value::native; feature = "value"
use crate::account::{Count, Lane, LaneIdentity};
pub struct NativeValue { /* flat nodes and payloads */ }
pub struct ValueRef<'value> { /* borrowed store */ }
pub struct EncodedInput<'input> { /* borrowed slice or native segments */ }
pub struct ReadView<'input> { /* complete checked input and root range */ }
pub struct ValueView<'value> { /* borrowed backing and owned path */ }
pub enum FloatBits { Half(u16), Single(u32), Double(u64) }
pub enum NativeKind { Unsigned, Negative, Bytes, Text, Array, Map, Tag, Boolean, Null, Simple, Float }
pub enum Scalar { Unsigned(u64), NegativeArgument(u64), Tag(u64), Boolean(bool), Null, Simple(u8), Float(FloatBits) }
pub enum PathStep { Array(Count), MapKey(Count), MapValue(Count), TagChild }
pub struct ValuePath { /* plain owned root-to-item steps */ }
pub struct Payload<'value> { /* borrowed source or store range */ }
pub struct TextView<'value> { /* borrowed backing, owned path and decoded extent */ }
pub struct Children<'value, 'account> { /* backing, path, lane identity, position and failure */ }
pub struct Entries<'value, 'account> { /* backing, path, lane identity, position and failure */ }
pub struct PayloadChunks<'value, 'account> { /* backing, lane identity, page and failure */ }
pub struct Entry<'value> { pub key: ValueView<'value>, pub value: ValueView<'value> }
impl ValuePath {
    pub fn steps(&self) -> &[PathStep];
    pub fn try_copy_in<'account>(&self, cx: &Lane<'account>)
        -> Result<ValuePath, CodecFailure<'account>>;
}
impl NativeValue {
    pub fn as_ref(&self) -> ValueRef<'_>;
    pub fn view(&self) -> ValueView<'_>;
}
impl<'value> ValueRef<'value> { pub fn view(self) -> ValueView<'value>; }
impl<'input> EncodedInput<'input> {
    pub fn from_slice(input: &'input [u8]) -> Self;
    pub fn contiguous(&self) -> Option<&'input [u8]>;
    pub fn chunks<'account>(&self, cx: &Lane<'account>)
        -> Result<PayloadChunks<'input, 'account>, CodecFailure<'account>>;
}
impl<'input> ReadView<'input> {
    pub fn source(&self) -> EncodedInput<'input>;
    pub fn root(&self) -> ValueView<'input>;
}
impl<'value> ValueView<'value> {
    pub fn path(&self) -> &ValuePath;
    pub fn kind<'account>(&self, cx: &Lane<'account>) -> Result<NativeKind, CodecFailure<'account>>;
    pub fn scalar<'account>(&self, cx: &Lane<'account>) -> Result<Scalar, CodecFailure<'account>>;
    pub fn bytes<'account>(&self, cx: &Lane<'account>) -> Result<Payload<'value>, CodecFailure<'account>>;
    pub fn text<'account>(&self, cx: &Lane<'account>) -> Result<TextView<'value>, CodecFailure<'account>>;
    pub fn children<'account>(&self, cx: &Lane<'account>)
        -> Result<Children<'value, 'account>, CodecFailure<'account>>;
    pub fn entries<'account>(&self, cx: &Lane<'account>)
        -> Result<Entries<'value, 'account>, CodecFailure<'account>>;
}
impl<'value> Payload<'value> {
    pub fn contiguous(&self) -> Option<&'value [u8]>;
    pub fn chunks<'account>(&self, cx: &Lane<'account>)
        -> Result<PayloadChunks<'value, 'account>, CodecFailure<'account>>;
}
impl<'value> TextView<'value> {
    pub fn octets(&self) -> &Count;
    pub fn path(&self) -> &ValuePath;
    pub fn payload(&self) -> Payload<'value>;
}
impl<'value, 'account> Children<'value, 'account> {
    pub fn into_failure(self) -> Result<CodecFailure<'account>, Self>;
}
impl<'value, 'account> Entries<'value, 'account> {
    pub fn into_failure(self) -> Result<CodecFailure<'account>, Self>;
}
impl<'value, 'account> PayloadChunks<'value, 'account> {
    pub fn into_failure(self) -> Result<CodecFailure<'account>, Self>;
}
pub fn next_child<'cursor, 'a, 'account>(
    cursor: &'cursor mut Children<'a, 'account>, cx: &Lane<'account>,
) -> Result<Option<ValueView<'a>>, &'cursor CodecFailure<'account>>;
pub fn next_entry<'cursor, 'a, 'account>(
    cursor: &'cursor mut Entries<'a, 'account>, cx: &Lane<'account>,
) -> Result<Option<Entry<'a>>, &'cursor CodecFailure<'account>>;
pub fn next_chunk<'cursor, 'a, 'account>(
    cursor: &'cursor mut PayloadChunks<'a, 'account>, cx: &Lane<'account>,
) -> Result<Option<&'a [u8]>, &'cursor CodecFailure<'account>>;
```

**Verification (Borrow lifetime)** · `verif:cbor:native-guide-variance` In the `#[cfg(test)]` module of `packages/cbor-serde/src/value/native.rs`, require `fn shorten_view<'short, 'long: 'short>(view: ValueView<'long>) -> ValueView<'short> { view }` and `fn shorten_children<'short, 'long: 'short, 'account>(cursor: Children<'long, 'account>) -> Children<'short, 'account> { cursor }` to compile. The backing is held through shared borrows and cursor position is owned state, so the private representation places no mutable source loan in either type; a test-only `PhantomData<Cell<&'value ()>>` field is the rejecting control, tried during development and not kept as a failing build target. No view, cursor or payload escapes its source or store. Views, paths and payloads carry no account lifetime and may outlive the producing account, while a cursor and a failure cannot (`dec:execution:account-capability-variance`), (`sig:cbor:native-values-handles`), (`dec:cbor:native-values-path-custody`), (`verif:cbor:native-values-path-custody`), (`sig:cbor:selected-root-guide-variance`).

**Argument (Access and numeric interpretation)** · `arg:cbor:native-guide-access` `kind`, `scalar` and `bytes` each admit one 20-W node check, which also finds a wrong kind: that refusal is `Nonconforming(WrongKind)` at the available location, and the view stays usable. Indefinite `bytes` adds 20 W for each chunk and 20 W for its break. `Payload::contiguous` reports only an already contiguous borrow. `Payload::chunks` admits 20 W at setup. Its iteration has a declared extent, the checked decoded payload length known before the first page: 120 W per nonempty 1,024-octet logical page, then End as its own 20-W action. `EncodedInput::chunks` takes the same setup, pages and End over the complete encoded range, whose length is its declared extent, and neither validates nor joins the source. `next_chunk` yields the longest nonempty contiguous piece of the current page that one wire chunk or storage segment holds, and further pieces of an admitted page add no admission. `text` admits 20 W for kind and head, 20 W for its 128-byte extent record, then independently copies the path; indefinite chunks add 20 W each and the break adds 20 W. Its count covers decoded UTF-8 octets only. An explicit empty path copy costs its 20-W terminal action. Repeating an accessor repeats its prescribed trace (`sig:cbor:native-values-accessors`), (`dec:cbor:native-values-segmented-input`), (`dec:execution:account-logical-delivery`), (`dec:cbor:native-values-cursor-binding`), (`dec:cbor:native-values-text-extent`), (`def:cbor:native-values-retained-context`).

**Signature (Deterministic join)** · `sig:cbor:native-guide-deterministic-join` The deterministic codec consumes `ValueView`, `ReadView`, cursors, paths, `CodecLocation` and the sole `CodecFailure` from `pn_cbor_serde::value::native`; `CodecSink` and `Written` are in `pn_cbor_serde::encode::native`. The shared frame walk of (`alg:cbor:native-guide-reader`) retains each item's logical octet range in the complete input and exposes it as the crate-private `ValueView::source_range(&self) -> Option<core::ops::Range<usize>>`, `None` for an owned-store view, so the profile reader compares retained key encodings without a second grammar. Offsets count the concatenation of the input's segments. The profile contract and plan reside in `pn_cbor_serde::profile` (`dec:cbor:native-values-deterministic-delivery`), (`dec:cbor:native-values-segmented-input`), (`impl:cbor:native-values-codec-reuse`).

**Signature (Failure and operations)** · `sig:cbor:native-guide-operations` `CodecFailure<'account>` is the one carrier for faithful and deterministic operations. It contains its location, original borrowed cause when one exists, and only actual unsettled obligations; plain partial values and paths dispose through included ordinary disposal. `Malformed` is malformed syntax or backing with `reason` `None`, or a refused builder event or completion with its `MalformedReason` and no offset; `Unsupported` names a missing capability, including `owned-closing` only for a real owned obligation and `account-lane` for a substituted lane; `Account` carries the returned account class with its cause, including exhaustion, cancellation, the `RequestLayout` and `IncompatibleBacking` refusals and a full caller slice, whose class is `Storage` and whose cause is `OperationFailure::Storage` with phase `codec.write.slice`; `ActionEnded` keeps its prepared identity, phase and bound. A wrong kind is `Nonconforming(WrongKind)`. `class` returns `Malformed`, `Unsupported` and `ActionEnded` for those variants, the stored class for `Account`, and `Nonconforming` for both `InvalidTyping` and `Nonconforming`. The location's offset is the smallest already available byte offset, counted over the complete logical input, or `None` when none is known, as for a failed path copy; malformed UTF-8 is located at the payload origin of the definite text or text chunk whose validation refused, even where the first bad octet comes later. A borrowed accessor has no path of its own to move into its failure location, so that path is empty and its caller retains the view path. `cause` borrows the productive cause. `failure` reads a separate closing cause from the retained closing authority, which lends a `Stop` for the loan of the failure; `None` means that no closing cause is recorded, not that a close succeeded. `try_close` returns the actual failure owner on an unsettled real close. The decoder and cursor failure states lend their stored carrier and move it only through a consuming result. `Written` has no public constructor (`def:cbor:native-values-failures`), (`dec:cbor:native-values-builders`), (`dec:execution:account-capability-identity`), (`sig:execution:account-retained-return-interface`), (`def:transport:foundation-checked-outcomes`).

**Listing (Faithful operations)** · `listing:cbor:native-guide-operations` The core names, borrowing direction and result classes follow (`listing:cbor:native-values-operations`).

```rust
// pn_cbor_serde::value::native; feature = "value"
use crate::account::{ActionEnd, FailureClass, Lane, Stop};
pub struct CodecLocation { pub offset: Option<Count>, pub path: ValuePath }
pub struct CodecRetained<'account> { /* original cause and any real obligation */ }
pub enum MalformedReason {
    UnpairedKey, MissingTagChild, MultipleRoots, MissingRoot, UnclosedItem, UnexpectedEnd,
}
#[non_exhaustive]
pub enum CodecFailure<'account> {
    Malformed { reason: Option<MalformedReason>, location: CodecLocation, retained: CodecRetained<'account> },
    Unsupported { capability: &'static str, location: CodecLocation, retained: CodecRetained<'account> },
    Account { class: FailureClass, location: CodecLocation, retained: CodecRetained<'account> },
    ActionEnded { end: ActionEnd, location: CodecLocation, retained: CodecRetained<'account> },
    InvalidTyping { reason: crate::profile::InvalidTypingReason, route: crate::profile::typing::RouteId, location: CodecLocation, retained: CodecRetained<'account> },
    Nonconforming { reason: crate::profile::ProfileRefusal, location: CodecLocation, retained: CodecRetained<'account> },
}
impl<'account> CodecFailure<'account> {
    pub fn class(&self) -> FailureClass;
    pub fn location(&self) -> &CodecLocation;
    pub fn cause(&self) -> Option<&Stop<'account>>;
    pub fn failure(&self) -> Option<Stop<'_>>;
    pub fn try_close(self) -> Result<(), Self>;
}
pub struct NativeBuilder<'account> { /* flat nodes, frames, lane identity and failure */ }
pub enum ValueEvent<'event> {
    Scalar(Scalar), Bytes(&'event [u8]), Text(&'event str),
    BeginArray, EndArray, BeginMap, EndMap, BeginTag(u64), EndTag,
}
impl<'account> NativeBuilder<'account> {
    pub fn new(cx: &Lane<'account>) -> Result<Self, CodecFailure<'account>>;
    pub fn push(&mut self, event: ValueEvent<'_>, cx: &Lane<'account>)
        -> Result<(), &CodecFailure<'account>>;
    pub fn finish(self, cx: &Lane<'account>)
        -> Result<NativeValue, CodecFailure<'account>>;
}
pub fn same_presentation<'account>(a: &ValueView<'_>, b: &ValueView<'_>, cx: &Lane<'account>)
    -> Result<bool, CodecFailure<'account>>;
pub fn same_source<'account>(a: &ReadView<'_>, b: &ReadView<'_>, cx: &Lane<'account>)
    -> Result<bool, CodecFailure<'account>>;
// pn_cbor_serde::decode::native
pub fn read_faithful<'a, 'account>(input: &'a [u8], cx: &Lane<'account>)
    -> Result<ReadView<'a>, CodecFailure<'account>>;
pub fn read_faithful_input<'a, 'account>(input: EncodedInput<'a>, cx: &Lane<'account>)
    -> Result<ReadView<'a>, CodecFailure<'account>>;
// pn_cbor_serde::value::native
pub fn copy_owned<'account>(view: &ValueView<'_>, cx: &Lane<'account>)
    -> Result<NativeValue, CodecFailure<'account>>;
// pn_cbor_serde::encode::native
pub struct Written { /* completed octet count */ }
impl Written { pub fn octets(&self) -> &Count; }
pub struct CodecSink<'output> { /* selected sink and accepted prefix */ }
impl<'output> CodecSink<'output> {
    pub fn for_slice(bytes: &'output mut [u8]) -> Self;
    pub fn for_segments(segments: &'output mut SegmentedOutput) -> Self;
    pub fn accepted(&self) -> &Count;
}
pub struct SegmentedOutput { /* initialized native segments */ }
impl Default for SegmentedOutput { fn default() -> Self { Self::new() } }
impl SegmentedOutput {
    pub fn new() -> Self;
    pub fn segments(&self) -> impl Iterator<Item = &[u8]> + '_;
    pub fn input(&self) -> EncodedInput<'_>;
}
pub fn write_faithful<'account>(value: &ValueView<'_>, out: &mut CodecSink<'_>, cx: &Lane<'account>)
    -> Result<Written, CodecFailure<'account>>;
```

**Argument (Completion)** · `arg:cbor:native-guide-completion` `ReadView` follows one complete checked root and the trailing-input action. `Written` follows every prescribed sink write; a partial accepted prefix remains with the caller on refusal. A write neither flushes nor finishes the enclosing session. Answer content is handed over when fixed without a completion claim; outcome and total are stated once at the end (`def:cbor:native-values-output-selection`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Decision (Consumers)** · `dec:cbor:native-guide-consumers` Foundation, typed admission and deterministic codecs borrow native views and paths; the deterministic codec extends the one carrier. Public facilities consume native distinctions and faithful writing through these module paths (`sig:cbor:foundation-root-interface`), (`dec:cbor:native-values-deterministic-delivery`).

**Signature (Exact numeric accessors)** · `sig:cbor:native-guide-exact-accessors` `big_integer` and `decimal` borrow their input view and selected prepared plan, copy the result path independently, and preserve exact integer components. Each first admits one 20-W value node that checks kind and tag, so a wrong tag refuses before any plan work; it then takes the plan's one support boundary, accesses the selected route once at 20 W with the category check included, and copies the path. An exponent or coefficient takes its single 20-W route access before its child node, while the tag's byte child or pair takes none. `big_integer` accepts only `BigInteger`, `BigUnsigned`, `BigNegative` or the tagged branch of `IntegerUnion`; `decimal` accepts only `Decimal` and checks both component routes before either component value, exponent before coefficient. An absent selected route is `InvalidTyping` with `MissingRoot`, and a selected noninteger component route is `DecimalComponent` at that component route. A value that does not match its valid selected route is `Nonconforming` at the available path: `WrongTag` for an absent or other tag, `WrongArity` for a tag-4 child that is not a two-member array and `WrongScalar` for a child of another kind. `ExactIntegerView::Ordinary` carries the major type as `negative` and the head argument, so a negative ordinary integer is −1−`argument`; `BigIntegerView::negative` reports tag 3, whose value is −1−magnitude. Components are visited by the ordinary child navigation trace in encoded order. The deterministic codec change adds these declarations with the plan they take (`def:cbor:native-values-exact-numbers`), (`def:cbor:native-values-scalars`), (`dec:cbor:native-values-path-custody`), (`def:cbor:native-values-typing-lifetime`), (`dec:cbor:native-values-invalid-typing`), (`dec:cbor:native-values-deterministic-delivery`).

```rust
// pn_cbor_serde::value::native; feature = "value"
pub struct BigIntegerView<'value> { /* original view, owned path and borrowed magnitude */ }
pub enum ExactIntegerView<'value> {
    Ordinary { negative: bool, argument: u64 }, Big(BigIntegerView<'value>),
}
pub struct DecimalView<'value> {
    pub original: ValueView<'value>,
    pub exponent: ExactIntegerView<'value>,
    pub coefficient: ExactIntegerView<'value>,
}
impl<'value> BigIntegerView<'value> {
    pub fn negative(&self) -> bool;
    pub fn path(&self) -> &ValuePath;
    pub fn magnitude(&self) -> Payload<'value>;
}
impl<'value> ValueView<'value> {
    pub fn big_integer<'account>(&self, typing: &crate::profile::typing::CodecTyping,
        route: crate::profile::typing::RouteId, cx: &Lane<'account>)
        -> Result<BigIntegerView<'value>, CodecFailure<'account>>;
    pub fn decimal<'account>(&self, typing: &crate::profile::typing::CodecTyping,
        route: crate::profile::typing::RouteId, cx: &Lane<'account>)
        -> Result<DecimalView<'value>, CodecFailure<'account>>;
}
```

## Identity and file recipe · `sec:cbor:native-guide-identity`

**Decision (Identity)** · `dec:cbor:native-guide-identity` The `value` feature supplies faithful grammar reading, flat owned values, builder, copy, comparison, path-aware cursors, resident incremental decoding and writing. Deterministic typing, external adapters, CDDL and document binding have separate contracts (`dec:cbor:native-values-owner`), (`dec:cbor:native-values-faithful-delivery`).

**Argument (Evidence)** · `arg:cbor:native-guide-evidence` A structural read proves a complete backed root, a profile view proves that same input under a supplied plan, and a document view additionally binds a selected contract. A native copy preserves presentation but need not reproduce source heads and breaks (`arg:cbor:native-values-proof-separation`), (`cav:cbor:native-values-source-retention`).

## Behavior and file recipe · `sec:cbor:native-guide-recipe`

**Procedure (Flat owner)** · `alg:cbor:native-guide-store` In `packages/cbor-serde/src/value/native.rs`, store scalar or payload handles, child and sibling links, and map pair links in flat, independently owned roles. Append map pairs in producer order, including repeated or nontext keys. The builder binds its selected lane, stores the original failure after a refused push and lends it without later advancement; a substituted lane returns `Unsupported(account-lane)` without state change; consuming finish moves the stored failure. It rejects a second parent and refuses an unpaired key as `UnpairedKey`, a missing tag child as `MissingTagChild`, a second root as `MultipleRoots`, an end event that does not match the open frame as `UnexpectedEnd`, a `finish` without a root as `MissingRoot` and one whose innermost open frame has neither an unpaired key nor a missing child as `UnclosedItem`, each in the event or finish node that establishes it; `ValueEvent::Text` carries `&str`, so the UTF-8 check on built text holds by type. Dispose initialized nodes iteratively, arrays in index order, maps key before value, tags before child and partial unadopted roots in occurrence order; plain disposal is included in creation. A node never recursively owns another, and no derived tree `Clone`, `Ord`, `Hash` or recursive `Debug` is exposed (`dec:cbor:native-values-owned-storage`), (`dec:cbor:native-values-builders`), (`dec:execution:account-value-disposal`), (`alg:cbor:native-values-copy-drop`).

**Definition (Logical layout)** · `def:cbor:native-guide-layout` Node, path and size-record slots are 32 logical octets, pairs 64, continuations and text extents 128. Each node, pair, path, size-record and continuation sequence starts empty, acquires four slots on first insertion and doubles before the next insertion exceeds capacity; a replacement acquires its full new span before moving occupied slots in increasing index order, one separate 20-W move action per slot. A path step carries eight inline magnitude octets; a wider coordinate uses its own octet sequence with initial 16 and doubling, its copy and replacement each a 20-W-per-block run. Retained payload and growing output pages are 1,024 logical octets, with a full capacity request even for a short final page. These are logical roles, not physical struct size promises or host allocation limits. Handle ordinals address initialized slots and are checked before physical indexing. The frame walk constructs its path before descent and moves that path into an operation failure when needed (`dec:cbor:native-values-payload-storage`), (`def:cbor:native-values-retained-context`), (`dec:execution:account-logical-layout`).

**Definition (Cursor states)** · `def:cbor:native-guide-cursor-states` A cursor starts before its first item, yields in retained order and stores End after one charged terminal action; repeated End is `Ok(None)` without admission. It binds `LaneIdentity` at construction. A productive refusal stores one `CodecFailure`, lends it on later advances and never turns it into End. `into_failure` moves that original failure out of a failed cursor and returns a live or ended cursor intact. Each advance checks the bound lane's retained stop first, then the supplied lane: a substituted lane returns `Unsupported(account-lane)` without charge or state change on either account (`dec:cbor:native-values-cursor-binding`), (`dec:execution:account-capability-identity`).

**Procedure (Payloads)** · `alg:cbor:native-guide-payload` Text payloads retain UTF-8 boundaries; a contiguous slice is offered only when already backed contiguously. Floating bits, NaN payloads, signed zero, null and undefined remain distinct. `NegativeArgument(a)` denotes minus one minus `a`. Tag 2/3 children remain raw bytes absent selected numeric evidence (`def:cbor:native-values-scalars`), (`def:cbor:native-values-float-bits`).

**Procedure (Reader)** · `alg:cbor:native-guide-reader` In `src/decode/native.rs`, use the shared head policy and explicit frames for arrays, map parity, tags, strings and breaks; `src/decode/view.rs` supplies retained-source cursors, and the loop in `src/decode.rs` keeps serving the older `Value` path. The walk takes its head policy as a crate-private parameter, so the deterministic change adds its profile policy to the same walk. Admit one 20-W node/check before every head, chunk or break, with no frame-exit action. Every array, map and tag takes a frame of the one reader sequence, an empty definite container included, and an indefinite string takes one until its break; a definite string and a scalar take none. Acquire continuation capacity before entry and append the operation path before child descent. Definite opaque bytes take an included backing check without a payload scan. Validate each definite text payload or indefinite chunk in 1,024-octet logical blocks at 40 W per block, including an explicit empty validation block. After a complete root admit a 20-W trailing-input check. Check declared resident backing before allocation; a completed shortage is `Malformed`, as are premature end, a misplaced break, malformed UTF-8 and trailing octets. Over-wide heads stay source evidence beside the native scalar. The encoded source is never rewritten (`alg:cbor:native-values-reader`), (`alg:cbor:native-values-backed-growth`), (`impl:cbor:native-values-codec-reuse`).

**Procedure (Incremental decoding)** · `alg:cbor:native-guide-incremental` `OwnedDecoder` receives short-lived chunks and produces an owned root; `BorrowedDecoder` receives a complete immutable slice and advances consecutive available prefixes. Each constructor binds one lane and admits setup node 20 W, 128-byte driver capacity 20 W, then 1,024-byte workspace capacity 20 W. The borrowed extent is declared by the length of the slice given at setup; the owned extent is unknown, because pushes declare no final length. Each content page admits suspension 20 W, delivery 120 W and resumption 20 W; End is its own action after the last page, 20 W borrowed and 120 W owned, with the same transitions. Thus for `p` pages, delivery and transitions cost `160p+60` W borrowed or `160(p+1)` W owned, plus 60-W setup and grammar/materialization. Owned materialization is the destination trace of `copy_owned`: builder setup precedes the first head's node, each value's builder event follows its own reader actions, the builder keeps its own continuation sequence beside the walk's, and builder completion follows the trailing-input check. Push boundaries do not restart logical runs, and a short page is admitted once End establishes it. A successful push returns unit and establishes neither a root nor End. A decreasing available offset or one outside the slice is a malformed backing request. Only consuming `finish`, which makes the borrowed remainder available, establishes End and returns a completed root; empty input, truncation, an extra root and trailing octets are `Malformed` when the walk reaches them. The cumulative nonprogress bound is a positive finite setting defaulting to 64; an empty push consumes it without a charge. A failed push lends its stored failure, as does each later push without advancing, and consuming `finish` moves it. `close(self)` consumes plain state and returns unit. No owned-closing preflight or release quote applies to these resident decoders (`alg:cbor:native-values-incremental-input`), (`listing:cbor:native-values-incremental`), (`alg:cbor:native-values-copy-drop`), (`def:execution:account-delivery-attempts`). Unresolved: the prepared action identity and ending handle used by these decoders. Settles with (`open:execution:account-speculative-capability`).

**Listing (Incremental resident decoders)** · `listing:cbor:native-guide-incremental` These declarations render (`listing:cbor:native-values-incremental`).

```rust
pub struct OwnedDecoder<'lane, 'account> { /* bound lane and plain state */ }
impl<'lane, 'account> OwnedDecoder<'lane, 'account> {
    pub fn new(cx: &'lane Lane<'account>, non_progress: Option<core::num::NonZeroU32>)
        -> Result<Self, CodecFailure<'account>>;
    pub fn push(&mut self, chunk: &[u8]) -> Result<(), &CodecFailure<'account>>;
    pub fn finish(self) -> Result<NativeValue, CodecFailure<'account>>;
    pub fn close(self);
}
pub struct BorrowedDecoder<'input, 'lane, 'account> { /* source, bound lane and plain state */ }
impl<'input, 'lane, 'account> BorrowedDecoder<'input, 'lane, 'account> {
    pub fn new(input: &'input [u8], cx: &'lane Lane<'account>,
        non_progress: Option<core::num::NonZeroU32>) -> Result<Self, CodecFailure<'account>>;
    pub fn push(&mut self, available_end: usize) -> Result<(), &CodecFailure<'account>>;
    pub fn finish(self) -> Result<ReadView<'input>, CodecFailure<'account>>;
    pub fn close(self);
}
```

**Procedure (Faithful output and comparison)** · `alg:cbor:native-guide-faithful` In `src/encode/native.rs`, traverse explicit continuations in producer order. Known counts use definite shortest heads; at the first borrowed indefinite array, map or string without a size record, one charged sizing walk covers that entire subtree before its definite emission, so a nested indefinite item is never sized again, and an owned value needs no such walk. A borrowed indefinite string emits its chunks' concatenation as one definite payload. An explicitly incremental producer chooses indefinite containers and strings, with consecutive 1,024-octet pages for bytes and, for each text chunk, the longest UTF-8-complete prefix of at most 1,024 octets; established End emits the final nonempty short chunk and the break. Each emitted item, chunk and break has a 20-W node action. All emitted octets form one 40-W-per-block encoding run from output origin, with destination page capacity admitted before the block it receives. Each emitted head and each logical payload chunk is one requested sink write; a caller slice accepts the octets of a write that fit, so its accepted prefix ends at the slice's end. `copy_owned` drives a destination builder from a source walk, each with its own continuation sequence, and revalidates no text. `same_presentation` compares retained kinds, order, tags, bytes and exact float bits over pairs of corresponding values through one paired continuation sequence, without public cursors or child paths, while `same_source` compares complete source bytes. Neither comparison creates tree `Eq`, `Ord` or `Hash` (`alg:cbor:native-values-faithful-writer`), (`def:cbor:native-values-output-selection`), (`def:cbor:native-values-failures`), (`alg:cbor:native-values-copy-drop`), (`dec:cbor:native-values-lookup`), (`def:cbor:native-values-equalities`).

## Accounting and lifetime · `sec:cbor:native-guide-accounting`

**Argument (Action order)** · `arg:cbor:native-guide-charges` Reading, building, copying, comparing, sizing, writing and diagnostics are serial on the supplied lane, with children in retained order and map key before value. Each action admits its full exact charge before work, including a complete 1,024-octet block before its first octet; a refused admission debits nothing. Node/slot/check is 20 W, scan is 10 W per block, comparison or copy is 20 W per block, validation or encoding is 40 W per block, resident capacity is 20 W per capacity block, payload delivery is 120 W per page, declared terminal End is 20 W and an unknown End is its own 120-W receive. Data-natural comparisons and additions take the whole `20*B(max(a,b))` W quote; account and cursor arithmetic is included control work. No separate meter, growth or ordinary release action exists. A prescribed speculative action is charged; an implementation may carry it out, skip it or abandon it with the same answer and account. The host, a poll, a cache and a physical page supply no charge. No codec operation invokes a resolver (`tab:execution:account-primitive-charges`), (`alg:cbor:native-values-charge-sites`), (`dec:execution:account-logical-delivery`), (`dec:execution:account-algorithm-agreement`), (`dec:cbor:native-values-account`).

**Argument (Refusal and close)** · `arg:cbor:native-guide-close` A request-determined `HostResourceFailure(RequestLayout)` refusal precedes allocation, and supplied transfer backing can refuse as `IncompatibleBacking`; actual host failure to supply memory has no library outcome, classification, cleanup or recovery protocol. Logical capacity and backing checks and admitted adapter failures remain in the contract. Plain storage disposal is included in creation; only real obligations take prepaid close traces and retain their actual owner on close failure. The next prescribed admission that cannot fit a bounded allowance is the exhaustion event: under that account, across every lane and sharing operation, only earlier admitted real closing actions and the exhaustion outcome remain; another allowance is unaffected and reaching a ceiling exactly is admitted (`inv:execution:deployment-remains-supplied-by-the-consumer`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`), (`dec:execution:account-cleanup-reservation`).

**Caveat (Account join)** · `cav:cbor:native-guide-account-join` Account identity, covariance, borrowed causes and retained real closing follow the common capability declarations. `Context::into_owned` is direct owner setup; it supplies no fallible physical constructor. Plain heap results carry no account loan for disposal. A real obligation with a borrowed owner uses the borrowed retained form; independently owned closing authority uses the admitted owned provider (`dec:execution:account-owned-provider`), (`dec:execution:account-retained-binding`), (`sig:execution:account-retained-return-interface`).

**Table (Primitive sequences)** · `tab:cbor:native-guide-primitives` `B(n)=max(1,ceil(n/1024))` for a prescribed run or capacity; an absent run creates no action. The following actions occur in the listed serial order for each family; separate calls repeat their traces. A capacity `c` of a node, pair, path, size-record or continuation sequence is requested only when the next insertion would exceed the present one, and a replacement then moves each occupied slot at 20 W. Requests report at the recorder's logical action sites: continuation slots, text-extent records and an incremental decoder's driver record at `extent-stack`, value, pair, path and size-record slots, wide coordinates and retained payload pages at `value-reserve`, and codec-owned output pages and an incremental decoder's receive workspace at `transfer-buffer` (`def:execution:account-primitive-blocks`), (`alg:cbor:native-values-charge-sites`), (`dec:cbor:native-values-operation-order`), (`dec:cbor:native-values-payload-storage`), (`sig:execution:account-recorder-interface`).

|Operation|Prescribed admissions in order|
|---------|------------------------------|
|Read a root|Admit the root node 20, then, for an array, map, tag or indefinite string, an empty one included, frame capacity `20B(c)` before entry. At a definite child, acquire path capacity and append its step 20 before that child's node 20; at an indefinite candidate, admit the 20-W node check that finds a head or break, and if it finds a child append its step before any further child action. Each string chunk and matching break takes its own 20-W node check. Validate each checked text payload/chunk at `40B(n)`; after a complete root admit trailing check 20. No frame-exit debit.|
|Build a value|Setup 20. For each scalar, payload, begin or end event, node 20; then for every event but an end, value capacity `20B(c)`, for a map value pair capacity, and for a container or tag, an empty one included, frame capacity, each with its occupied slots moved on growth at 20 per slot; for a payload, each 1,024-octet page capacity 20 before its copy block 20. Completion 20 checks one closed root and no open frame. Ordinary disposal is included.|
|Copy a value|Builder setup 20. For each value, source node 20 and source frame capacity where a root read takes a frame, then the builder event of the row above with its own capacities. Source children append to one operation path as in a root read. An encoded indefinite payload's chunks and break are source nodes at 20 each and fill the one destination payload; a source break precedes the end event. Builder completion 20 comes last, with no text validation and no trailing check. Copy a contiguous or segmented payload by the same logical origin.|
|Navigate children|Kind check 20, independent parent-path copy with 20-W terminal; for each encoded child, scan its heads/chunks/breaks at 20 each with nesting capacity as required; copy cursor path, append child step 20 with capacity if needed; for an owned child, one node action; after last child, terminal 20. Entries complete key before value.|
|Copy a path|Start with zero capacity; acquire four 32-byte slots on first insertion at 20 W, copy each reached slot at 20 W, and finish with terminal 20 W. At five steps, acquire eight-slot replacement at 20 W and move four occupied slots at 20 W each before copying step five. A wide coordinate acquires 16 octets initially, copies its run at `20B(n)` and moves its replacement run at `20B(n)`.|
|Grow codec or magnitude octets|Acquire the full replacement capacity at `20B(c)`, then move the occupied octets as one run at `20B(n)` from that buffer's origin; this boundary differs from the native node, pair, frame, route and path per-slot moves.|
|Read payload chunks|Setup 20; with the declared decoded length, each nonempty logical page from payload origin 120, then terminal End 20. `EncodedInput::chunks` takes the same actions over the complete encoded range. Physical pieces inside a page add no action; failure stores its original cause.|
|Derive text extent|Kind/head 20, extent capacity 20, independent path copy; each indefinite chunk 20 and break 20. The checked UTF-8 payload needs no second validation pass.|
|Compare or lookup|Presentation equality takes, for each pair of corresponding values, kind 20, then: for a scalar, data 20, or width 20 and bits 20 for a float; for a payload, each chunk and break of an indefinite encoded side at 20, left side first, then the length by its whole natural quote and 20-W octet blocks; for an array or map, paired frame capacity `20B(c)`, its child pairs, key before value, and after the last common child one joint end check 20; for a tag, number 20 and, only when the numbers are equal, frame capacity and its child pair. Source equality compares length, then bytes, and takes no frame. Stop at the first difference. Lookup visits retained entries in order: candidate 20, then the selected equality's trace; a miss adds terminal 20.|
|Read an exact number|Value node 20 for kind and tag; the plan's support boundary (`tab:cbor:deterministic-codecs-primitives`); selected route access 20; path copy; then the components in encoded order, an exponent or coefficient taking its route access 20 before its child node.|
|Size then write|The sizing walk of a borrowed indefinite item visits each value, indefinite-string chunk and break of its subtree once at node 20, with frames as in a root read. After a node's frame capacity, each indefinite array, map or string takes one 32-byte size record, with its capacity before installation; validation, payload scans and paths take no part, and nothing is written. Emission then takes, for each item in order: for a sized item, record access 20; node 20, which selects its head; output page capacity 20 per 1,024 bytes in codec-owned memory, then the 40-W encoding block that fills it, each before the block's first octet; and for a container or tag, an empty one included, emission-frame capacity `20B(c)` before its children. An explicitly incremental producer adds one node 20 per emitted chunk and break. Sizing frames and size records form one sequence each for the whole write, reused between disjoint walks, beside the emission frames. An external sink adds its declared dispatch and transfer.|
|Incremental input|Setup 20+20+20; each page suspension 20, delivery 120, resumption 20; declared End suspension 20, End 20, resumption 20, or unknown End suspension 20, delivery 120, resumption 20. The grammar's actions are separate, and an owned result adds the builder's.|
|Real close|Only a declared real obligation uses its prepaid finite close trace at its checkpoint. No plain-storage release price.|

## Trace and focused controls · `sec:cbor:native-guide-evidence`

**Table (Assertions)** · `tab:cbor:native-guide-assertions` A private read-token assertion checks the complete root range and empty frame stack; a builder assertion checks retained child parent and map ordinal; a stopped builder cannot set the completed-root flag. Each has a valid neighbour and a private broken control, while external bytes remain checked in release (`rule:practice:assertion-labels`), (`inv:representation:a-reader-checks-bytes-and-never-rewrites-them`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Table (Selected account controls)** · `tab:cbor:native-guide-cases` Read `AccountProbe` usage and admission events before and after each operation, outside the metered work; compare the delta and first refusal with the literal here, not merely the returned value. Work is the delta of `Usage.spent_or_peak.work`, request bytes that of `allocation_request_bytes`, with `storage_reservation_bytes` zero throughout, and depth the peak `depth`. Wherever a total is given, an allowance of exactly that work reaches the stated outcome and one less refuses the last action it counts. Each byte string is an independent expected value (`verif:cbor:native-values-complete-traces`), (`verif:cbor:native-values-path-custody`), (`verif:cbor:native-values-backing-controls`), (`verif:cbor:native-values-faithful-controls`), (`dec:execution:account-admission-spend`).

|Control|Input and account observation|
|-------|-----------------------------|
|Scalar read|`read_faithful` on `00`: node 20 plus trailing 20 = 40 W and no request; two admission events.|
|Array read|`81 00`: array node 20, 512-byte frame capacity 20, 128-byte path capacity 20, append 20, scalar node 20, trailing 20 = 120 W, 640 request bytes, depth 2. A 120-W ceiling completes; 119 W refuses the trailing action after 100 W. The empty `80` takes a frame too: 20 + 20 + 20 = 60 W, 512 request bytes.|
|Indefinite read|`9f ff`: array node 20, frame capacity 20, break 20, trailing 20 = 80 W, 512 request bytes. `9f 00 ff`: array node 20, frame capacity 20, child node 20, path capacity 20, append 20, break 20, trailing 20 = 140 W, 640 request bytes. `9f ff ff` spends the same 80 W and is `Malformed` at offset 2. The empty indefinite string `5f ff` takes node 20, frame capacity 20, break 20, trailing 20 = 80 W, 512 request bytes.|
|Child cursor|For `81 00`, construction is kind 20 plus empty path terminal 20 = 40 W; child advance is scan 20, cursor path terminal 20, path capacity 20, append 20 = 80 W; End is 20 W and a repeated End adds nothing. For `a1 01 00`, `entries` is the same 40 W, one `next_entry` is the key's 80 W and then the value's 80 W, and End is 20 W. Compare cursor lane usage across construction, first advance and terminal advance separately.|
|Substituted lane|Advance the `81 00` cursor, a payload cursor and a builder with another account's lane: each returns `Unsupported(account-lane)`, both accounts keep their usage, and the next advance with the bound lane yields the item it would have yielded. After a real allowance refusal, repeated advances lend the same stored failure and `into_failure` moves it.|
|Path copy|Read `81 a2 00 00 00 81 d8 64 81 00` and copy the paths of the root, of the map at `Array(0)`, of the tag's array at `Array(0), MapValue(1), Array(0), TagChild` and of its member one step further; `MapValue(1)` is the value of the second of two equal keys. Empty path terminal 20 W; one step capacity 20 + copy 20 + terminal 20 = 60 W; four steps 20+80+20 = 120 W; five steps 20+80+20+80+20+20 = 240 W, with capacities 128 then 256 bytes, 384 requested in all. Compare the per-slot move events. A coordinate beyond eight magnitude octets is reached only through a crate-private constructor in the same test module.|
|Payload pages|For `59 04 01` followed by 1,025 octets: two page deliveries `120+120` and End 20 = 260 W for iteration alone, after the 20-W setup; compare the cursor lane's usage delta and the three delivery/End events. Equal bytes in one slice or split across native segments take the same trace, and opaque page checks inspect no payload octets.|
|Source pages|`EncodedInput::chunks` over an empty source: setup 20 + End 20 = 40 W; over one page: setup 20 + page 120 + End 20 = 160 W; over 1,025 octets: setup 20 + 120 + 120 + End 20 = 280 W. Another split across native segments changes no admission, the pieces concatenate to the source, and a repeated End adds nothing.|
|Text extent|At the root, `63 61 c3 a9`: kind 20 + extent capacity 20 + empty-path terminal 20 = 60 W. `7f 62 68 69 61 21 ff` adds two chunk checks 40 and break 20, total 120 W. `7f 60 61 61 62 c3 a9 ff`, with an empty chunk and a split before the two-octet scalar, adds three chunk checks and the break, total 140 W. Each extent is 3 octets, as is that of an owned copy at 60 W, and a second call repeats its charge. `7f 61 c3 61 a9 ff`, located at offset 2, the refused chunk's payload origin, and the unterminated `7f 61 61` are `Malformed` in `read_faithful`, so no extent exists.|
|Materialization|`copy_owned` on `00`: builder setup 20, source node 20, builder scalar 20, value capacity 20, completion 20 = 100 W, 128 request bytes. On `81 00`: builder setup 20, source array 20, source frame 20, builder begin 20, value capacity 20, builder frame 20, path capacity 20, append 20, source scalar 20, builder scalar 20, builder end 20, completion 20 = 240 W, 512+128+512+128 = 1,280 request bytes; compare the two frame requests separately. On `59 08 00` followed by 2,048 octets `00`, the five actions of `00` and two pairs of page capacity 20 and copy block 20 = 180 W, 2,176 request bytes, equally when the input is split across native segments. On `5f 41 00 59 07 ff` followed by 2,047 octets `00` and `ff`, the source string's frame capacity, two chunk checks and the break add 80 W, 260 W in all with 2,688 request bytes.|
|Sink refusal|Writing the value of `a2 01 00 01 01` through `CodecSink::for_slice`: map node 20, encoding block 40, frame capacity 20, four item nodes 80 = 160 W, 512 request bytes. Over four octets the fifth requested write refuses as `Account` with class `Storage` and phase `codec.write.slice`, `accepted()` is four, the slice holds `a2 01 00 01` and no `Written` results; over five octets the same 160 W yield `Written` with five octets. Writing the value of `19 01 00` over two octets takes node 20 + encoding block 40 = 60 W, accepts the part of its one write that fits, `19 01`, and refuses the same way. No allocation-fault injection takes part.|
|Segmented output|Writing the value of `81 00` through `CodecSink::for_segments` on an empty `SegmentedOutput`: array node 20, page capacity 20, encoding block 40, frame capacity 20, scalar node 20 = 120 W, 1,536 request bytes; `SegmentedOutput::input` then reads back as `81 00` with no request for the source.|
|Segmented input|`read_faithful_input` on `82 62 c3 a9 19 01 00`, as one slice and, through a crate-private segment constructor in the test module, split inside the two-octet scalar, inside the wide head and into one-octet segments: 200 W, 640 request bytes, equal child paths and equal `same_source` each time, with `contiguous` `None` for the split forms. Empty input, the split truncation `82 62 c3 a9 19 01`, the split malformed text `62 c3 28`, located at its payload origin 1, and trailing octets refuse at the same offset and prefix as their slices. A `compile_fail` case rejects writing to the output while its `input` loan lives.|
|Source and presentation equality|`same_source` on two separate `01` inputs: length 20 + block 20 = 40 W, true; on `01` and `18 01`: length 20 W, false. `same_presentation` on those last two: kind 20 + scalar 20 = 40 W, true; on text `61 41` and bytes `41 41`: kind 20 W, false. On two `80`: kind 20 + paired frame 20 + joint end 20 = 60 W, 512 request bytes; on two `81 00`: 20 + 20 + child kind 20 + child data 20 + 20 = 100 W, 512 request bytes. On `c1 00` and `c2 00`: kind 20 + tag number 20 = 40 W, false, with no frame request.|
|Faithful distinctions|Read `a5 61 74 61 41 61 62 41 41 61 6e f9 7e 01 61 75 d9 03 e8 00 61 64 c4 82 20 01`: 880 W, 640 request bytes, depth 4. Retain producer key order `t,b,n,u,d`, text and bytes with equal octets as different kinds, the exact NaN bits, unknown tag 1000 and the decimal pair, then compare owned and borrowed presentation.|
|Repeated keys|`a2 01 00 01 01` reads in 240 W, 640 request bytes, and retains both map entries and their ordinals; `a2 01 00 02 01` is a distinct-key neighbour with the same charge. An upper unique-key check is a separate refusal.|
|Builder events|A new builder finished at once: setup 20 + completion 20 = 40 W, `MissingRoot`. One scalar: setup 20, event 20, value capacity 20, completion 20 = 80 W, 128 request bytes. Counted from setup, `Scalar(Null), Scalar(Null)` refuses the second event as `MultipleRoots` at 80 W, `BeginMap, Scalar(Unsigned(1)), EndMap` the end as `UnpairedKey` at 120 W, `BeginTag(1), EndTag` the end as `MissingTagChild` at 100 W, a first `EndArray` as `UnexpectedEnd` at 40 W, and `BeginArray` with `finish` as `UnclosedItem` at 100 W; each is `Malformed` with no offset and returns no `NativeValue`. `BeginMap, Scalar(Unsigned(1)), Scalar(Unsigned(0)), EndMap` completes in setup 20, begin 20 with value and frame capacity 40, key 20, value 20 with pair capacity 20, end 20 and completion 20 = 180 W, 896 request bytes, and writes `a1 01 00`. Compare the lent failure after a further push and the moved failure from `finish`.|
|Indefinite source|`9f 7f 61 61 61 62 ff 18 01 ff` reads in 320 W, 640 request bytes, as an array containing text `ab` and an over-wide ordinary one; faithful owned emission is `82 62 61 62 01`. `same_presentation` holds between the source and the re-read output in 220 W, 512 request bytes, of which the source string's two chunks and break are 60 W, and `same_source` does not hold.|
|Sizing walk|Writing the borrowed root of `9f ff` to a slice: sizing array 20, frame capacity 20, size-record capacity 20, break 20 = 80 W, then record access 20, node 20, encoding block 40, frame capacity 20 = 100 W; 180 W in all, 1,152 request bytes, output `80`. The borrowed `5f ff` takes the same 80 W of sizing, its string frame included, and record access 20, node 20, encoding block 40 = 80 W; 160 W in all, 640 request bytes, output `40`. `9f 9f ff ff` sizes both arrays in one walk of 120 W and emits `81 80` in 140 W, 260 W in all with 1,152 request bytes. The owned copy of each writes the same octets with no sizing action.|
|Backing precedence|`7b 7f ff ff ff ff ff ff ff` has no declared text payload: its head node's 20 W complete the backing check, which is `Malformed` at offset 9 with no capacity request; a 19-W ceiling refuses that node instead, with no malformed finding. `9b 7f ff ff ff ff ff ff ff 00` has only one actual child and is `Malformed` with no request beyond the first 512-byte frame and 128-byte path capacities.|
|Deep disposal|50,000 repetitions of `81 d8 64` followed by `00` read in 10,062,000 W with 41,942,400 request bytes at depth 100,001, under an explicit bounded allowance that admits them and under explicit unbounded selection. The value is then copied, compared and disposed with explicit frames; disposing plain nodes adds no debit, and a one-short read yields no completed value.|
|Incremental input|`BorrowedDecoder` over `81 00`, its first octet pushed, then the same offset again, then finished: setup 60, page 160, End 60 and the grammar's 120 = 400 W, 1,792 request bytes; another split changes neither. `OwnedDecoder` on the same octets: setup 60, page 160, unknown End 160, the grammar's 120, and the builder's setup 20, begin 20, value capacity 20, frame capacity 20, scalar 20, end 20 and completion 20 = 640 W, 2,432 request bytes. With the nonprogress bound set to two, the second empty push is `ActionEnded`. A truncated head and trailing bytes are refusing neighbours, and a failed push lends its stored failure to each later push.|

**Caveat (Evidence limits)** · `cav:cbor:native-guide-evidence-limits` Shared account probes and literal vectors can check the logical account and returned resident outcomes. They cannot establish a host allocation recovery protocol, which is outside the library contract, or qualify an external adapter. Actual code and selected tests remain implementation evidence (`cav:practice:mock-evidence`), (`inv:execution:deployment-remains-supplied-by-the-consumer`).

**Caveat (Further tests)** · `cav:cbor:native-guide-backlog` For the faithful value change in `pn-cbor-serde`, exhaustive half, single and double bit enumeration through read, copy and write, and broad randomized chunk partitions of indefinite strings and containers, can be proposed in the existing testing backlog. They could reveal a missed bit-preservation case or a partition-sensitive frame error, while the selected NaN-payload, indefinite and deep vectors witness only their named paths. They lie outside the focused floor because each widens a property that a selected literal case already witnesses on a representative path. Their trigger is a new scalar route, a frame-walk change or a focused failure, and their owner is the `pn-cbor-serde` package owner. They replace none of the required literal, account, sink-refusal or iterative-disposal controls (`def:testing:deferred-test`), (`cav:cbor:native-values-test-backlog`).

## Verification and integration · `sec:cbor:native-guide-integration`

**Procedure (Code checks)** · `alg:cbor:native-guide-verification` On a built code tree, from the repository root with the admitted nightly toolchain and offline locked graph, run `cargo +nightly test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --lib --tests --offline --locked --profile gate` and the same selection with `--release` in place of `--profile gate`; because `--lib --tests` selects no doctest, run `cargo +nightly test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --doc --offline --locked --profile gate` for the view lifetime `compile_fail` case. A source change also runs the whole entry `ci/check.sh`, whose steps for this package are `lint-cbor-bare`, `lint-cbor-alloc-bare`, `lint-cbor-value`, `lint-cbor-serde`, `lint-cbor-alloc`, `lint-cbor-derive`, `test-cbor-serde-only`, `test-cbor-profiles`, `test-cbor-account` and `test-cbor-profiles-release`. Its workspace steps `clippy-all-features-gate` and `clippy-all-features-release` lint the package in both profiles, so a profile-dependent expectation needs both; no step lints an isolated codec feature in release (`alg:testing:tools-profile-expectations`). This guide claims no executed code check (`impl:cbor:native-values-entry`), (`tab:testing:shared-support-commands`), (`tab:testing:cargo-lower`), (`dec:testing:shared-features`), (`rule:practice:documentation-verification`).

**Decision (Joins)** · `dec:cbor:native-guide-joins` The faithful core consumes the account and grammar provider; deterministic typing consumes this native surface. Document binding and admitted external adapters retain their own contracts. The resident borrowed and segmented paths need no external source adapter (`dec:cbor:native-values-faithful-delivery`), (`dec:cbor:native-values-segmented-input`).

## Integration requests · `sec:cbor:native-guide-requests`

**Procedure (Package integration)** · `alg:cbor:native-guide-package-request` The faithful change declares `pub mod native;` in `packages/cbor-serde/src/value.rs`; the package integration owner declares the decode and encode leaves under `value` and adds no crate-root re-export. In `src/grammar.rs` the same owner replaces the `transport: bool` parameter of `read_head_with`, `item_head` and `read_major_seven` with a crate-private head policy that keeps the canonical and transport behaviors for every present caller and adds, under `feature = "value"`, a faithful policy: it admits over-wide arguments, indefinite major types 2 to 5, every tag and every float width, and returns the received float width and bits as `FloatBits` without normalization or a shortest-width check; the native frame walk accepts a break only inside an indefinite frame. The deterministic provider extends the same native carrier with profile variants and adds the exact numeric accessors; no second carrier, codec package or CDDL or GraphQL dependency is introduced (`dec:cbor:native-values-owner`), (`impl:cbor:native-values-codec-reuse`), (`impl:cbor:native-values-profile-reuse`), (`dec:cbor:deterministic-codecs-package-request`).

**Procedure (Test integration)** · `alg:cbor:native-guide-shared-request` The codec test owner adds the faithful cases to `packages/cbor-serde/tests/codec.rs` and `tests/validation.rs`, and the account cases to `src/decode/budget_tests.rs`, `src/encode/budget_tests.rs` and `src/value/budget/tests.rs`, using the package's `AccountProbe` with account observations beside each resident vector. The package root owner adds the lifetime check as a `value` gated `compile_fail` doctest in `src/lib.rs` with one compiling neighbour. The testing index owner records those files when their cases exist, grounded in (`verif:cbor:native-values-faithful-controls`), (`verif:cbor:native-values-backing-controls`), (`verif:cbor:native-values-path-custody`) and (`verif:cbor:native-values-complete-traces`), and the entry owner keeps the codec feature selections of (`alg:cbor:native-guide-verification`) (`dec:testing:shared-features`), (`rule:testing:shared-file-owner`).

## Compatibility and remaining conditions · `sec:cbor:native-guide-open`

**Argument (Compatibility)** · `arg:cbor:native-guide-compatibility` Native faithful names are distinct from older canonical `Value` paths; an old sorted or normalized route establishes neither faithful source preservation nor the selected deterministic profile. Compatibility promises begin at stable release (`dec:transport:stable-identities`), (`inv:compatibility:each-library-identifier-keeps-one-meaning`).

**Open Question (Owner lifetime)** · `open:cbor:native-guide-owner-lifetime` Plain values, paths, text extents, cursors, codec plans and segmented memory output need no account loan or close to dispose. A retained actual obligation uses the borrowed or owned form fixed by Accounting and exposes its original borrowed cause and any distinct closing cause; the owned form uses direct `Context::into_owned` setup (`dec:execution:account-retained-binding`), (`dec:execution:account-owned-provider`), (`sig:execution:account-retained-return-interface`). Unresolved: qualification of the owned provider for an actual outliving obligation. Settles with (`open:execution:account-owned-promotion`). Unresolved: retained owner compile and closing evidence for that obligation. Settles with (`open:execution:account-retained-owner-lifetime`).

**Open Question (Numeric integration)** · `open:cbor:native-guide-numeric-accessors` The manual selected plan and the exact numeric accessors have their declarations, refusals and results here. Unresolved: generated and runtime adapter evidence for selected plan handoff. Settles with (`open:cbor:native-values-typing-integration`).

**Open Question (External adapters)** · `open:cbor:native-guide-adapters` Unresolved: admitted external source and sink constructors and their declared transfer and real closing traces. Settles with (`open:cbor:native-values-adapter-readiness`). Unresolved: document retained-input owner binding for native segmented checking. Settles with (`open:cbor:native-values-document-input`).

**Caveat (Build boundary)** · `cav:cbor:native-guide-examination` Resident reading, owned building and copying, comparison, cursors, text extent, segmented input/output and faithful writing have declared interfaces, action traces and local account controls. A literal total stands here for reading, navigation, path copies, payload and source pages, text extents, building, copying, comparing, both incremental decoders, definite writing and the sizing walk. None stands here for a complete exact numeric accessor; its actions follow in the order of (`sig:cbor:native-guide-exact-accessors`). The generic map lookup has a trace and no declared entry (`dec:cbor:native-values-lookup`). External adapters and generated plan handoff depend on their separately labelled providers; code readiness follows its own build and selected check results (`rule:practice:documentation-verification`).
