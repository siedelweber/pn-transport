# SDL model and shared lexical facilities · `guide:sdlserde:model-lexer`

**Abstract (Buildable boundary)** · `abst:sdlserde:model-lexer-scope` This guide specifies the `pn-sdl-serde` ordered SDL model, source evidence, resource facade and shared GraphQL lexer, together with the common-account binding in `pn-graphql-cbor`. Native Serde conversion, the V0 printer and executable grammar are separate facilities. The lexical and model boundary follows (`dec:sdlserde:ownership`), (`impl:sdlserde:production`), (`def:practice:document-stages`), (`dec:transport:stable-identities`).

## Interface contract · `sec:sdlserde:model-lexer-interface`

**Decision (Contract status and consumers)** · `dec:sdlserde:model-lexer-contract-status` The declarations in this guide that render a design contract or a detail delegated to the guide are frozen here, including the owning component store under (`dec:sdlserde:component-store`). A signature with provider-associated parameter types freezes its name, parameter roles and order, and result class. Provider qualification and Unicode interpretation are recorded in the open conditions below. `pn-graphql-cbor`'s executable parser consumes `lexical`, the SDL Serde facility consumes model, source, resources and lexical, and the rules and checked-view facilities consume typed SDL roots and exact source evidence (`dec:transport:component-guide-boundary`), (`dec:sdlserde:shared-reader-output`), (`assum:sdlserde:neighbour-owners`).

**Signature (Feature and module surface)** · `sig:sdlserde:guide-modules` The `pn_sdl_serde` crate has no feature switch on its model, `lexical`, `source`, `resources` or `error` modules. The design's public `serde` module and its Serde dependency arrive with the later native text facility, which owns their manifest request; the design specifies no feature gate for that module, and this facility adds no context-free `Deserialize` or text printer. The public modules this facility delivers are `model`, `lexical`, `source`, `resources` and `error`, with no crate-root re-exports, so callers import `pn_sdl_serde::lexical::LanguageEdition` and the other declarations by their module path. The owner-local `test_support` module exists only under the explicit, non-default `test-support` feature of (`def:testing:shared-events`). `pn_graphql_cbor::sdl_resources` is crate-visible and its constructor authority remains with the operation that holds the common account (`dec:sdlserde:ownership`), (`dec:sdlserde:serde-entry`), (`assum:sdlserde:resource-handoff`), (`dec:testing:shared-features`).

**Listing (Source and lexical declarations)** · `listing:sdlserde:guide-lexical-signatures` These declarations expose exact raw byte spans and one logical unconsumed token occurrence. `Span` and `SourceId` are `pn-sdl-serde` types; a consumer with its own span maps from this one. `SourceId` privately holds the local `Anchor` of (`listing:sdlserde:guide-resource-signatures`), has no public constructor or field, and `same_owner` admits one 20-W owner-comparison action before comparing retained allocations. A holder comparing two spans first uses `same_owner` on their source anchors, then compares checked start and end offsets; it cannot derive infallible equality for a type containing `SourceId`. A distinct intake admits one 20-W node/owner action followed by one 20-W capacity action for its 128-logical-byte anchor, then constructs the local shared owner directly with safe `Rc::new`. Each presentable span retains that same anchor without a new action. The anchor is plain memory: reference-count transitions and ordinary disposal add no charge, closing ticket or account loan. Reborrowing or `OwnedSource::copy_in` preserves it; equal bytes do not establish identity. The local owner has no allocation-refusal or contention-retry result. A replacement provider with an actual bounded contention action fixes its positive finite attempts parameter before admission; its final unsuccessful attempt ends without issuing a handle. `Source::borrowed` does not validate bytes; `Lexer` validates them as it scans, preserving the first reached returned failure. `OwnedSource::copy_in` admits its byte capacity and copy run before releasing the caller's borrow; its result is generic over the copied backing, not the lane-borrowing `Resources` adapter (`dec:sdlserde:source-identity`), (`dec:sdlserde:resource-binding`), (`def:sdlserde:source-evidence`), (`def:sdlserde:account-schedule`), (`tab:execution:account-finite-families`).

```rust
// pn_sdl_serde::source
#[derive(Clone, Debug)]
pub struct SourceId { anchor: crate::resources::Anchor }
impl SourceId {
    pub fn same_owner<R: Resources>(&self, other: &Self, session: &Session<R>)
        -> Result<bool, Error<R::Stop>>;
}
#[derive(Clone, Debug)]
pub struct Span { pub source: SourceId, pub start: usize, pub end: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position { pub line: usize, pub column: usize }
// Debug is written by hand and prints the source length, not its bytes.
#[derive(Clone)]
pub struct Source<'src> { bytes: &'src [u8], id: SourceId }
impl<'src> Source<'src> {
    pub fn borrowed<R: Resources>(bytes: &'src [u8], session: &Session<R>)
        -> Result<Self, Error<R::Stop>>;
    pub fn bytes(&self) -> &'src [u8];
    pub fn id(&self) -> SourceId;
    pub fn position<R: Resources>(&self, offset: usize, session: &Session<R>)
        -> Result<Position, Error<R::Stop>>;
}
pub struct OwnedSource<B = ()> { backing: B, id: SourceId }
impl<B: crate::resources::SourceBacking> OwnedSource<B> {
    pub fn source(&self) -> Source<'_>;
}
impl OwnedSource<()> {
    pub fn copy_in<R: Resources>(source: Source<'_>, session: &Session<R>)
        -> Result<OwnedSource<R::CopiedSource>, Error<R::Stop>>;
}
// pn_sdl_serde::lexical
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LanguageEdition { October2021 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Punctuator { Bang, Dollar, Ampersand, LeftParen, RightParen, Spread,
    Colon, Equals, At, LeftBracket, RightBracket, LeftBrace, Pipe, RightBrace }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind { Name, Int, Float, QuotedString, BlockString,
    Punctuator(Punctuator), End }
// Debug is written by hand and prints the kind and span, not the raw bytes.
#[derive(Clone)]
pub struct Token<'src> { pub kind: TokenKind, pub span: Span,
    pub raw: &'src [u8] }
pub struct Lexer<'src, 'op, R: Resources> { /* private cursor, logical token descriptor, grammar-frame and type-spine sequences */ }
impl<'src, 'op, R: Resources> Lexer<'src, 'op, R> {
    pub fn new(source: Source<'src>, language: LanguageEdition,
        session: &'op Session<R>) -> Self;
    pub fn next_token(&mut self) -> Result<Token<'src>, Error<R::Stop>>;
    pub fn peek_token(&mut self) -> Result<Token<'src>, Error<R::Stop>>;
}
pub fn decode_string<'src, 'op, R: Resources>(token: Token<'src>,
    session: &'op Session<R>) -> Result<DecodedText<'src, R::Text>, Error<R::Stop>>;
```

**Signature (Shared production target)** · `sig:sdlserde:guide-production-target` The shared readers deliver ordered typed events, decoded leaves and original SDL spans to a caller-supplied target; they do not construct an intermediate SDL component. `ProductionTarget` is the push protocol that the executable parser's flat syntax store implements; the native SDL deserializer's shallow event adapter pulls the same events from `ProductionReader`, one event per step. `begin` starts a private production, `accept` admits target storage before recording each event, and the matching `finish_*` returns the completed result only after the whole production. `abort` disposes plain incomplete storage and settles only an actual provider obligation already admitted; it cannot replace the original stop. `LocatedProductionEvent::span` is relative to the original `Source`: a leaf carries its token span, a completed production's End carries its full span, and absent optional productions have a checked zero-width position. The parser owns target adapters; replacement of old lexical call sites belongs to compatibility migration (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`), (`def:sdlserde:lexical-handoff`).

**Listing (Shared reader declarations)** · `listing:sdlserde:guide-production-target` Source and target borrows remain live across the explicit continuation stack; `parse_type_reference` and `parse_constant` stop before the next delimiter, leave it as the cursor's logical unconsumed occurrence, and return no coordinate on lexical, target or account failure. On a returned failure after `begin`, the reader calls the target's `abort` once before returning the first reached cause. `ProductionReader` is the resumable machine both readers drive: `new` allocates nothing, each `next_event` returns the next located event in order or, once, `None` after the production's final End with the following delimiter unconsumed. Its frames and type spine occupy the two sequences that the cursor keeps for its operation, so their capacity is admitted as they grow and stays available to the next production (`dec:sdlserde:storage`). A failure or `None` leaves it spent; `abort` disposes its plain frames and settles only a separately admitted real obligation. The native SDL deserializer calls `next_event` once per shallow event it serves, so it holds no buffered copy of a constant (`dec:sdlserde:shared-reader-output`), (`dec:sdlserde:token-occurrences`), (`alg:sdlserde:deserialize`), (`alg:sdlserde:type-lookahead`).

```rust
// pn_sdl_serde::lexical
use crate::error::Error;
use crate::model::{FlagRole, ListRole, OptionalRole, Production, TextRole};
use crate::resources::{Resources, Session};
use crate::source::Span;
pub enum ProductionEvent<'src, T> {
    Begin(Production), BeginList(ListRole), BeginPresent(OptionalRole),
    Absent(OptionalRole), Text(TextRole, DecodedText<'src, T>),
    Flag(FlagRole, bool), End(Production),
}
pub struct LocatedProductionEvent<'src, T> {
    pub event: ProductionEvent<'src, T>, pub span: Span,
}
pub trait ProductionTarget<'src, R: Resources> {
    type TypeOutput;
    type ConstOutput;
    fn begin(&mut self, root: Production, session: &Session<R>)
        -> Result<(), Error<R::Stop>>;
    fn accept(&mut self, event: LocatedProductionEvent<'src, R::Text>,
        session: &Session<R>) -> Result<(), Error<R::Stop>>;
    fn finish_type(&mut self, session: &Session<R>)
        -> Result<Self::TypeOutput, Error<R::Stop>>;
    fn finish_constant(&mut self, session: &Session<R>)
        -> Result<Self::ConstOutput, Error<R::Stop>>;
    fn abort(&mut self);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderRoot { TypeReference, Constant }
pub struct ProductionReader<'src, R: Resources> { /* root and position within the open production */ }
impl<'src, R: Resources> ProductionReader<'src, R> {
    pub fn new(root: ReaderRoot) -> Self;
    pub fn next_event<'op>(&mut self, cursor: &mut Lexer<'src, 'op, R>,
        session: &'op Session<R>)
        -> Result<Option<LocatedProductionEvent<'src, R::Text>>, Error<R::Stop>>;
    pub fn abort(&mut self);
}
pub fn parse_type_reference<'src, 'op, R, T>(
    cursor: &mut Lexer<'src, 'op, R>, target: &mut T, session: &'op Session<R>,
) -> Result<T::TypeOutput, Error<R::Stop>>
where R: Resources, T: ProductionTarget<'src, R>;
pub fn parse_constant<'src, 'op, R, T>(
    cursor: &mut Lexer<'src, 'op, R>, target: &mut T, session: &'op Session<R>,
) -> Result<T::ConstOutput, Error<R::Stop>>
where R: Resources, T: ProductionTarget<'src, R>;
```

**Signature (Model coordinates and roots)** · `sig:sdlserde:guide-model` The types below expose an ordered store by typed coordinates and are frozen. A coordinate pairs a typed index with the store's opaque retained owner anchor. The builder issues that anchor before its first record: one 20-W node/owner action followed by one 20-W capacity action for 128 logical bytes; finishing transfers it, while copying or independently building a store issues another. `SdlDocument::root` admits the 20-W owner comparison before its separately requested checked-slot action and refuses a foreign coordinate with `ModelShape`; source and store anchors have distinct types. `RootRef<'a, S>` borrows a typed root and its backing store together, exactly as (`sig:sdlserde:root-api`) writes it: `SdlDocument` holds `'src` only in shared-borrow positions, so it is covariant in `'src` and a `&'a SdlDocument<'src, S>` coerces to `&'a SdlDocument<'a, S>`. The private layout keeps that covariance. Root, iteration, cursor, span, equality and copy operations take any `R: Resources`, so a model built under one provider can be written or compared under another. An SDL value never owns recursively nested children, and generated roots have no fabricated source span (`dec:sdlserde:source-identity`), (`def:sdlserde:document-model`), (`def:sdlserde:occurrences`), (`def:sdlserde:equality`).

**Signature (Builder input and views)** · `sig:sdlserde:guide-builder` The builder renders (`alg:sdlserde:model-builder`) as one typed input grammar and is frozen. A caller opens a production with `begin`, a list with `begin_list` and a present optional production with `begin_present`, records an absent one with `set_absent`, supplies text and flags with `set_text`, `set_text_copied` and `set_flag`, adds a name or location occurrence inside a list with `push_text` or `push_text_copied`, adds an explicit accounted copy of an existing occurrence with `push_copy`, and closes the innermost frame with `end`. The productions, roles and their order are the inventory of (`tab:sdlserde:definitions`) and (`tab:sdlserde:supporting-model`) in the grammar field order of (`tab:sdlserde:event-fields`). A borrowed `set_text` keeps an unchanged source slice for `'src`; a copied form admits storage and copies before returning. `new` and each consuming finish admit one 20-W node. Each call admits one 20-W builder action for every shallow event it records, which includes installing or completing that event's record, before checking or copying content, and refuses a field out of order, an empty required block, a bare extension, NonNull directly inside NonNull or a keyword enum value with `ModelShape`; `end` returns the typed coordinate of a closed production that has one. Reading uses the same vocabulary: `RootRef::cursor` yields `ModelEvent` values in grammar field order, and `skip` passes a whole production through its matching-end coordinate without visiting its children. Structural equality accesses the left and then the right event at 20 W each. It then compares variant, the applicable kind or role, and Boolean data as separate 20-W scalar actions, stopping at a difference. Text instead compares its lengths at their whole `comparison_cost` and, only when they are equal, unsigned octets from the start until a difference, admitting each next 20-W logical block in full before its first octet; a mismatch retains that block's charge. At the end of the stream each side admits one 20-W terminal action, left then right, and the second compares the terminal states. `try_clone_in` uses the same flat order; no derived recursive `PartialEq`, `Clone`, `Hash` or `Debug` walks a model (`dec:sdlserde:operation-order`), (`def:sdlserde:equality`), (`def:execution:account-primitive-blocks`).

**Listing (Model declarations)** · `listing:sdlserde:guide-model-signatures` The store holds one record per Begin, Text, Flag or Absent event, where a list or present optional production is a Begin; End completes the matching end of its Begin record and adds no record. Stored text is either a source borrow or admitted owned text; private record layout and range indices are not public ABI. `StoredText::Borrowed` points to the parallel source-lifetime borrow held by the document or component owner at that record index; that physical sidecar is included in the record's fixed 128-logical-byte slot, with no separate logical capacity request or copy. `StoredText::Owned` names admitted octets in the model store. The builder retains borrowed leaves until it transfers the owner; a copied or transformed leaf enters the owned text store before its temporary source expires. The declarations shown are frozen. `SdlComponent` owns one Definition, TypeReference or ConstValue root in its own flat store with its store anchor and any actual source-custody authority. `Builder::finish_component(kind)` requires exactly one completed root of the requested category, valid ownership edges and no open frame; it neither makes an empty document nor a synthetic definition (`dec:sdlserde:component-store`), (`dec:sdlserde:serde-text-lifetimes`), (`dec:sdlserde:storage`), (`dec:sdlserde:source-identity`).

```rust
// pn_sdl_serde::model
pub struct SdlDocument<'src, S: ModelStore> { /* store and parallel borrowed leaves */ }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSlot { pub start: usize, pub len: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredText { Borrowed(usize), Owned(TextSlot) }
#[derive(Clone, Debug)]
pub enum StoredRecord {
    Begin { production: Production, parent: Option<usize>, end: usize },
    List { role: ListRole, end: usize },
    Present { role: OptionalRole, end: usize },
    Absent(OptionalRole),
    Text { role: TextRole, slot: StoredText },
    Flag { role: FlagRole, value: bool },
}
#[derive(Clone, Debug)]
pub struct StoreId { anchor: crate::resources::Anchor }
impl StoreId {
    pub fn same_owner<R: Resources>(&self, other: &Self, session: &Session<R>)
        -> Result<bool, Error<R::Stop>>;
}
#[derive(Clone, Debug)]
pub struct DefinitionRef { owner: StoreId, index: usize }
#[derive(Clone, Debug)]
pub struct FieldRef { owner: StoreId, index: usize }
#[derive(Clone, Debug)]
pub struct InputValueRef { owner: StoreId, index: usize }
#[derive(Clone, Debug)]
pub struct DirectiveRef { owner: StoreId, index: usize }
#[derive(Clone, Debug)]
pub struct ConstRef { owner: StoreId, index: usize }
#[derive(Clone, Debug)]
pub struct TypeRef { owner: StoreId, index: usize }
#[derive(Clone, Debug)]
pub enum Node { Document, Definition(DefinitionRef), Field(FieldRef),
    InputValue(InputValueRef), Directive(DirectiveRef), Const(ConstRef), Type(TypeRef) }
#[derive(Clone, Debug)]
pub enum RootAt { Document, Definition(DefinitionRef), TypeReference(TypeRef),
    ConstValue(ConstRef) }
// Clone, Copy and Debug are written by hand, with no bound on S.
pub struct RootRef<'a, S: ModelStore> { /* private borrow of the backing store and the root's record index */ }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionKind { Schema, Scalar, Object, Interface, Union, Enum,
    InputObject, Directive, SchemaExtension, ScalarExtension, ObjectExtension,
    InterfaceExtension, UnionExtension, EnumExtension, InputObjectExtension }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationKind { Query, Mutation, Subscription }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstKind { Int, Float, String, Boolean, Null, Enum, List, Object }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind { Named, List, NonNull }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Production { Document, Definition(DefinitionKind), RootMapping,
    FieldDefinition, InputValueDefinition, EnumValueDefinition,
    DirectiveApplication, Argument, TypeReference(TypeKind),
    ConstValue(ConstKind), ObjectField }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRole { Definitions, Directives, Roots, Implements, Fields,
    Members, Values, Arguments, Locations }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionalRole { Description, Fields, Members, Values, Arguments,
    Default, Roots }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole { Value, Name, Lexeme, Operation, Type, Location }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagRole { Repeatable, Value }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldRole { Production(Production), List(ListRole),
    Optional(OptionalRole), Text(TextRole), Flag(FlagRole) }
pub struct Builder<'src, 'op, R: Resources> { /* private open stack and store */ }
impl<'src, 'op, R: Resources> Builder<'src, 'op, R> {
    pub fn new(session: &'op Session<R>) -> Result<Self, Error<R::Stop>>;
    pub fn begin(&mut self, production: Production) -> Result<(), Error<R::Stop>>;
    pub fn begin_list(&mut self, role: ListRole) -> Result<(), Error<R::Stop>>;
    pub fn begin_present(&mut self, role: OptionalRole) -> Result<(), Error<R::Stop>>;
    pub fn set_absent(&mut self, role: OptionalRole) -> Result<(), Error<R::Stop>>;
    pub fn set_text(&mut self, role: TextRole, text: &'src str) -> Result<(), Error<R::Stop>>;
    pub fn set_text_copied(&mut self, role: TextRole, text: &str) -> Result<(), Error<R::Stop>>;
    pub fn set_flag(&mut self, role: FlagRole, value: bool) -> Result<(), Error<R::Stop>>;
    pub fn push_text(&mut self, role: TextRole, text: &'src str) -> Result<(), Error<R::Stop>>;
    pub fn push_text_copied(&mut self, role: TextRole, text: &str) -> Result<(), Error<R::Stop>>;
    pub fn push_copy<T: ModelStore>(&mut self, occurrence: RootRef<'_, T>)
        -> Result<Option<Node>, Error<R::Stop>>;
    pub fn end(&mut self) -> Result<Option<Node>, Error<R::Stop>>;
    pub fn finish_document(self) -> Result<SdlDocument<'src, R::Store>, Error<R::Stop>>;
    pub fn finish_component(self, kind: ComponentKind)
        -> Result<SdlComponent<'src, R::Store>, Error<R::Stop>>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentKind { Definition, TypeReference, ConstValue }
pub struct SdlComponent<'src, S: ModelStore> { /* one root and flat store */ }
impl<'src, S: ModelStore> SdlComponent<'src, S> {
    pub fn root(&self) -> RootRef<'_, S>;
}
impl<'src, S: ModelStore> SdlDocument<'src, S> {
    pub fn definitions(&self) -> DefinitionIter<'_, S>;
    pub fn root<R: Resources>(&self, at: RootAt, session: &Session<R>)
        -> Result<RootRef<'_, S>, Error<R::Stop>>;
    pub fn try_clone_in<R: Resources>(&self, session: &Session<R>)
        -> Result<SdlDocument<'src, R::Store>, Error<R::Stop>>;
}
pub struct DefinitionIter<'a, S: ModelStore> { /* private cursor */ }
impl<'a, S: ModelStore> DefinitionIter<'a, S> {
    pub fn next<R: Resources>(&mut self, session: &Session<R>)
        -> Result<Option<DefinitionRef>, Error<R::Stop>>;
}
// Debug is written by hand and prints no text; equality uses RootRef::equivalent_structure.
#[derive(Clone)]
pub enum ModelEvent<'a> { Begin(Production, Option<Node>), BeginList(ListRole),
    BeginPresent(OptionalRole), Absent(OptionalRole), Text(TextRole, &'a str),
    Flag(FlagRole, bool), End }
pub struct Cursor<'a, S: ModelStore> { /* private flat position and frame depth */ }
impl<'a, S: ModelStore> Cursor<'a, S> {
    pub fn next<R: Resources>(&mut self, session: &Session<R>)
        -> Result<Option<ModelEvent<'a>>, Error<R::Stop>>;
    pub fn skip<R: Resources>(&mut self, session: &Session<R>) -> Result<(), Error<R::Stop>>;
}
impl<'a, S: ModelStore> RootRef<'a, S> {
    pub fn at(self) -> RootAt;
    pub fn cursor(self) -> Cursor<'a, S>;
    pub fn equivalent_structure<T: ModelStore, R: Resources>(self, other: RootRef<'_, T>,
        session: &Session<R>) -> Result<bool, Error<R::Stop>>;
}
```

**Signature (Resource boundary)** · `sig:sdlserde:guide-resources` `Resources` supplies borrowing permits, logical reservations and the original `Stop`, with an owned `Closing` ticket only for an actual external or semantic obligation. `Session` binds the caller's selected lane for productive work; nested syntax calls forward that lane. It also retains the provider's `ResultRequirements`, which say for the document, component and text roles whether the returned result is `Plain`, keeps an actual obligation inside the account lifetime as `Scoped`, or needs authority beyond it as `Owned`. A plain resident binding selects `Plain` for all three, and reading them is included preflight (`def:sdlserde:session`). The rules-owned `AccountResources` accepts `&Lane<'_>`; a serial caller selects `LaneAccount::root` or, when a real retained obligation requires owned authority, `OwnedAccount::root_lane`. `Context` supplies setup and observation. `Stop` implements `Debug` for native Serde's error bound; plain `Text` and `Frozen` provide borrowed string and byte views with no accounting loan solely for disposal. `SourceId` and `StoreId` privately hold the leaf crate's directly constructed local `Anchor` in distinct typed domains. A provider acquires record, text, span and output capacities through the selected lane, while the leaf crate admits its separate syntax actions. Reservation start, backing acquisition or deterministic refusal, custody, and actual release completion remain distinct operations. A real `Closing` ticket survives the productive session, enlarges before extending its obligation, settles only prepaid work and, on a pending or failed consuming close, returns its resource and its ticket, whose `failure` lends the retained closing cause. Plain incomplete stores, token descriptors, anchors, relay records and resident output use included finite disposal; an actual source or external output obligation keeps its original close authority and separate failure cause. A returned failure yields no completed model or text (`assum:sdlserde:resource-handoff`), (`dec:sdlserde:resource-binding`), (`dec:sdlserde:source-identity`), (`dec:sdlserde:resident-storage`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-reservation-custody`).

**Listing (Resource declarations)** · `listing:sdlserde:guide-resource-signatures` These frozen declarations render the resource port's logical syntax actions. `Primitive` names a coarse action, quoted by its row of (`tab:execution:account-primitive-charges`): the six fixed variants and `AdapterDispatch` cost 20 W, the latter plus the provider's declared estimate; `ScanRun` costs 10 W, `CompareRun` and `CopyRun` 20 W, and `ValidateRun` and `EncodeRun` 40 W per block; `ObserveCancellation` costs 10 W. A lookup's terminal check is a `Candidate`. A data run takes one `admit` call per block, in order, and the caller starts that permit before touching the block's first octet (`def:execution:account-primitive-blocks`). `RunExtent::origin` is the block's offset from its run's origin and `octets` the checked logical length the block can touch, at most 1,024 and zero for an explicitly empty run; a lexical block, whose end only scanning finds, names the remaining source up to that limit, and an ordered slot move is one 128-octet block at its slot's offset. The complete quote of a data-natural operation uses normalized logical octet lengths once. No native limb count, physical call count or separate bookkeeping primitive is a price operand. `enter_depth` opens a logical scope whose guard is released on every exit; the proposed absolute depth is checked with the next node admission without a separate work charge. `StoredText` retains a source borrow or admitted `TextSlot`. `ModelStore` reads records and text under any provider's session; writes use the provider's own Store and admit its growth before returning a checked logical slot. `SpanRows` is plain leaf-owned row storage behind non-generic `SourceMap`; a provider's `push_span` calls `SpanRows::grow` with itself before inserting beyond capacity, and `grow` alone admits the replacement capacity and then each occupied slot's move through that provider before replacing backing. A checked request-layout refusal can be returned before attempting allocation, while failed memory supply has no returned outcome. `CloseQuote` names the role and retained logical extent of an actual external or semantic obligation, from which its provider supplies the finite declared close trace. `Reservation::failed` accepts a returned deterministic request or admitted adapter failure and retains prior genuine obligations. `settle_real_close` returns `NoObligation` for a plain reservation and distinct bookkeeping refusal for completed or in-progress settlement; `Stopped` carries the retained closing cause, not a new productive stop. `Output` owns provider `Sink` backing; `begin_output` admits one 20-W node for resident output, acquires no page and wraps the backing with `Output::new` without a second admission. Resident output uses 1,024-octet logical capacity pages and one encoding run from output origin, both admitted by its `Sink` and independent of append partitioning: each block's 20-W page precedes its 40-W encoding action. Resident `freeze` admits one 20-W node and performs no copy or scan (`alg:sdlserde:complete-output`). `Frozen` follows successful freeze. A copied source keeps raw bytes, including invalid UTF-8, until lexical inspection. Public declarations receive documentation and finite `Debug`; neither `Send` nor `Sync` is promised for the common local binding (`dec:sdlserde:resource-binding`), (`dec:sdlserde:storage`), (`def:sdlserde:account-schedule`), (`dec:execution:account-capability-limits`), (`dec:execution:account-host-allocation`).

```rust
// pn_sdl_serde::resources
// Debug is written by hand and prints no owner payload.
#[derive(Clone)]
pub struct Anchor { owner: std::rc::Rc<()> }
impl Anchor {
    pub(crate) fn new() -> Self;
    pub(crate) fn same_allocation(&self, other: &Self) -> bool;
}
impl core::fmt::Debug for Anchor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Anchor")
    }
}
pub trait SourceBacking: core::fmt::Debug {
    fn bytes(&self) -> &[u8];
}
pub trait OutputBacking {
    type Stop;
    type Frozen: AsRef<[u8]> + core::fmt::Debug;
    fn append(&mut self, bytes: &[u8]) -> Result<(), Self::Stop>;
    fn freeze(&mut self) -> Result<Self::Frozen, Self::Stop>;
    fn abort(&mut self) -> Result<(), Self::Stop>;
}
pub struct SpanRow { pub ordinal: usize, pub span: crate::source::Span }
pub struct SpanRows {
    rows: Vec<SpanRow>,
    capacity: usize,
}
impl SpanRows {
    pub const fn empty() -> Self;
    pub fn occupied(&self) -> usize;
    pub fn capacity(&self) -> usize;
    pub fn grow<R: Resources>(&mut self, capacity: usize, provider: &R)
        -> Result<(), crate::error::Error<R::Stop>>;
    pub fn try_push(&mut self, row: SpanRow) -> Result<(), SpanRow>;
    pub fn get(&self, ordinal: usize) -> Option<&crate::source::Span>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunExtent { pub origin: usize, pub octets: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive { Node, Candidate, OwnerCompare, ScalarCompare,
    SlotAccess, PreparedUse, ScanRun(RunExtent),
    CompareRun(RunExtent), CopyRun(RunExtent),
    ValidateRun(RunExtent), EncodeRun(RunExtent),
    NaturalCompare { left_octets: usize, right_octets: usize },
    AdapterDispatch, ObserveCancellation }
pub trait Admission { type Stop; fn start(self) -> Result<(), Self::Stop>; }
#[derive(Debug)]
pub enum BackingFailure<S> { Request(crate::error::HostFailure), Adapter(S) }
#[derive(Debug)]
pub enum CloseRequestFailure<S> { AlreadyCompleted, InProgress, NoObligation, Stopped(S) }
pub trait Resources {
    type Stop: core::fmt::Debug;
    type Store: ModelStore;
    type Text: AsRef<str> + core::fmt::Debug;
    type Frozen: AsRef<[u8]> + core::fmt::Debug;
    type CopiedSource: SourceBacking;
    type Sink: OutputBacking<Stop = Self::Stop, Frozen = Self::Frozen>;
    type Closing: Closing;
    type Reservation: Reservation<Stop = Self::Stop>;
    type Permit<'a>: Admission<Stop = Self::Stop> where Self: 'a;
    type Depth: DepthGuard;
    fn enter_depth(&self) -> Self::Depth;
    fn admit(&self, primitive: Primitive, proposed_depth: Option<usize>)
        -> Result<Self::Permit<'_>, Self::Stop>;
    fn hold_owned_close(&self, logical_cost: CloseQuote)
        -> Result<Self::Closing, crate::error::Error<Self::Stop>>;
    fn reserve_resource(&self, role: ResourceRole, logical_capacity: usize,
        close: Option<CloseQuote>) -> Result<Self::Reservation, crate::error::Error<Self::Stop>>;
    fn admit_custody(&self, role: ResourceRole, logical_capacity: usize,
        close: Option<CloseQuote>) -> Result<Self::Reservation, crate::error::Error<Self::Stop>>;
    fn new_store(&self) -> Result<Self::Store, crate::error::Error<Self::Stop>>;
    fn reserve_store(&self, store: &mut Self::Store, role: ResourceRole,
        logical_capacity: usize) -> Result<(), crate::error::Error<Self::Stop>>;
    fn push_record(&self, store: &mut Self::Store, role: ResourceRole,
        record: crate::model::StoredRecord)
        -> Result<usize, crate::error::Error<Self::Stop>>;
    fn push_text(&self, store: &mut Self::Store, text: &str)
        -> Result<crate::model::TextSlot, crate::error::Error<Self::Stop>>;
    fn copy_text(&self, text: &str) -> Result<Self::Text, crate::error::Error<Self::Stop>>;
    fn copy_source(&self, bytes: &[u8])
        -> Result<Self::CopiedSource, crate::error::Error<Self::Stop>>;
    fn push_span(&self, rows: &mut SpanRows, ordinal: usize,
        span: crate::source::Span) -> Result<(), crate::error::Error<Self::Stop>>;
    fn begin_output(&self) -> Result<Output<Self>, crate::error::Error<Self::Stop>>
        where Self: Sized;
}
pub trait DepthGuard { fn absolute(&self) -> usize; }
pub trait Closing {
    type Stop<'a> where Self: 'a;
    fn failure(&self) -> Option<Self::Stop<'_>>;
    fn enlarge(&mut self, quote: CloseQuote) -> Result<(), Self::Stop<'_>>;
    fn settle(&mut self, quote: CloseQuote) -> Result<(), Self::Stop<'_>>;
    fn close(self) -> Result<(), Self> where Self: Sized;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceRole { ModelRecords, OccurrenceSpans, ChildLists,
    FrameStack, ResidentText, CopiedSource, SourceAnchor, ModelAnchor,
    TokenDescriptor, FailureRelay, ResidentOutput, SourceCustody,
    ExternalOutput, SemanticClose }
pub struct CloseQuote { role: ResourceRole, retained_extent: usize }
impl CloseQuote {
    pub fn for_obligation(role: ResourceRole, retained_extent: usize)
        -> Result<Self, crate::error::HostFailure>;
    pub fn role(&self) -> ResourceRole;
    pub fn retained_extent(&self) -> usize;
}
pub trait Reservation {
    type Stop;
    fn start(&mut self) -> Result<(), Self::Stop>;
    fn acquired(&mut self) -> Result<(), Self::Stop>;
    fn failed(&mut self, cause: BackingFailure<Self::Stop>) -> Self::Stop;
    fn settle_real_close(&mut self) -> Result<(), CloseRequestFailure<Self::Stop>>;
}
pub trait ModelStore {
    fn record<R: Resources>(&self, role: ResourceRole, slot: usize,
        session: &Session<R>)
        -> Result<&crate::model::StoredRecord, crate::error::Error<R::Stop>>;
    fn text<R: Resources>(&self, slot: crate::model::TextSlot, session: &Session<R>)
        -> Result<&str, crate::error::Error<R::Stop>>;
}
pub struct Output<R: Resources> { sink: R::Sink, /* private spent flag */ }
impl<R: Resources> Output<R> {
    pub fn new(sink: R::Sink) -> Self;
    pub fn append(&mut self, bytes: &[u8]) -> Result<(), crate::error::Error<R::Stop>>;
    pub fn freeze(&mut self) -> Result<R::Frozen, crate::error::Error<R::Stop>>;
    pub fn abort(&mut self) -> Result<(), crate::error::Error<R::Stop>>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultCustody { Plain, Scoped, Owned }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultRequirements { pub document: ResultCustody,
    pub component: ResultCustody, pub text: ResultCustody }
pub struct Session<R: Resources> { provider: R, requirements: ResultRequirements }
impl<R: Resources> Session<R> {
    pub fn new(provider: R, requirements: ResultRequirements) -> Self;
    pub fn provider(&self) -> &R;
    pub fn requirements(&self) -> ResultRequirements;
}
```

**Signature (Rules-owned account receiver)** · `sig:sdlserde:guide-account-receiver` The rules-owned binding borrows the selected `Lane`, retaining its coordinate for every primitive, logical reservation and failure. A nested call forwards that lane; a forked call binds its selected child or continuation lane. A serial caller obtains `LaneAccount::root`; if an actual obligation must outlive the account loan, setup consumes `Context` directly into `OwnedAccount` and uses `root_lane`. Plain models, source anchors, copied source and resident text require no owned promotion solely for disposal. A matching borrowed-only lane returns `OwnerRequired` only before acquisition of an actual owned closing obligation. The binding forwards permits and reservation start, acquisition, custody and real close completion to the lane; its `Stop` borrows the original productive cause, while closing and reporting causes remain separate. Internal account borrows end before callbacks. The local lane and real owned ticket promise neither Send nor Sync (`dec:sdlserde:resource-binding`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-owned-closing`), (`listing:execution:account-capability-types`). Unresolved: qualification of the production binding and a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`).

**Listing (Account receiver declaration)** · `listing:sdlserde:guide-account-receiver` `AccountResources::new` creates no account and makes no logical reservation; it records the lane's current depth and starts with no level open. `enter_depth` raises the shared level, and its guard reports that level and restores the enclosing one when dropped, so siblings reuse a depth and a return lowers no recorded peak (`def:sdlserde:nesting`). The `Resources` implementation fixes `Stop` to the original account's borrowed `Stop<'account>`. `AccountStore`, `AccountText`, `AccountFrozen` and `AccountCopiedSource` own plain data without a closing lease or account lifetime; `AccountClosing` exists only for an actual provider obligation. `AccountSink` borrows the selected lane, because `Output::append` takes no session and the sink admits each block's capacity page, then its encoding, and the freeze node itself; admission permits and reservations remain scoped to the productive account loan. `OwnedSource<AccountCopiedSource>` is the parser's copied-source field and carries neither `'loan` nor `'account`. `AccountResources::admit` quotes the selected coarse action and forwards to `Lane::admit`, passing in the same permit an absolute depth equal to the recorded lane depth plus the proposed level, or plus the open level where none is proposed; no separate entry, exit, arithmetic or depth charge is added. `reserve_resource` and `admit_custody` forward the logical capacity and optional real close quote through the selected lane. The lane takes each close quote as a `HeldQuote`, which carries no depth, and a closing enlargement as the increase, not a new total (`listing:execution:account-capability-types`). `OwnerRequired` maps to `UnsupportedCapability { capability: "owned-closing" }` only for an actual obligation, while `Stopped` retains the bound account's original cause. `new_store`, `reserve_store`, `push_record`, `push_text`, `copy_text`, `copy_source`, `push_span` and `begin_output` admit their own logical actions. Plain returned results outlive the productive call without an accounting loan; genuine retained source or output authority uses `into_owned` only from an owned-backed lane and keeps its original settlement coordinate (`dec:sdlserde:resource-binding`), (`def:sdlserde:errors`), (`dec:execution:account-retained-binding`), (`dec:execution:account-owned-closing`), (`dec:execution:account-closing-transitions`).

```rust
// pn_graphql_cbor::sdl_resources
use pn_cbor_serde::account::{Count, Lane, OwnedClosingLease, Permit, Stop};
pub(crate) struct AccountResources<'loan, 'account> {
    lane: &'loan Lane<'account>,
    entry_depth: Count,
    level: std::rc::Rc<std::cell::Cell<usize>>,
}
impl<'loan, 'account> AccountResources<'loan, 'account> {
    pub(crate) fn new(lane: &'loan Lane<'account>) -> Self;
}
pub(crate) struct AccountStore { /* owned flat records and text */ }
pub(crate) struct AccountText { /* owned decoded text */ }
pub(crate) struct AccountFrozen { /* owned bytes */ }
pub(crate) struct AccountCopiedSource { /* owned raw bytes */ }
pub(crate) type ParserCopiedSource = pn_sdl_serde::source::OwnedSource<AccountCopiedSource>;
pub(crate) struct AccountClosing { lease: OwnedClosingLease }
pub(crate) struct AccountDepth { level: std::rc::Rc<std::cell::Cell<usize>>, enclosing: usize }
impl Drop for AccountDepth { fn drop(&mut self); }
impl pn_sdl_serde::resources::DepthGuard for AccountDepth {
    fn absolute(&self) -> usize;
}
pub(crate) struct AccountPermit<'account> { inner: Permit<'account> }
pub(crate) struct AccountReservation<'account> {
    /* reservation permit, pending backing or retained capacity on the selected lane */
}
pub(crate) struct AccountSink<'loan, 'account> {
    lane: &'loan Lane<'account>,
    /* output pages, encoding-run offset and any real abort authority */
}
impl<'loan, 'account> pn_sdl_serde::resources::Resources
    for AccountResources<'loan, 'account> {
    type Stop = Stop<'account>;
    type Store = AccountStore;
    type Text = AccountText;
    type Frozen = AccountFrozen;
    type CopiedSource = AccountCopiedSource;
    type Sink = AccountSink<'loan, 'account>;
    type Closing = AccountClosing;
    type Reservation = AccountReservation<'account>;
    type Permit<'a> = AccountPermit<'account> where Self: 'a;
    type Depth = AccountDepth;
    // Productive methods forward through self.lane; only real obligations retain close authority.
}
```

**Signature (Source and failure shape)** · `sig:sdlserde:guide-source-failure` A parsed root retains the original source and an occurrence span side table; a generated root has no such table. The design fixes the error classes and payload content; the Rust declarations below render them as typed failures. A returned source or model failure does not consume the caller's source bytes. Plain incomplete builder and decoder buffers receive ordinary included disposal; only an actual source or output obligation retains separate closing authority (`def:sdlserde:source-evidence`), (`def:sdlserde:errors`), (`dec:sdlserde:resident-storage`).

**Listing (Source and failure declarations)** · `listing:sdlserde:guide-source-failure-signatures` `Stop` is opaque to SDL; the account adapter preserves its original cause. `SourceMap::new` creates empty plain `SpanRows`; each `insert` calls its provider's `push_span`, which admits any growth, then one 20-W `SlotAccess` for the row, and only then calls `try_push`, which checks the ordinal and `start <= end` before appending. A parse inserts one row per emitted event, End included, in event order, after recognizing the event and before yielding it. Rows form a separate 128-logical-byte sequence with four slots on first insertion and doubling thereafter; each occupied replacement slot moves in increasing index order through one 20-W copy action. `Parsed::from_parts` takes completed model, retained source and map in that order, checks each span's source owner and `end <= source.bytes().len()`, then transfers them into one owner; this association is included bookkeeping per inserted row and adds no action (`def:sdlserde:account-schedule`). A failed check leaves actual earlier obligations with their authority while plain inputs dispose normally. `ParsedRoot` applies the same checks to a completed component. A failed check in `insert` or either `from_parts` returns `Source(SourceFailure { offset })` with the failing span's start offset. `HostFailure` carries `RequestLayout` decided before allocation or `IncompatibleBacking` found when checking already supplied backing, with its phase and available logical request extent; admitted adapter failure remains in `Stopped(Stop)`. A syntax failure carries an actual token kind or End, expected production or static token set, primary span and optional opener. An outside Serde event with no source span uses `UnsupportedSerdeShape(ProtocolFailure)`, with `InvalidEventOrder` in that protocol code. A model failure carries its coordinate and field role. `SerdeOperation::begin` observes cancellation once at 10 W after its preflights, then acquires one 128-logical-byte `FailureRelay` capacity action at 20 W before issuing participants, 30 W for a plain resident begin. Each generic-call outcome checks the relay tag once within its action's included control, with zero extra W, before accepting success; a swallowed sentinel cannot turn a retained typed failure into success. After participant borrows end, the owner disposes the plain relay and settles any separate real obligation (`dec:sdlserde:serde-operation`), (`def:sdlserde:errors`), (`dec:sdlserde:error-order`), (`def:sdlserde:source-evidence`), (`dec:sdlserde:storage`).

```rust
// pn_sdl_serde::source
pub struct Parsed<'src, S: ModelStore> { /* model, source and spans */ }
pub struct SourceMap { rows: crate::resources::SpanRows }
impl SourceMap {
    pub fn new() -> Self;
    pub fn insert<R: Resources>(&mut self, ordinal: usize, span: Span,
        session: &Session<R>) -> Result<(), Error<R::Stop>>;
}
impl<'src, S: ModelStore> Parsed<'src, S> {
    pub(crate) fn from_parts<R: Resources>(document: SdlDocument<'src, S>,
        source: Source<'src>, spans: SourceMap, session: &Session<R>)
        -> Result<Self, Error<R::Stop>>;
    pub fn document(&self) -> &SdlDocument<'src, S>;
    pub fn source(&self) -> Source<'src>;
    pub fn span<R: Resources>(&self, node: Node, session: &Session<R>)
        -> Result<Option<Span>, Error<R::Stop>>;
}
pub struct ParsedRoot<'src, S: ModelStore> { /* component, source and spans */ }
impl<'src, S: ModelStore> ParsedRoot<'src, S> {
    pub(crate) fn from_parts<R: Resources>(component: SdlComponent<'src, S>,
        source: Source<'src>, spans: SourceMap, session: &Session<R>)
        -> Result<Self, Error<R::Stop>>;
    pub fn root(&self) -> RootRef<'_, S>;
    pub fn source(&self) -> Source<'src>;
}
// pn_sdl_serde::lexical
pub enum DecodedText<'src, T> { Borrowed(&'src str), Owned(T) }
// pn_sdl_serde::error
#[derive(Debug)]
pub enum Error<Stop: core::fmt::Debug> {
    UnsupportedEdition, UnsupportedCapability { capability: &'static str },
    UnsupportedSerdeShape(ProtocolFailure),
    Lexical(SyntaxFailure), Syntax(SyntaxFailure), ModelShape(ModelFailure),
    Source(SourceFailure), Sink(SinkFailure), HostResource(HostFailure),
    Stopped(Stop),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxCode { InvalidUtf8, InvalidEscape, InvalidNumber,
    UnexpectedToken, UnexpectedEnd, EmptyProduction,
    TrailingInput }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolCode { UnsupportedShape, InvalidEventOrder }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtocolFailure { pub code: ProtocolCode,
    pub event_ordinal: Option<usize>, pub expected: Option<FieldRole> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected { pub production: Option<Production>,
    pub tokens: &'static [TokenKind] }
#[derive(Clone, Debug)]
pub struct SyntaxFailure { pub code: SyntaxCode, pub actual: Option<TokenKind>,
    pub expected: Expected, pub primary: Span, pub opener: Option<Span> }
#[derive(Clone, Debug)]
pub struct ModelFailure { pub occurrence: Node, pub role: FieldRole }
#[derive(Debug)]
pub struct SourceFailure { pub offset: usize }
#[derive(Debug)]
pub struct SinkFailure { pub offset: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostResourceCause { RequestLayout, IncompatibleBacking }
#[derive(Debug)]
pub struct HostFailure { pub cause: HostResourceCause,
    pub phase: &'static str, pub requested: Option<usize> }
```

**Argument (Ownership across failure)** · `arg:sdlserde:guide-failure-ownership` `Lexer::next_token` consumes only the prefix admitted by the serial trace and leaves its cursor at the first returned failure. First recognition charges its node, the scan of a nonempty ignored prefix and, except for End, its validation, then acquires one plain 128-logical-byte descriptor at 20 W. Every later peek at that unconsumed occurrence, and consumption of a peeked token, charges the 20-W prepared-use action, 20-W singleton candidate, 20-W owner comparison, 20-W language comparison and complete starting-offset `comparison_cost`, 100 W when the offset magnitude fits one block. A physical cache miss may reconstruct from retained source without another charged preparation. A fresh `next_token` recognizes and consumes once; repeated End remains the same terminal occurrence. A returned source-contract failure or ended action retains its actual source owner and yields no completed token. `Builder::finish_document` returns only after frames close and a definition exists; failed finish disposes plain incomplete storage without exposing a partial document. A bounded allowance is exhausted only when the next prescribed admission cannot fit and is refused; exact ceiling use alone does not stop work. After refusal, no new productive work starts in any lane or operation sharing that account; only real closing admitted before refusal and reserved exhaustion reporting proceed. Another account is unaffected (`dec:sdlserde:token-occurrences`), (`dec:sdlserde:error-order`), (`alg:sdlserde:model-builder`), (`def:execution:account-action-ending`), (`rule:execution:no-calls-after-exhaustion`).

**Signature (Owner-local test support)** · `sig:sdlserde:guide-test-support` The package supplies `pn_sdl_serde::test_support` under the non-default `test-support` feature. It repeats the accepted `Site`, `Event`, `EventKind`, `Trace`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` shapes and derives of (`def:testing:shared-events`), (`def:testing:shared-inspection`) and (`dec:testing:shared-derives`) with owner `pn-sdl-serde`; those spellings are settled by the testing guide. `SdlCase` holds one input and its expected ordered model events; `LexicalCase` holds one input and its expected token kinds and checked spans. `MeterRecorder` is the package-local recording `Resources` provider: `new` selects explicitly unbounded work, `with_work_ceiling` an explicit bounded work ceiling including zero, and `refuse_at` a refusal at one logical admission ordinal. `with_association_attempts` selects unbounded work with genuine contention: `Reservation::start` for its `SourceAnchor` capacity makes that many attempts, none of which progresses, and returns the ended cause; `association_attempts` returns how many were made. Beside the shared `trace`, `actions` returns the admitted actions in order, the typed payload that (`def:testing:design-events`) leaves to the observing owner, and `work` returns their committed total, so a case compares both with its literals; a refused admission enters neither. The recorder declares each real close, whatever its role and extent, as one control-only action: 20 W held when its obligation is admitted and spent when the close settles, when `work` first includes it (`dec:execution:account-closing-transitions`). `parsed_document` gives the external test target the crate-visible `Parsed::from_parts`. `inspect_model` borrows a coherent model immutably and reports only predicates it checked. These declarations are frozen guide renderings of (`tab:testing:design-adapters`); a recorder is test support, not evidence that a production provider is qualified. No item in this module depends on CBOR, CDDL, document or execution packages (`dec:testing:design-text-provider`), (`dec:testing:shared-features`).

```rust
// pn_sdl_serde::test_support::model_lexer
pub struct SdlCase<'a> {
    pub source: &'a [u8],
    pub expected: &'a [ExpectedModelEvent<'a>],
}
pub enum ExpectedModelEvent<'a> {
    Begin(crate::model::Production), BeginList(crate::model::ListRole),
    BeginPresent(crate::model::OptionalRole), Absent(crate::model::OptionalRole),
    Text(crate::model::TextRole, &'a str), Flag(crate::model::FlagRole, bool), End,
}
pub struct LexicalCase<'a> {
    pub source: &'a [u8],
    pub expected: &'a [(crate::lexical::TokenKind, usize, usize)],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction {
    Admitted(crate::resources::Primitive),
    Capacity { role: crate::resources::ResourceRole, octets: usize },
}
pub struct MeterRecorder { /* event trace, typed actions, admitted storage and real closing tickets */ }
impl MeterRecorder {
    pub fn new() -> Self;
    pub fn with_work_ceiling(work: usize) -> Self;
    pub fn refuse_at(admission_ordinal: usize) -> Self;
    pub fn with_association_attempts(attempts: core::num::NonZeroUsize) -> Self;
    pub fn trace(&self) -> &Trace;
    pub fn actions(&self) -> Result<Vec<RecordedAction>, SetupFailure>;
    pub fn work(&self) -> Result<usize, SetupFailure>;
    pub fn association_attempts(&self) -> Result<usize, SetupFailure>;
}
pub fn parsed_document<'src, S: crate::resources::ModelStore, R: crate::resources::Resources>(
    document: crate::model::SdlDocument<'src, S>, source: crate::source::Source<'src>,
    spans: crate::source::SourceMap, session: &crate::resources::Session<R>,
) -> Result<crate::source::Parsed<'src, S>, crate::error::Error<R::Stop>>;
impl crate::resources::Resources for MeterRecorder { /* package-local associated types */ }
pub fn inspect_model<S: crate::resources::ModelStore>(
    model: &crate::model::SdlDocument<'_, S>) -> Inspection;
```

## Model, source and lexical construction · `sec:sdlserde:guide-construction`

**Procedure (Flat records)** · `alg:sdlserde:guide-flat-records` Implement `model.rs` with one ordered record array, separately admitted text blocks and child-range coordinates. An explicit stack carries the open production, parent index and next field; closing a frame writes its matching end and child range into its Begin record and adds none. Typed handles carry the retained store anchor and record index; access admits one 20-W anchor comparison before a separate 20-W checked-slot action. Keep optional absence separate from a present nonempty block, and preserve duplicate names, directive applications, roots and object fields as distinct records. Refuse an empty document, empty explicit grammar blocks, a reused occurrence and a foreign coordinate, but leave type existence and uniqueness to rules (`def:sdlserde:occurrences`), (`tab:sdlserde:definitions`), (`alg:sdlserde:model-builder`), (`dec:sdlserde:source-identity`).

**Procedure (Source retention)** · `alg:sdlserde:guide-source-retention` Implement `source.rs` with a checked half-open byte span per parsed occurrence and an exact source handle. Check `start <= end <= source.bytes().len()`, compare retained owner anchors with one 20-W owner action and then take one 20-W checked-slot action at the typed occurrence coordinate. `Source::position` computes one-based line and scalar-column positions by an admitted UTF-8/newline validation run from source origin to the requested offset, 40 W per 1,024-octet block; a physical newline index preserves that trace. An offset beyond the source or inside a scalar returns `Source`, and malformed UTF-8 before it returns `Lexical` with `InvalidUtf8`. LF, CRLF and lone CR each advance one line. A distinct source intake admits its 20-W node/owner action, then a 20-W capacity action for one 128-logical-byte anchor and directly constructs the local shared owner; reborrowing and `OwnedSource::copy_in` retain it while any presentable span remains. The anchor needs no accounting close. The local Rc route has no contention retry; a replacement provider with actual contention fixes a positive finite attempts parameter before admission. Owned-source intake admits byte capacity and copies the source in consecutive 1,024-octet blocks before releasing the caller borrow. Generated models have no source position, and equal bytes establish no source identity (`dec:sdlserde:source-identity`), (`def:sdlserde:source-evidence`), (`def:sdlserde:account-schedule`), (`dec:sdlserde:storage`).

**Procedure (Single lexical machine)** · `alg:sdlserde:guide-lex-machine` Implement `lexer.rs` as a byte cursor with modes for ignored input, names, numbers, ordinary strings and block strings. The logical unconsumed occurrence retains source anchor, language, start, recognized kind and end offset in one plain 128-logical-byte descriptor acquired for 20 W until consumption or cursor close. First recognition admits, in this order, one 20-W token node, the scan of a nonempty ignored prefix at 10 W per block from that run's origin, validation of a non-End token, including UTF-8, at 40 W per block from its raw-span origin, and the descriptor capacity. An absent prefix has no scan, and End no validation. The node covers the initial fixed-width classification; malformed input keeps the admitted prefix and creates no descriptor. A later peek or consumption of a peeked token admits a 20-W prepared-use action, a 20-W singleton candidate, then 20-W anchor and 20-W language comparisons and the complete starting-offset `comparison_cost`; a one-block offset totals 100 W. Physical eviction may trigger finite reconstruction over at most the remaining source extent n consuming transitions plus one terminal transition, with at most four octets inspected per transition, and adds no charged preparation. A fresh `next_token` recognizes and consumes once; End stays unconsumed for repeated use. String decoding admits its own passes under (`alg:sdlserde:guide-leaves`). Ignore spaces, tabs, commas, BOM and line terminators outside tokens; charge comments until a line ending. Recognize `...` as one punctuator and refuse stray dots. Names use ASCII GraphQL spelling, while keywords remain Name tokens. SDL and executable parsing share this machine (`sig:sdlserde:lexer`), (`dec:sdlserde:token-occurrences`), (`alg:sdlserde:lexical-admission`), (`def:sdlserde:account-schedule`).

**Procedure (Number and string leaves)** · `alg:sdlserde:guide-leaves` Scan an optional minus, the zero or nonzero integer branch, an optional nonempty fraction and an optional nonempty exponent; preserve the exact lexeme and refuse `01`, `1.`, `1e`, `1abc` and `1...` at the lexical boundary. Recognize triple quote before ordinary quote. Validate escapes and raw-control rules while retaining original spans. Every decode request first scans the complete raw token span, delimiters included, once at 10 W per block, without repeating validation. A quoted string with no escape, and a block string that no escape, line-ending normalization, indentation removal or edge trimming can change, then lend their interior with no further charge. Any other quoted string takes one 40-W-per-block decoding pass. Any other block string takes one 40-W-per-block analysis pass and one 40-W-per-block emission pass, even when its result is empty; analysis keeps only fixed continuation and count state, with no line directory or intermediate text. Every pass starts its blocks at the raw-token origin, and each decoded page is acquired before its first write, with no output-encoding charge. No replacement character repairs malformed UTF-8 or escapes (`alg:sdlserde:numbers`), (`alg:sdlserde:strings`). The Unicode edge follows (`open:sdlserde:guide-unicode`).

**Procedure (Syntax lookup order)** · `alg:sdlserde:guide-lookup-order` Contextual names use the common ordered linear lookup: admit one 20-W candidate before each equality, then compare exact UTF-8 length as one separate data-natural action at its whole `comparison_cost` and, only for equal lengths, unsigned octets from the start until a difference, admitting complete 1,024-octet comparison blocks at 20 W each. With one-block lengths, finding `mutation` after `query` costs 20 + 20 + 20 + 20 + 20 = 100 W. A hit stops at that candidate; a miss admits one 20-W terminal check after the last unequal candidate, including an empty set. A physical index preserves this trace. The top-level order is `schema`, `scalar`, `type`, `interface`, `union`, `enum`, `input`, `directive`, `extend`; after `extend`, omit the final two. Constant keywords are `true`, `false`, `null` before an enum-name alternative. Root operations are `query`, `mutation`, `subscription`. Directive locations take executable entries before type-system entries in (`tab:sdlserde:supporting-model`) order. `implements`, `repeatable` and `on` each have one candidate at their production site. Serde root markers use Document, Definition, TypeReference, ConstValue order; event tags use Begin, Text, Flag, Absent, End order, and field, kind and role candidates use their first occurrence in (`tab:sdlserde:event-fields`). A miss takes the grammar's name alternative or refusal, not schema resolution. These are serial lookups; a returned refusal stops at its prescribed position (`dec:sdlserde:syntax-recognition`), (`dec:sdlserde:operation-order`), (`dec:execution:account-logical-lookup`), (`def:execution:account-primitive-blocks`).

**Procedure (Shared constant and type readers)** · `alg:sdlserde:guide-common-parser` Implement (`listing:sdlserde:guide-production-target`) in `lexer.rs` with explicit production frames. Each reader starts one target production, emits ordered events and original spans in a serial dependency, and calls matching target finish only after the whole production. One token-demand gate serves all frames: it peeks once at first demand for an unconsumed occurrence, reuses the held descriptor for dispatch and frame returns, and calls `next_token` once when a non-End token is consumed. It makes no prefetch after consumption and leaves a following delimiter held for the caller; End is peeked at most once and remains unconsumed. Each event takes one 20-W node, admitted before the grammar tests that determine it or its refusal. The type-reference reader completes its temporary spine before emitting preorder events: each Name, list and NonNull wrapper inserts one spine record in recognition order, with one 20-W builder action after any spine capacity, and each `[` pushes one grammar frame, after any frame capacity, until its `]`; event replay then pushes its own frames (`dec:sdlserde:storage`), (`def:sdlserde:account-schedule`). The native SDL deserializer feeds shallow events to its seed; the executable parser supplies a flat type/value target and adds variable-bearing values outside this constant grammar. An interrupted read leaves plain incomplete state for included disposal and retains only an actual provider obligation for separate close; it returns the first reached cause and exposes no completed result (`dec:graphql:rules-lexical-migration`), (`dec:sdlserde:shared-reader-output`), (`dec:sdlserde:operation-order`), (`alg:sdlserde:parse-machine`).

## Accounting and lifetime · `sec:sdlserde:guide-accounting`

**Argument (One cumulative provider)** · `arg:sdlserde:guide-one-account` A composed operation selects one `pn_cbor_serde::account::Context` with `Allowance`, `Ceilings`, `Count` and `begin` under (`sig:execution:account-selection-interface`). `None` selects bounded defaults, an explicit bounded selection preserves zero ceilings, and explicit unbounded selection still counts. A serial caller consumes that context into `LaneAccount` and passes a shared borrow of `root`; it selects `OwnedAccount` before acquisition only when a real obligation needs owned closing authority beyond the borrowed account. Nested calls forward the selected lane and forked calls pass the selected child or continuation lane. Plain SDL values need no promotion for memory disposal; a borrowed-only lane refuses acquisition of an actual owned close with `OwnerRequired`. The SDL binding creates no local balance. An allowance refusal is distinct from cancellation and from four independent operational stops: finite-action ending, returned host-adapter failure, supplier violation of admitted work, and request-only refusal decided before allocation. Immediate `Stop` borrows the original productive cause, while closing and reporting causes remain separate. A required operational stop latches the account; one met in speculative work remains action-local unless it prevents the prescribed account from being determined and settled. The common capability for this classification is unresolved under (`open:execution:account-speculative-capability`); this facility prescribes serial work and no speculative fork of its own. Real closing tickets use the selected lane and retain their original prepaid obligation; final reporting waits for those obligations. A partial output claims no completion (`inv:execution:exhaustion-cannot-masquerade-as-completion`), (`dec:sdlserde:resource-binding`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-owned-closing`), (`dec:execution:account-started-failure`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Procedure (Admission and cleanup)** · `alg:sdlserde:guide-admission` Source inspection, first token recognition, model construction and rendering are distinct serial traversals. Each token recognition, request for the next shallow event, builder event, model event access and renderer event processing admits one 20-W node action in its prescribed order, where Begin, Text, Flag, Absent and End are one event each. Dispatch, optional and delimiter tests, frame returns, record installation, fixed checks, cursor arithmetic, depth transition and exit are included. A builder's creation and its consuming finish each admit one further node, and each span row one 20-W slot action before its checks. Ignored-source scan admits 10 W per 1,024-octet block from its run origin. Validation of a non-End token including UTF-8, each string decoding, analysis or emission pass and output encoding admit 40 W per block from their respective run origins; a decode request's selection scan admits 10 W per block. Independent comparisons and copies admit 20 W per block, source and destination together; data-natural operations use their complete normalized-octet quote, not limb steps. Every capacity action for c logical bytes commits 20*B(c) W and the full logical c request once. Record, child-handle, span, type-spine and frame sequences begin at zero, acquire four 128-byte slots immediately before their first insertion and double before insertion beyond capacity; their occupants and the order of their requests within an event follow (`dec:sdlserde:storage`). Before replacing a sequence, admit its full new capacity, then move each occupied 128-byte slot in increasing index order through its own 20-W copy action; dispose prior plain backing after the last move with no debit. Text, copied source and output acquire consecutive 1,024-octet logical capacity pages from origin, including a full final short page; empty data acquires none. Each source anchor, model anchor, token descriptor and operation relay acquires one separate 128-byte capacity role at 20 W. Output has one 40-W-per-block encoding run from output origin, regardless of append partitions. Resident begin and freeze admit one 20-W node each, and each block's page is acquired before its encoding, so n nonzero octets cost 40 + 60*ceil(n/1024) W and empty output 40 W (`alg:sdlserde:complete-output`). A prescribed empty data run has one block; an absent run has none. Account arithmetic, holds, admission and ordinary disposal are included, with no administration, counter-growth or plain-release price. Successful admission commits its full W; a refused admission debits nothing and leaves earlier admitted charges intact. Real source/output or semantic closing is quoted and held before indispensable acquisition, enlarged before extension, and settled at its declared checkpoint. After a bounded account refuses the next prescribed admission, only its real closing admitted before refusal and reserved exhaustion report proceed in any lane or operation sharing it; other accounts are unaffected (`dec:sdlserde:storage`), (`dec:sdlserde:token-occurrences`), (`def:sdlserde:account-schedule`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-admission-spend`), (`rule:execution:no-calls-after-exhaustion`).

**Argument (Finite syntax actions)** · `arg:sdlserde:guide-finite-actions` Local anchor issuance uses direct Rc construction without a contention or memory-refusal result. A replacement provider with a genuine bounded contention action fixes a positive finite attempts parameter before admission and makes its association attempts in `Reservation::start` for the `SourceAnchor` capacity; zero or unbounded settings fail configuration. Token recognition and physical-cache reconstruction use finite checked source spans and offsets, with no external-progress retry; a remaining extent n bounds reconstruction by n consuming transitions plus one terminal transition. Model construction, event traversal, equality, copying and diagnostics consume finite checked record, text or source extents, with no retry based on a global issuance counter or physical cache. A returned request-only or admitted adapter failure, or final non-progress ending, returns its original cause, retains actual unsettled obligations and yields no completed syntax value; plain incomplete buffers receive included disposal. Re-entry on an ended handle returns that state without advancement or another settlement (`tab:execution:account-finite-families`), (`dec:sdlserde:source-identity`), (`dec:sdlserde:token-occurrences`), (`dec:sdlserde:operation-order`), (`def:execution:account-action-ending`).

**Caveat (Provider qualification)** · `cav:sdlserde:guide-provider-evidence` The common-account binding's account side is fixed by (`listing:execution:account-capability-types`); its SDL side is (`listing:sdlserde:guide-resource-signatures`) under (`dec:sdlserde:resource-binding`), and qualification needs (`verif:sdlserde:resource-controls`). A detached caller-owned provider also needs actual read, write, refusal, retained-result disposal and each genuine close, with no CBOR, CDDL, document or execution dependency in its selected graph. `MeterRecorder` and the codec's account recorder supply traces only; neither qualifies a provider. No asynchronous close, runtime scheduling or resolver policy enters this resident syntax facility (`open:sdlserde:resource-reconciliation`), (`verif:sdlserde:resource-controls`), (`cav:sdlserde:external-serde`).

## Files and integration requests · `sec:sdlserde:guide-files`

**Procedure (Exclusive source)** · `alg:sdlserde:guide-file-recipe` The `pn-sdl-serde` builder writes `packages/sdl-serde/src/model.rs` for flat records, typed views and builder, `source.rs` for source and spans, `lexer.rs` for tokenization and decoding, and `resources.rs` for the lower resource facade. It writes `packages/sdl-serde/src/test_support/model_lexer.rs` with the SDL items of (`sig:sdlserde:guide-test-support`), and focused `packages/sdl-serde/tests/sdl_model_lexer.rs` with independent ordered-model and lexical cases. The `pn-graphql-cbor` builder writes `packages/graphql-cbor/src/sdl_resources.rs` for the common-account adapter, with its retained-close controls in that file's inline `#[cfg(test)]` module. No SDL Serde printer or executable grammar belongs in these leaves (`impl:sdlserde:production`), (`dec:sdlserde:ownership`).

**Procedure (Package integration requests)** · `alg:sdlserde:guide-package-requests` The `pn-sdl-serde` package integration owner creates `packages/sdl-serde/Cargo.toml` with workspace package metadata, no normal dependency in this facility (Serde belongs to the native text facility as its external language dependency), no feature gate on model/lexical/source/resources/error, a `[features]` table with `default = []` and `test-support = []`, and `pn-transport-test-fixtures` as a development dependency when that crate is admitted. It creates `src/lib.rs` with the crate attribute `#![warn(missing_docs, missing_debug_implementations)]` that the existing package roots carry, then `pub mod model; #[path = "lexer.rs"] pub mod lexical; pub mod source; pub mod resources; pub mod error; #[cfg(feature = "test-support")] pub mod test_support;`, places the frozen public failure declarations in its owned `src/error.rs`, and creates the support root `src/test_support/mod.rs` holding the accepted shared shapes named in (`sig:sdlserde:guide-test-support`) and `mod model_lexer; pub use model_lexer::{SdlCase, LexicalCase, ExpectedModelEvent, MeterRecorder, RecordedAction, inspect_model, parsed_document};`. The `pn-graphql-cbor` package integration owner adds its dependency on `pn-sdl-serde` and on `pn-cbor-serde` with `default-features = false` and `features = ["serde"]` only for the rules-owned binding, because (`dec:execution:account-concrete-interface`) exposes the account under `serde` or `value` and the binding needs no value decoder, declares `pub(crate) mod sdl_resources;` in `src/lib.rs`, and adds a non-default `test-support` feature forwarding `pn-cbor-serde/test-support` for the binding's inline controls. The shared readers reside in `packages/sdl-serde/src/lexer.rs` and the binding in `packages/graphql-cbor/src/sdl_resources.rs`. The executable parser supplies rules callers and production-target adapters; the legacy compatibility migration replaces or retires the existing `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs`, with no old-helper preflight or fallback on the new parser route (`dec:sdlserde:ownership`), (`impl:sdlserde:production`), (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`).

**Procedure (Repository integration requests)** · `alg:sdlserde:guide-repository-requests` The harness integrator, which owns the root manifest and lock, the `.linter/` declarations and the verification entry as in (`alg:testing:shared-root-request`), appends `"packages/sdl-serde"` to root `Cargo.toml` workspace members and adds `pn-sdl-serde = { path = "packages/sdl-serde" }` under `[workspace.dependencies]`; it uses the existing workspace Serde dependency when the native Serde facility lands and regenerates root `Cargo.lock`. That owner registers the SDLSERDE code home by mirroring the existing CDDLSERDE entries: in `.linter/owners.toml` it adds `"SDLSERDE"` to `owners`, the partition `{ name = "sdl-serde-package", owner = "SDLSERDE", pattern = '%s"packages/sdl-serde/" *VCHAR' }`, and the `may_cite` pairs `{ owner = "SDLSERDE", target = "PNTRANSPORT" }` and `{ owner = "PNTRANSPORT", target = "SDLSERDE" }`, plus `{ owner = "GRAPHQLCBOR", target = "SDLSERDE" }` if the binding cites a label minted in the SDL package; in `.linter/policies.toml` and `.linter/lists.toml` it adds SDLSERDE rows for the same policies CDDLSERDE carries. It extends the applicable `ci/check.sh` and successor verification selections with the new package, its focused test target and the SDL commands of (`tab:testing:shared-support-commands`) when code exists, without changing unrelated gate policy. The verification owner adds the detached consumer `testing/verification/consumers/sdl-serde/` and its descriptor only with an admitted caller-owned provider. The status/README owner adds a guide navigation entry when this guide lands and records code implementation facts only at the code commit; the harness integrator, which owns the testing guide and its index, adds `packages/sdl-serde/tests/sdl_model_lexer.rs`, the support files `packages/sdl-serde/src/test_support/{mod,model_lexer}.rs` and the inline test module of `packages/graphql-cbor/src/sdl_resources.rs` to `docs/testing.md` only when each exists, and the status entry's owner records the deferred entries of (`cav:sdlserde:guide-backlog`) in the existing completion record (`dec:practice:code-home`), (`rule:testing:test-file-index`), (`impl:sdlserde:production`).

## Trace and verification · `sec:sdlserde:guide-verification`

**Table (Implementation trace)** · `tab:sdlserde:guide-trace` Each assertion runs in tests against the accepted signature; no new invariant is adopted by this table (`rule:practice:invariant-adoption`), (`verif:sdlserde:grammar-controls`).

|Region|Ground and argument|Assertion and broken control|
|------|-------------------|----------------------------|
|Flat model|(`def:sdlserde:occurrences`) retains ordered occurrences for later rules.|`sdl_model_lexer::duplicate_occurrences` compares two stored coordinates; a de-duplicating map must fail.|
|Source spans|(`def:sdlserde:source-evidence`) ties positions to exact bytes.|`sdl_model_lexer::crlf_span` checks half-open byte offsets and one line break; treating CRLF as two must fail.|
|Span access|(`def:sdlserde:source-evidence`) orders owner comparison before slot access.|`sdl_model_lexer::source_identity` admits owner comparison 20 W then checked slot 20 W, total 40 W for a present span; `sdl_model_lexer::crlf_span` admits `Source::position` as one UTF-8/newline validation run at 40*B(n) W from source origin.|
|Source identity|(`dec:sdlserde:source-identity`) distinguishes intake owners rather than content.|`sdl_model_lexer::source_identity` compares distinct equal-byte intakes, a reborrow and an owned copy; caller-supplied or recycled labels must fail.|
|Source intake bound|(`dec:sdlserde:source-identity`) fixes direct local owner construction; a replacement provider with genuine contention declares a positive finite attempts parameter.|`sdl_model_lexer::source_intake_end` reaches the replacement provider's final non-progress association attempt, retains any actual prior obligation and rejects ended re-entry without another attempt. The local Rc route has no such ending.|
|Token occurrence|(`dec:sdlserde:token-occurrences`) gives first recognition and every repeated use distinct logical traces.|`sdl_model_lexer::peek_trace` checks the recognition trace once and the same repeated-use boundary on every later peek or consumption.|
|Relay storage|(`dec:sdlserde:error-order`) reserves one plain 128-byte relay per root operation.|This facility supplies the `FailureRelay` role only; the native Serde facility, which declares `SerdeOperation`, asserts its 20-W capacity action before trait entry, zero extra W for each generic-call tag check and no release action in its typed-relay case (`tab:sdlserde:printer-guide-cases`).|
|Lookup and comparison|(`dec:sdlserde:syntax-recognition`) and (`dec:sdlserde:operation-order`) fix candidate order and full comparison blocks.|`sdl_model_lexer::lookup_trace` checks a miss in the first and a later comparison block with the entire block charged in both cases.|
|Empty comparison|(`def:execution:account-primitive-blocks`) distinguishes an explicit empty run from an absent run.|`sdl_model_lexer::lookup_trace` admits 20*B(0)=20 W for an explicitly requested empty byte comparison; an absent comparison has no action.|
|Shared readers|(`dec:sdlserde:shared-reader-output`) gives the caller one complete production.|`sdl_model_lexer::production_target` records typed events and the next delimiter; a copied intermediate component or early completion must fail.|
|Reader demands|(`alg:sdlserde:parse-machine`) fixes one peek per demanded occurrence and one consumption use per consumed token.|`sdl_model_lexer::production_target` counts recognitions and repeated-use boundaries through nested frame returns; a reader that peeks again at a frame return or prefetches after consumption must fail.|
|Number leaf|(`alg:sdlserde:numbers`) preserves syntax lexemes.|`sdl_model_lexer::number_boundary` refuses `1...`; splitting it into Int and Spread must fail.|
|String leaf|(`alg:sdlserde:strings`) decodes without repair and borrows unchanged text.|`sdl_model_lexer::string_decode` compares decoded bytes with literal expectations; a decoder that strips escapes without decoding them, or always copies, must fail.|
|Lexical refusals|(`def:sdlserde:lexical-refusals`) and (`dec:sdlserde:error-order`) report the first reached failure.|`sdl_model_lexer::lexical_refusals` checks code and offset; a lexer that skips a malformed byte or reports a later fault must fail.|
|Builder integrity|(`alg:sdlserde:model-builder`) refuses unrepresentable documents and disposes plain incomplete storage.|`sdl_model_lexer::builder_refusals` checks refusal and no further charge for ordinary disposal; a builder returning a partial document must fail.|
|Component store|(`dec:sdlserde:component-store`) gives a standalone root its own store.|`sdl_model_lexer::component_store` finishes one TypeReference component and refuses a wrong category, a second root and an open frame; a component built as a document without definitions must fail.|
|Iterative walks|(`dec:execution:iterative-accounted-walks`) bounds call-stack use by explicit frames.|`sdl_model_lexer::deep_nesting` lexes, builds, compares, copies and drops beyond recursive depth; a recursive drop or comparison must overflow and fail.|
|Root borrow|(`sig:sdlserde:root-api`) lets one borrow lifetime stand for the source lifetime.|`sdl_model_lexer::root_borrow` compiles a function from `&'a SdlDocument<'src, S>` to `RootRef<'a, S>`; a private field that makes `SdlDocument` invariant in `'src` stops the target compiling.|
|Closing|(`dec:execution:account-cleanup-reservation`) includes plain disposal in creation and reserves only a genuine close.|`sdl_model_lexer::retained_close` refuses the next prescribed admission under its bounded account and disposes plain model data without new admission; a separately admitted real provider close spends its prepaid 20 W. Exact ceiling use alone does not stop work.|
|Logical storage|(`dec:sdlserde:storage`) fixes record growth and text capacity from content origin.|`sdl_model_lexer::logical_storage` checks eight 128-byte replacement slots at 20 W capacity plus four 20-W ordered moves, 100 W, sixteen at 40 W plus eight moves, 200 W, and two 1,024-octet text pages at 20 W each; ordinary disposal adds no debit.|
|Span storage|(`dec:sdlserde:storage`) assigns occurrence spans their own record sequence.|`sdl_model_lexer::span_rows` crosses its first growth and checks row order: eight 128-byte replacement slots cost 20 W and four occupied 128-byte moves cost 80 W, in order, total 100 W, before the new row's own 20-W slot action; prior plain backing disposes without debit.|
|Copied source|(`dec:sdlserde:source-identity`) retains one source anchor across an admitted byte copy.|`sdl_resources::tests::copied_source_owner` retains plain `ParserCopiedSource` after the lane-handle loan ends, including input with invalid UTF-8; only an actual source-custody obligation carries closing authority.|
|Output backing|(`def:sdlserde:account-schedule`) charges one encoding run from output origin.|`sdl_resources::tests::output_backing` compares append partitions, then tests successful resident freeze and a returned admitted sink failure. Resident output disposes plainly; an external abort uses only its separately prepaid real close.|
|Error surface|(`def:sdlserde:errors`) distinguishes unsupported capability and typed failures.|`sdl_model_lexer::error_debug` compiles the generic `Error<Stop>` and fixed-size payload `Debug` bounds without traversing source or model text.|
|Common binding|(`assum:sdlserde:resource-handoff`) forwards through one common account and retains a lease only for a real obligation.|`sdl_resources::tests::binding_retained_close` retains a plain model beyond the producing lane, then separately settles an actual provider close under its prepaid authority; a binding that opens a second balance or invents a model close must fail.|

**Table (Focused cases)** · `tab:sdlserde:guide-cases` The table specifies tests to implement. Literal inputs and expected bytes come from (`tab:sdlserde:byte-vectors`) through `pn_transport_test_fixtures::text::sdl_cases()`, whose owner allocates each cited vector identity; `␊` denotes byte 0a as in (`def:sdlserde:vector-notation`). Cases in `pn-sdl-serde` use its own `test_support`. The binding cases in `pn-graphql-cbor` use `pn_cbor_serde::test_support`, whose payloads (`sig:execution:account-recorder-interface`) fixes. Model cases drive the builder of (`sig:sdlserde:guide-builder`) through `MeterRecorder` under (`sig:sdlserde:guide-test-support`) (`sec:testing:shared-interface`), (`sig:testing:shared-account`).

|Case and file|Input and expected result|Support and fault boundary|
|-------------|-------------------------|--------------------------|
|`duplicate_occurrences`, `tests/sdl_model_lexer.rs`|Builder input for the constant of the duplicate-constant-fields row, `{a:1 a:2}`, retains two ObjectField occurrences with distinct coordinates, in order, each named `a`, with lexemes `1` and `2`. Its printed bytes are the native SDL Serde facility's evidence.|Independent builder oracle with no parser; `inspect_model` coverage complete; no semantic uniqueness check.|
|`peek_trace`, same file|Bytes `#x␊scalar X`: two `peek_token` calls and one `next_token` each yield Name `scalar` at span 3..9. On empty source, `peek_token` yields End at span 0..0.|The first peek costs node 20 + ignored run `#x␊` 10 + validation of `scalar` 40 + descriptor capacity 20 = 90 W. The second peek and consumption each cost prepared-use 20 + singleton candidate 20 + anchor 20 + language 20 + one-block offset comparison 20 = 100 W; the three calls total 290 W. End costs node 20 + descriptor 20 = 40 W, with no validation action.|
|`number_boundary`, same file|`01`, `1.`, `1e`, `1abc`, `1...` refuse with `InvalidNumber`; `-0`, `1.0`, `1e0`, `1E+00` keep exact raw lexemes and kinds Int, Float, Float, Float.|Lexer first-error site and raw span; numeric conversion is absent.|
|`crlf_span`, same file|Bytes `scalar X\r\nscalar Y`: the Name `Y` has span 17..18, line 2, column 8.|Raw byte oracle, not parser reprint; counting CRLF as two breaks gives line 3 and fails. `Source::position(17)` validates 17 octets in one block, 40 W.|
|`source_identity`, same file|Two independent `Source::borrowed` calls on identical bytes have distinct owner anchors; a reborrow and `OwnedSource::copy_in` retain the first anchor and original offsets.|Each distinct intake admits node 20 + 128-byte capacity 20 = 40 W; `SourceId::same_owner` admits one 20-W owner comparison regardless of pointer width or intake history. A stale span cannot resolve against the second intake.|
|`source_intake_end`, same file|With `MeterRecorder::with_association_attempts` set to two, `Source::borrowed` reaches its final non-progress association attempt without issuing a handle. On a second such provider, a `SourceAnchor` reservation is started directly and, once ended, started again.|The ended action retains its original cause and only actual earlier obligations; re-entry returns that cause with no new attempt or charge, and `association_attempts` stays at two. Direct local Rc construction has no contention or returned memory-failure case.|
|`production_target`, same file|`[Int!]` emits ordered TypeReference events and original spans; the following `)` remains the unconsumed logical occurrence. `{a:1 a:2}` emits both ObjectField occurrences and finishes only after `}`. Through the token-demand gate, `[Int!])`, bytes `5b 49 6e 74 21 5d 29`, has five recognitions and four repeated-use consumption boundaries, with `)` held.|A recording target returns an admitted failure without completed output. With no ignored run and one-block offsets, each recognition costs node 20 + validation 40 + descriptor 20 = 80 W and each repeated-use boundary 100 W, so five recognitions and four boundaries cost 800 W. Seven events cost 140 W, three spine records 60 W, and the first four-slot request of the frame and of the spine sequence 20 W each, so the reader's whole trace is 1,040 W before the target's own actions; consuming `)`, a sixth recognition or a fifth repeated-use boundary fails the trace.|
|`string_decode`, same file|The input of the string-escapes row of (`tab:sdlserde:byte-vectors`), which spells `a` as a four-hex-digit Unicode escape followed by an escaped solidus and `\n`, decodes to owned bytes `61 2f 0a`; the block-value row `"""␊  a␊  b␊"""` decodes to `a␊b`; `"abc"` returns `DecodedText::Borrowed("abc")`.|`MeterRecorder` shows the quoted input at scan 10 + decoding 40 + page 20 = 70 W, the block input at scan 10 + analysis 40 + emission 40 + page 20 = 110 W and the borrowed one at scan 10 W; no replacement character appears.|
|`lexical_refusals`, same file|`a.b` refuses at offset 1; `"a␊b"` refuses the raw LF at offset 2; `"\x"` refuses with `InvalidEscape`; `X ` followed by byte ff returns Name `X`, then `InvalidUtf8` at offset 2.|Lexer first-error site; the token before the fault is returned unchanged.|
|`builder_refusals`, same file|`finish_document` with no definition refuses; a coordinate from a second document built from equal input is refused by the 20-W owner test before checked-slot access; an open frame refuses.|`MeterRecorder` records admissions and ordinary disposal with no close debit; no document is returned.|
|`component_store`, same file|Builder input for `[Int!]` finished with `finish_component(ComponentKind::TypeReference)` returns one `SdlComponent` whose `root().at()` is `RootAt::TypeReference`; wrong kind, a second root and an open frame refuse with `ModelShape`.|`MeterRecorder` shows one 20-W model-anchor capacity action after its 20-W owner node and ordinary disposal for refused plain storage; no empty document or synthetic definition is built.|
|`deep_nesting`, same file|100,000 nested `[` bytes lex as 100,000 punctuator tokens; a list type reference nested 100,000 levels deep is built, compared, copied and dropped under explicit unbounded selection.|Explicit frames only; ordinary drop has no separately charged release action.|
|`root_borrow`, same file|`fn shorten<'a, 'src: 'a, S: ModelStore>(d: &'a SdlDocument<'src, S>) -> RootRef<'a, S>` built from `SdlDocument::root` compiles, and a `RootRef` from a parsed document is passed to a function taking `RootRef<'_, S>`.|Compiler as oracle; a lost covariance fails the target's build rather than a runtime assertion.|
|`lookup_trace`, same file|A top-level keyword miss checks candidates in the order of (`dec:sdlserde:syntax-recognition`); model equality differs within its first and a later 1,024-octet text comparison block, and holds between two present empty string values.|A top-level miss by a name whose length no candidate has, such as `x`, costs 9 × (candidate 20 + length 20) + terminal 20 = 380 W. Recorded ordered length and octet comparisons charge each full admitted block even when the first compared octet differs: before continuation capacity, the differing Text events cost accesses 40 + variant 20 + role 20 + length 20 + octets 20 = 120 W when the first block differs and 140 W when the second does. The empty pair admits one explicit empty comparison block at 20 W.|
|`logical_storage`, same file|Insert a fifth model record after four and a ninth after eight, then build copied text across a 1,024-octet boundary.|In the record sequence, eight 128-byte replacement slots give c = 1,024 and B(c) = 1, so capacity costs 20 W; four ordered occupied-slot copies cost 4×20 = 80 W, total 100 W. Sixteen give c = 2,048 and B(c) = 2, so capacity costs 40 W and eight copies 160 W, total 200 W. Two text pages cost 2×20 = 40 W.|
|`span_rows`, same file|Insert a fifth checked occurrence span after four, then read the first and fifth from a parsed owner.|The replacement reserves eight 128-byte slots at 20 W, moves four occupied 128-byte slots in index order at 20 W each, total 100 W, and disposes the prior plain backing without a release action. Each row also takes its own 20-W slot action after any capacity, so the five insertions cost 40, 20, 20, 20 and 120 W.|
|`retained_close`, same file|A one-short selection refuses the next prescribed store growth under its bounded account; an exact selection completes even when usage equals its ceiling. A completed plain document remains usable after the productive lane loan ends.|The refused admission debits nothing; the earlier store's admitted charge stands and ordinary disposal needs no new admission. The recorder's separately admitted real close holds 20 W and spends only that 20 W at settlement.|
|`copied_source_owner`, inline test in `packages/graphql-cbor/src/sdl_resources.rs`|Copy source bytes containing invalid UTF-8, end the lane-handle loan and retain `ParserCopiedSource` for a later lexical refusal.|The plain copied backing owns admitted bytes without an accounting closing lease, preserves `SourceId`, and adds no source-copy action on later borrowing.|
|`output_backing`, same inline test|Append a one-block and a two-block resident output through different physical partitions, then freeze each; inject a returned admitted sink failure before freeze in a second case.|Begin 20, then page 20 and encoding 40 for each block in that order, then freeze 20 agree across partitions, 100 W for one block and 160 W for two; failed output yields no `Frozen` and plain memory disposes without a release debit. An actual external abort has its own prepaid trace.|
|`error_debug`, `tests/sdl_model_lexer.rs`|Construct each fixed error alternative with an opaque `Stop: Debug`; format its structural tag without visiting source or model text.|Compiler checks the Serde bound and a long input leaves the fixed-size debug path unchanged.|
|`binding_retained_close`, inline test in `packages/graphql-cbor/src/sdl_resources.rs`|Retain a plain model beyond the producing lane and after an allowance refusal; separately settle a genuine source or output obligation through the selected account.|The shared recorder checks no second balance, ordinary disposal without close debit and the real obligation's prepaid checkpoint. Owned-provider qualification remains under (`open:execution:account-owned-promotion`).|

**Verification (Selections and limits)** · `verif:sdlserde:guide-selections` Once implementation exists, run the repository's current `ci/check.sh` entry in its qualified environment and, from the repository root, the SDL gate and release commands and the rules/records gate and release commands of (`tab:testing:shared-support-commands`), which select `test-support` for `pn-sdl-serde` and `pn-graphql-cbor`; the focused target alone is `cargo +nightly test -p pn-sdl-serde --features test-support --test sdl_model_lexer --offline --locked --profile gate`. Detached consumer compilation and the read, write, refusal and retained-close cases run when the caller-owned provider is admitted. Select the same source and feature graph used by the accepted entry; no result is claimed by this guide. Compare SDL and executable token streams on ignored bytes, strings, number boundaries and query punctuation, and use independent model expectations rather than only round trips. Deep nesting must exercise iterative construction, equality, copying and cleanup beyond recursive call-stack depth. The SDL Serde printer's bytes and completion controls remain the later facility's evidence (`verif:sdlserde:grammar-controls`), (`verif:sdlserde:resource-controls`), (`verif:sdlserde:serde-controls`).

## Compatibility and conditions · `sec:sdlserde:guide-close`

**Argument (Consumer boundary)** · `arg:sdlserde:guide-compatibility` The package supplies a source-independent model and lexer; it does not reinterpret served SDL or publish a schema. Executable parsing compares its lexical errors, refusal order, feature graph and account charges against this shared interface. The rules owner checks type existence, directive applicability, contract carriers and resolver agreement against exact retained source, and a generated print is a separately completed snapshot. Library-assigned editions remain zero before stable; from stable, a changed mapping takes a new edition under (`dec:transport:stable-identities`) (`dec:sdlserde:served-handoff`), (`dec:sdlserde:printer-edition`).

**Caveat (Deferred tests)** · `cav:sdlserde:guide-backlog` The focused cases cover named lexical boundaries, builder refusals, iterative walks, plain disposal and actual retained close. Further evidence is recorded in the existing completion record under (`def:testing:deferred-test`). Random differential token streams between SDL and executable parser entries over generated ignored source, comments, strings and punctuation test (`def:sdlserde:lexical-handoff`) and could reveal a divergent lexical error for an identical prefix; named lexical comparisons cover chosen inputs, while the executable parser's package owner triggers this case when it adopts the shared lexer. Extended random builder sequences across all definition and extension variants test (`def:sdlserde:occurrences`) and could reveal a lost or reused occurrence under an unusual field order; smallest and optional forms cover only those shapes, and the SDL package owner triggers the extension after the accepted builder shape. Sustained create-and-drop churn of plain documents and text under bounded selections tests (`dec:sdlserde:storage`) for correct cumulative admission and disposal without an invented release charge; single-result cases cover one lifetime, and the SDL package and binding owners trigger it at the first long-lived consumer. These entries add no test file and replace no required case (`rule:testing:focused-floor`), (`rule:practice:completion-record`).

**Open Question (Unicode interpretation)** · `open:sdlserde:guide-unicode` Unresolved: the interpretation of supplementary source scalars and of paired versus isolated surrogate escapes. Settles with (`open:sdlserde:unicode-contract`). Complete October 2021 readiness and the affected vectors wait for it; if it needs a basis change, the policy-maker adopts that amendment in the transport basis record, as the design states. The scalar interpretation the design proposes is evidence for that decision, not an accepted extension or a hidden input cutoff (`open:sdlserde:unicode-contract`), (`dec:transport:specifiedby-departure`).

**Open Question (Remaining joins)** · `open:sdlserde:guide-ready` Unresolved: qualification of the common binding and a standalone provider against actual read, write, refusal, plain disposal and real close. Settles with (`open:sdlserde:resource-reconciliation`). Unresolved: qualification of a real retained owner and its closing checkpoint. Settles with (`open:execution:account-retained-owner-lifetime`). Unresolved: qualification of the direct local owned-account provider for obligations that need it. Settles with (`open:execution:account-owned-promotion`). Unresolved: the action-local diagnostic and account-only capability needed by an enclosing speculative operation. Settles with (`open:execution:account-speculative-capability`). The component owner follows (`dec:sdlserde:component-store`); source identity, shared readers, lexical call sites, account receiver and failure boundaries follow (`dec:sdlserde:source-identity`), (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`), (`dec:sdlserde:resource-binding`) and (`dec:execution:account-shared-borrow`). Plain syntax results require none of those owned-provider qualifications solely for disposal. A recording provider alone establishes no production qualification (`dec:transport:component-guide-boundary`), (`crit:practice:finished-set`).

**Criterion (Evidence record)** · `crit:sdlserde:guide-examination` The SDL and Accounting contracts govern this guide; the existing status entry records remaining open conditions. Source, dependency graph, account traces and provider qualification supply the separate implementation evidence. The guide alone establishes neither a working package nor provider readiness (`rule:practice:commit-writer`), (`gate:practice:commit-publication`), (`cav:sdlserde:readiness`).
