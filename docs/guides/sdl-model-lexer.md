# SDL model and shared lexical facilities · `guide:sdlserde:model-lexer`

**Abstract (Buildable boundary)** · `abst:sdlserde:model-lexer-scope` This guide specifies the `pn-sdl-serde` ordered SDL model, source evidence, resource facade and shared GraphQL lexer, together with the common-account binding in `pn-graphql-cbor`. Native Serde conversion, the V0 printer and executable grammar are separate facilities. The lexical and model boundary follows (`dec:sdlserde:ownership`), (`impl:sdlserde:production`), (`def:practice:document-stages`), (`dec:transport:stable-identities`).

## Interface contract · `sec:sdlserde:model-lexer-interface`

**Decision (Contract status and consumers)** · `dec:sdlserde:model-lexer-contract-status` The declarations in this guide that render a design contract or a detail delegated to the guide are frozen here, including the owning component store under (`dec:sdlserde:component-store`). A signature with provider-associated parameter types freezes its name, parameter roles and order, and result class. Provider qualification and Unicode interpretation are recorded in the open conditions below. `pn-graphql-cbor`'s executable parser consumes `lexical`, the SDL Serde facility consumes model, source, resources and lexical, and the rules and checked-view facilities consume typed SDL roots and exact source evidence (`dec:transport:component-guide-boundary`), (`dec:sdlserde:shared-reader-output`), (`assum:sdlserde:neighbour-owners`).

**Signature (Feature and module surface)** · `sig:sdlserde:guide-modules` The `pn_sdl_serde` crate has no feature switch on its model, `lexical`, `source`, `resources` or `error` modules. The design's public `serde` module and its Serde dependency arrive with the later native text facility, which owns their manifest request; the design specifies no feature gate for that module, and this facility adds no context-free `Deserialize` or text printer. The public modules this facility delivers are `model`, `lexical`, `source`, `resources` and `error`, with no crate-root re-exports, so callers import `pn_sdl_serde::lexical::LanguageEdition` and the other declarations by their module path. The owner-local `test_support` module exists only under the explicit, non-default `test-support` feature of (`def:testing:shared-events`). `pn_graphql_cbor::sdl_resources` is crate-visible and its constructor authority remains with the operation that holds the common account (`dec:sdlserde:ownership`), (`dec:sdlserde:serde-entry`), (`assum:sdlserde:resource-handoff`), (`dec:testing:shared-features`).

**Listing (Source and lexical declarations)** · `listing:sdlserde:guide-lexical-signatures` These declarations expose exact raw byte spans and one logical unconsumed token occurrence. `Span` and `SourceId` are `pn-sdl-serde` types; a consumer with its own span maps from this one. `SourceId` privately holds the type-erased `Anchor` of (`listing:sdlserde:guide-resource-signatures`), has no public constructor or field, and `same_owner` charges one four-W structural owner test with ordinary administration before comparing the retained allocations. A holder comparing two spans first uses `same_owner` on their source anchors, then compares their checked start and end offsets; it cannot derive infallible equality for a type containing `SourceId`. The source module acquires one retained opaque owner anchor for a distinct intake, with a 128-logical-byte reservation and prepaid close; each presentable span clones that same anchor. Its provider-owned core contains the payload and original owned closing lease, with no lane-handle loan or new logical reservation per clone. Physical reference-count transitions choose no charged operand; the original declared closing checkpoint governs settlement after all presentable handles settle. Unresolved: admission and qualification of the selected fallible `Rc` feature. Settles with (`open:execution:account-owned-promotion`). Unresolved: qualification of the retained anchor's release and checkpoint. Settles with (`open:execution:account-retained-owner-lifetime`). Reborrowing or `OwnedSource::copy_in` preserves the anchor; equal bytes do not establish identity. Intake has one fallible local backing acquisition. A provider with contention fixes a positive finite attempts parameter at setup, default one; its final unsuccessful attempt ends the action without issuing a handle, and an actual backing failure retains its HostResourceFailure cause. `Source::borrowed` does not validate input bytes; `Lexer` validates them as it scans, preserving the first reached failure. `OwnedSource::copy_in` admits storage and its closing hold, copies the exact bytes and retains their offsets before releasing the caller's borrow. Its result is generic over the copied backing, not the lane-borrowing `Resources` adapter, so a parser can retain it after that loan ends (`dec:sdlserde:source-identity`), (`dec:sdlserde:resource-binding`), (`def:sdlserde:source-evidence`), (`tab:execution:account-finite-families`), (`dec:sdlserde:error-order`).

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
// Debug is written by hand and prints the source length, not its bytes.
#[derive(Clone)]
pub struct Source<'src> { bytes: &'src [u8], id: SourceId }
impl<'src> Source<'src> {
    pub fn borrowed<R: Resources>(bytes: &'src [u8], session: &Session<R>)
        -> Result<Self, Error<R::Stop>>;
    pub fn bytes(&self) -> &'src [u8];
    pub fn id(&self) -> SourceId;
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
pub struct Lexer<'src, 'op, R: Resources> { /* private cursor and logical token descriptor */ }
impl<'src, 'op, R: Resources> Lexer<'src, 'op, R> {
    pub fn new(source: Source<'src>, language: LanguageEdition,
        session: &'op Session<R>) -> Self;
    pub fn next_token(&mut self) -> Result<Token<'src>, Error<R::Stop>>;
    pub fn peek_token(&mut self) -> Result<Token<'src>, Error<R::Stop>>;
}
pub fn decode_string<'src, 'op, R: Resources>(token: Token<'src>,
    session: &'op Session<R>) -> Result<DecodedText<'src, R::Text>, Error<R::Stop>>;
```

**Signature (Shared production target)** · `sig:sdlserde:guide-production-target` The shared readers deliver ordered typed events, decoded leaves and original SDL spans to a caller-supplied target; they do not construct an intermediate SDL component. `ProductionTarget` is the push protocol that the executable parser's own flat syntax store implements; the native SDL deserializer's shallow event adapter pulls the same events from the same machine, `ProductionReader`, one event per step. `begin` starts a private production, `accept` admits target storage before recording each event, and the matching `finish_*` returns that target's completed result only after the whole production. The target's `abort` closes incomplete private state with prepaid authority and cannot replace the original stop. `LocatedProductionEvent::span` is relative to the original `Source`: a leaf carries its token span, a completed production's End carries its full span, and absent optional productions have a checked zero-width position. The parser owns new target adapters; replacement of old lexical call sites belongs to compatibility migration (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`), (`def:sdlserde:lexical-handoff`).

**Listing (Shared reader declarations)** · `listing:sdlserde:guide-production-target` Source and target borrows remain live across the explicit continuation stack; `parse_type_reference` and `parse_constant` stop before the next delimiter, leave it as the cursor's logical unconsumed occurrence, and return no coordinate on lexical, target or account failure. On a failure after `begin`, the reader calls the target's prepaid `abort` once before returning the first reached cause. `ProductionReader` is the resumable machine both readers drive: `new` allocates nothing, each `next_event` returns the next located event in order or, once, `None` after the production's final End with the following delimiter unconsumed, and its frame storage is admitted as it grows. A failure or `None` leaves it spent, and `abort` releases its private frames with prepaid authority. The native SDL deserializer calls `next_event` once per shallow event it serves, so it holds no buffered copy of a constant (`dec:sdlserde:shared-reader-output`), (`dec:sdlserde:token-occurrences`), (`alg:sdlserde:deserialize`), (`alg:sdlserde:type-lookahead`).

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
pub struct ProductionReader<'src, R: Resources> { /* explicit frames and type spine */ }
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

**Signature (Model coordinates and roots)** · `sig:sdlserde:guide-model` The types below expose an ordered store by typed coordinates and are frozen. A coordinate pairs a typed index with the store's opaque retained owner anchor. The builder issues that anchor before its first record using the source-anchor issuance trace and a separate 128-logical-byte reservation; finishing transfers it, while copying or independently building a store issues another. `SdlDocument::root` tests the anchor with the four-W owner comparison before checking the index and refuses a foreign coordinate with `ModelShape`; source and store anchors have distinct types. `RootRef<'a, S>` borrows a typed root and its backing store together, exactly as (`sig:sdlserde:root-api`) writes it: `SdlDocument` holds `'src` only in shared-borrow positions, so it is covariant in `'src` and a `&'a SdlDocument<'src, S>` coerces to `&'a SdlDocument<'a, S>`. The private layout keeps that covariance. Root, iteration, cursor, span, equality and copy operations take any `R: Resources`, so a model built under one provider can be written or compared under another. An SDL value never owns recursively nested children, and generated roots have no fabricated source span (`dec:sdlserde:source-identity`), (`def:sdlserde:document-model`), (`def:sdlserde:occurrences`), (`def:sdlserde:equality`).

**Signature (Builder input and views)** · `sig:sdlserde:guide-builder` The builder renders (`alg:sdlserde:model-builder`) as one typed input grammar and is frozen. A caller opens a production with `begin`, a list with `begin_list` and a present optional production with `begin_present`, records an absent one with `set_absent`, supplies text and flags with `set_text`, `set_text_copied` and `set_flag`, adds a name or location occurrence inside a list with `push_text` or `push_text_copied`, adds an explicit metered copy of an existing occurrence with `push_copy`, and closes the innermost frame with `end`. The productions, roles and their order are the inventory of (`tab:sdlserde:definitions`) and (`tab:sdlserde:supporting-model`) in the grammar field order of (`tab:sdlserde:event-fields`). A borrowed `set_text` keeps an unchanged source slice for `'src`; a copied form admits storage and copies before returning. Each call admits its work before checking or copying content and refuses a field out of order, an empty required block, a bare extension, NonNull directly inside NonNull or a keyword enum value with `ModelShape`; `end` returns the typed coordinate of a closed production that has one. Reading uses the same vocabulary: `RootRef::cursor` yields `ModelEvent` values in grammar field order, and `skip` passes a whole production through its matching-end coordinate without visiting its children. Structural equality compares corresponding events in order: variant, kind or role, then Boolean or text length and unsigned text octets from the start until a difference, admitting each next logical comparison block in full before its first octet. A mismatch retains that block's charge. `try_clone_in` uses the same flat order; no derived recursive `PartialEq`, `Clone`, `Hash` or `Debug` walks a model (`dec:sdlserde:operation-order`), (`def:sdlserde:equality`), (`def:execution:account-primitive-blocks`).

**Listing (Model declarations)** · `listing:sdlserde:guide-model-signatures` All stored text is either a source borrow or admitted owned text; private record layout and range indices are not public ABI. A `StoredText::Borrowed` points to the parallel source-lifetime borrow held by the document or component owner at that record index; that physical sidecar is included in the record's fixed 128-logical-byte slot, so it creates no separate logical reservation or copy. `StoredText::Owned` names admitted octets in the model store. The builder retains borrowed leaves until it transfers the owner; a copied or transformed leaf enters the owned text store before its temporary source expires. The declarations shown are frozen. `SdlComponent` owns one Definition, TypeReference or ConstValue root in its own flat store with its store anchor and closing tickets. `Builder::finish_component(kind)` requires exactly one completed root of the requested category, valid ownership edges and no open frame; it neither makes an empty document nor a synthetic definition (`dec:sdlserde:component-store`), (`dec:sdlserde:serde-text-lifetimes`), (`dec:sdlserde:storage`), (`dec:sdlserde:source-identity`).

```rust
// pn_sdl_serde::model
pub struct SdlDocument<'src, S: ModelStore> { /* store, parallel borrowed leaves, close ticket */ }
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
    End(Production),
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
pub struct SdlComponent<'src, S: ModelStore> { /* one root, flat store and close tickets */ }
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

**Signature (Resource boundary)** · `sig:sdlserde:guide-resources` `Resources` supplies borrowing permits, reservations and `Stop`, and an owned `Closing` ticket without the productive borrow. `Session` binds the caller's selected lane for productive work; nested syntax calls forward that same lane. The rules-owned `AccountResources` accepts `&Lane<'_>`; a serial caller selects `LaneAccount::root` or `OwnedAccount::root_lane`, and a nested or forked caller passes its selected lane. `Context` supplies serial setup and observation. The associated `Stop` implements `Debug` for native Serde's error bound; `Text` provides a borrowed string view and `Frozen` a borrowed byte view while each retains its owned close authority. A provider's `Anchor` converts without allocation into the leaf crate's type-erased `Anchor`, which `SourceId` and `StoreId` hold in separate typed domains. After admission, `Anchor::try_from_admitted` allocates an empty `Rc<Option<O>>`, keeps `O` outside until that allocation succeeds, installs it through exclusive access before cloning a handle, and returns `O` on allocation failure. The common binding's `AccountAnchorOwner` contains the anchor payload and original `OwnedClosingLease`; its resident release records the physical outcome and its original lease settles at the declared checkpoint, with unsuccessful settlement retained in the account. Physical reference-count transitions choose no charged operand or settlement checkpoint (`dec:execution:account-owned-provider`), (`dec:sdlserde:source-identity`). Its admission and qualification are recorded under (`listing:sdlserde:guide-lexical-signatures`). `Session`, store and output operations freeze their names, parameter roles and order, and result classes. Reservation start, backing acquisition or failure, custody, and release completion are distinct operations. A `Closing` ticket survives the productive session, enlarges before growth, settles only prepaid work and returns its ticket and resource on failed consuming close. A store or output failure retains its owned resource for closing and yields no completed model or text. The provider owns typed storage and output admission, including their internal logical requests; syntax admits its separate inspection and structural work once (`assum:sdlserde:resource-handoff`), (`dec:sdlserde:resource-binding`), (`dec:sdlserde:source-identity`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-reservation-custody`).

**Listing (Resource declarations)** · `listing:sdlserde:guide-resource-signatures` These declarations are frozen guide renderings of the resource port. The port spells logical syntax operations. `Primitive` operands are checked logical extents or natural-number limb counts, never native layout sizes or numbers of physical calls. `StoredText` keeps a borrowed leaf or an admitted `TextSlot` without making a temporary decoder borrow persistent. `ModelStore` reads flat records and text under any provider's session and borrows the store for the read. Writes are provider operations on the provider's own `Store`: `reserve_store`, `push_record` and `push_text` follow admitted growth before returning a checked logical slot, so each enlarged close authority stays in the store type that holds it. `SpanRows` behind the non-generic `SourceMap` keeps the row sequence in the leaf crate and the provider's owned close authority as an `Anchor` made by `Anchor::try_from_admitted`. `empty` allocates nothing; `try_grow` acquires physical rows for an admitted logical capacity fallibly, installs the new owner and returns the prior one, which the provider drops only after the last charged move; `try_push` fills an admitted slot and returns the row when none is free. The owner's physical allocation is covered by its capacity's row reservation, not another logical request. A later lookup reads the concrete row independent of the provider that built it. `CloseQuote` constructors use checked logical extents and reservation roles; they do not inspect physical backing. `Reservation::failed` takes the observed backing failure and returns the provider stop without adding live capacity. `Output` owns the provider's `Sink` backing, which holds the abort authority; a provider's `begin_output` wraps its admitted sink with `Output::new`, which allocates and admits nothing. That backing reserves 1,024-octet resident pages from output origin before their first octet, treats append partitioning as physical, admits the one complete logical output write at completion, and yields `Frozen` only after successful freeze; failure retains its buffer and close authority. A copied source uses a separate byte backing because invalid UTF-8 remains source evidence until lexical inspection. Public declarations receive documentation and `Debug` without input-sized unaccounted walks. Neither `Send` nor `Sync` is promised for the common local binding (`dec:sdlserde:resource-binding`), (`dec:sdlserde:storage`), (`def:sdlserde:account-schedule`), (`dec:execution:account-capability-limits`).

```rust
// pn_sdl_serde::resources
pub trait AnchorOwner: 'static {}
impl<O: AnchorOwner> AnchorOwner for Option<O> {}
// Debug is written by hand and prints neither owner payload nor retained cause.
#[derive(Clone)]
pub struct Anchor { owner: std::rc::Rc<dyn AnchorOwner> }
impl Anchor {
    pub fn try_from_admitted<O: AnchorOwner>(owner: O)
        -> Result<Self, (O, crate::error::HostFailure)>;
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
    owner: Option<Anchor>,
}
impl SpanRows {
    pub const fn empty() -> Self;
    pub fn occupied(&self) -> usize;
    pub fn capacity(&self) -> usize;
    pub fn try_grow(&mut self, capacity: usize, owner: Anchor)
        -> Result<Option<Anchor>, (Anchor, crate::error::HostFailure)>;
    pub fn try_push(&mut self, row: SpanRow) -> Result<(), SpanRow>;
    pub fn get(&self, ordinal: usize) -> Option<&crate::source::Span>;
}
pub enum Primitive { InspectBytes(usize), WriteBytes(usize), CopyBytes(usize),
    FixedWords(usize), NaturalAdd { left_limbs: usize, right_limbs: usize },
    NaturalMultiply { left_limbs: usize, right_limbs: usize },
    NaturalCompare { left_limbs: usize, right_limbs: usize },
    StructuralEnter, StructuralExit, StructuralOwnerTest, IndexedAccess,
    Allocate { logical_bytes: usize },
    Reserve { logical_bytes: usize }, AdapterDispatch, ObserveCancellation }
pub trait Admission { type Stop; fn start(self) -> Result<(), Self::Stop>; }
pub trait DepthGuard {}
pub trait Resources {
    type Stop: core::fmt::Debug;
    type Store: ModelStore;
    type Text: AsRef<str> + core::fmt::Debug;
    type Frozen: AsRef<[u8]> + core::fmt::Debug;
    type Anchor: Into<Anchor> + Clone + core::fmt::Debug;
    type CopiedSource: SourceBacking;
    type Sink: OutputBacking<Stop = Self::Stop, Frozen = Self::Frozen>;
    type Closing: Closing;
    type Reservation: Reservation<Stop = Self::Stop>;
    type Permit<'a>: Admission<Stop = Self::Stop> where Self: 'a;
    type Depth<'a>: DepthGuard where Self: 'a;
    fn admit(&self, primitive: Primitive) -> Result<Self::Permit<'_>, Self::Stop>;
    fn enter_depth(&self) -> Result<Self::Depth<'_>, Self::Stop>;
    fn hold_owned_close(&self, logical_cost: CloseQuote)
        -> Result<Self::Closing, crate::error::Error<Self::Stop>>;
    fn reserve_resource(&self, role: ResourceRole, logical_capacity: usize,
        close: CloseQuote) -> Result<Self::Reservation, crate::error::Error<Self::Stop>>;
    fn admit_custody(&self, role: ResourceRole, logical_capacity: usize,
        close: CloseQuote) -> Result<Self::Reservation, crate::error::Error<Self::Stop>>;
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
    fn new_span_rows(&self) -> Result<SpanRows, crate::error::Error<Self::Stop>>;
    fn push_span(&self, rows: &mut SpanRows, ordinal: usize,
        span: crate::source::Span) -> Result<(), crate::error::Error<Self::Stop>>;
    fn begin_output(&self) -> Result<Output<Self>, crate::error::Error<Self::Stop>>
        where Self: Sized;
    fn new_anchor(&self, role: ResourceRole, close: CloseQuote)
        -> Result<Self::Anchor, crate::error::Error<Self::Stop>>;
}
pub trait Closing {
    type Stop<'a> where Self: 'a;
    fn enlarge(&mut self, quote: CloseQuote) -> Result<(), Self::Stop<'_>>;
    fn settle(&mut self, quote: CloseQuote) -> Result<(), Self::Stop<'_>>;
    fn close(self) -> Result<(), Self> where Self: Sized;
}
pub enum ResourceRole { ModelRecords, OccurrenceSpans, ChildLists,
    FrameStack, ResidentText, CopiedSource, SourceAnchor, ModelAnchor,
    TokenDescriptor, FailureRelay, ResidentOutput }
pub struct CloseQuote { /* exact prepaid logical work and capacity */ }
impl CloseQuote {
    pub fn for_resource(role: ResourceRole, logical_capacity: usize)
        -> Result<Self, crate::error::HostFailure>;
    pub fn for_growth(role: ResourceRole, old_capacity: usize, new_capacity: usize)
        -> Result<Self, crate::error::HostFailure>;
    pub fn for_abort(role: ResourceRole, retained_extent: usize)
        -> Result<Self, crate::error::HostFailure>;
}
pub trait Reservation {
    type Stop;
    fn start(&mut self) -> Result<(), Self::Stop>;
    fn acquired(&mut self) -> Result<(), Self::Stop>;
    fn failed(&mut self, cause: crate::error::HostFailure) -> Self::Stop;
    fn release(&mut self) -> Result<(), Self::Stop>;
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
pub struct Session<R: Resources> { provider: R }
impl<R: Resources> Session<R> {
    pub fn new(provider: R) -> Self;
    pub fn provider(&self) -> &R;
}
```

**Signature (Rules-owned account receiver)** · `sig:sdlserde:guide-account-receiver` The rules-owned binding borrows the selected `Lane`, retaining its coordinate for every primitive, reservation, failure and closing checkpoint. A nested call forwards that lane; a forked call binds its selected child or continuation lane. A serial caller obtains its lane through `LaneAccount::root` or, when retained ownership is required, consumes the context into `OwnedAccount` and uses `root_lane` before borrowing productive access. Promotion failure returns the context, and a borrowed-only lane returns `OwnerRequired` before retained acquisition. The binding forwards permits and reservation start, acquisition, custody and release completion to the lane, and wraps `OwnedClosingLease` for returned resources. `Stop` borrows the retained original cause; no failure copy or fresh admission is required to report it. Internal account borrows end before callbacks. The local loan and owned ticket promise neither Send nor Sync (`dec:sdlserde:resource-binding`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-owned-closing`), (`listing:execution:account-capability-types`). Unresolved: qualification of the production binding and of a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`).

**Listing (Account receiver declaration)** · `listing:sdlserde:guide-account-receiver` `AccountResources::new` creates no account or allocation. The `Resources` implementation fixes `Stop` to the original account's borrowed `Stop<'account>` and maps each associated storage type to the owned or borrowed capability below. `AccountStore`, `AccountText`, `AccountFrozen`, `AccountCopiedSource` and `AccountClosing` contain owned data and original owned close authority, not the short lane-handle loan; `AccountSink` and the admission, depth and reservation wrappers remain scoped to the productive account loan. `AccountStore` implements `ModelStore`, `AccountText` and `AccountFrozen` implement their read views, `AccountCopiedSource` implements `SourceBacking`, `AccountSink` implements `OutputBacking`, and the four capability wrappers implement `Closing`, `Admission`, `DepthGuard` and `Reservation` respectively. `OwnedSource<AccountCopiedSource>` is the parser's copied-source field and carries neither `'loan` nor `'account`. `AccountResources::admit` quotes a `PrimitiveCost` and forwards to `Lane::admit`; `enter_depth` proposes the next absolute depth as the `proposed_depth` operand of that same `Lane::admit`, the lane having no separate depth capability, and a return does not lower the recorded peak (`def:execution:account-permit-state`); `reserve_resource` and `admit_custody` forward to their matching lane capabilities, and each permit starts before backing or content inspection. The `OwnerRequired` from `hold_owned_close` maps to `UnsupportedCapability { capability: "owned-closing" }` before acquisition, while `Stopped` retains the original stop. `new_store`, `reserve_store`, `push_record`, `push_text`, `copy_text`, `copy_source`, `new_span_rows`, `push_span`, `begin_output` and `new_anchor` use those permits and reservations, move retained authorities through `into_owned` on the selected owned-backed lane, and preserve the original resource and ticket on failed acquisition or close. The caller owns the promoted account while the selected lane is borrowed, and its final report waits for every retained model, output and owned closing ticket to settle (`dec:sdlserde:resource-binding`), (`def:sdlserde:errors`), (`dec:execution:account-retained-binding`), (`dec:execution:account-owned-closing`), (`dec:execution:account-closing-transitions`).

```rust
// pn_graphql_cbor::sdl_resources
use pn_cbor_serde::account::{Lane, Stop, OwnedClosingLease, Permit};
pub(crate) struct AccountResources<'loan, 'account> {
    lane: &'loan Lane<'account>,
}
impl<'loan, 'account> AccountResources<'loan, 'account> {
    pub(crate) fn new(lane: &'loan Lane<'account>) -> Self;
}
pub(crate) struct AccountStore { /* owned flat records, text and closing authority */ }
pub(crate) struct AccountText { /* owned decoded text and closing authority */ }
pub(crate) struct AccountFrozen { /* owned bytes and closing authority */ }
pub(crate) struct AccountCopiedSource { /* owned raw bytes and closing authority */ }
pub(crate) type ParserCopiedSource = pn_sdl_serde::source::OwnedSource<AccountCopiedSource>;
pub(crate) struct AccountAnchorOwner { lease: OwnedClosingLease, /* opaque identity */ }
impl pn_sdl_serde::resources::AnchorOwner for AccountAnchorOwner {}
pub(crate) struct AccountClosing { lease: OwnedClosingLease }
pub(crate) struct AccountPermit<'account> { inner: Permit<'account> }
pub(crate) struct AccountDepth<'account> { /* depth level admitted on the selected lane */ }
pub(crate) struct AccountReservation<'account> {
    /* reservation permit, pending backing or retained capacity on the selected lane */
}
pub(crate) struct AccountSink<'account> { /* output pages and abort authority */ }
impl<'loan, 'account> pn_sdl_serde::resources::Resources
    for AccountResources<'loan, 'account> {
    type Stop = Stop<'account>;
    type Store = AccountStore;
    type Text = AccountText;
    type Frozen = AccountFrozen;
    type Anchor = pn_sdl_serde::resources::Anchor;
    type CopiedSource = AccountCopiedSource;
    type Sink = AccountSink<'account>;
    type Closing = AccountClosing;
    type Reservation = AccountReservation<'account>;
    type Permit<'a> = AccountPermit<'account> where Self: 'a;
    type Depth<'a> = AccountDepth<'account> where Self: 'a;
    // Productive methods forward through self.lane; each retained result owns its close.
}
```

**Signature (Source and failure shape)** · `sig:sdlserde:guide-source-failure` A parsed root retains the original source and an occurrence span side table; a generated root has no such table. The design fixes the error classes and each payload's content; the Rust payloads below render that content and are frozen, typed rather than formatted strings. Source and model failure do not consume a caller-owned source buffer. Any incomplete builder or decoder buffer is closed through its already held authority; dropping a returned document takes only the resident, prepaid close path (`def:sdlserde:source-evidence`), (`def:sdlserde:errors`), (`dec:sdlserde:resident-storage`).

**Listing (Source and failure declarations)** · `listing:sdlserde:guide-source-failure-signatures` `Stop` is opaque to SDL; the account adapter preserves its original cause. `SourceMap::new` obtains provider-owned `SpanRows` with no row capacity; each `insert` asks that provider to admit, checks its ordinal and `start <= end`, then appends the ordinal and span before changing the table. The rows use a separate 128-logical-byte sequence with four slots on first insertion and doubling thereafter; an occupied replacement slot moves in increasing index order through its charged 128-read and 128-write block. The map retains its row backing and original owned close authority independently of a later lookup's provider. `Parsed::from_parts` is crate-visible: it takes a completed document, the retained source and map in that order, checks each span's source owner and `end <= source.bytes().len()`, then transfers all three into one owner; a failed check leaves its inputs under their prior prepaid custody. `ParsedRoot` applies the same checks to the map and a completed `SdlComponent`; the printer's `ParsedComponent` sum selects it for a non-document root under (`dec:sdlserde:component-store`). A syntax failure carries an actual token kind or End, expected production or static token set, primary span and optional opener. An outside Serde event with no source span uses `UnsupportedSerdeShape(ProtocolFailure)` with fixed code, optional event ordinal and expected role; `InvalidEventOrder` belongs there, never in `SyntaxCode`. A model failure carries a coordinate and field role. `SerdeOperation::begin` reserves one `FailureRelay` record with prepaid close before issuing participants, and its shared view gives the wrapper or seed and backend the same typed-failure relay. Each prescribed generic-call outcome checks the relay tag once within that action's administration, with zero extra W, before accepting success; a swallowed sentinel cannot turn a retained typed failure into success. The operation owner closes the relay after its participant borrows end (`dec:sdlserde:serde-operation`), (`def:sdlserde:errors`), (`dec:sdlserde:error-order`), (`def:sdlserde:source-evidence`), (`dec:sdlserde:storage`).

```rust
// pn_sdl_serde::source
pub struct Parsed<'src, S: ModelStore> { /* model, source, spans and close ticket */ }
pub struct SourceMap { rows: crate::resources::SpanRows }
impl SourceMap {
    pub fn new<R: Resources>(session: &Session<R>) -> Result<Self, Error<R::Stop>>;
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
#[derive(Debug)]
pub struct HostFailure { pub requested: Option<usize> }
```

**Argument (Ownership across failure)** · `arg:sdlserde:guide-failure-ownership` `Lexer::next_token` consumes only the prefix it has admitted and leaves its cursor at the first failure. First recognition charges its scan and retains one 128-logical-byte descriptor and closing hold. Every later peek at that unconsumed occurrence, and consumption of a peeked token, charges structural entry, the ordered singleton lookup, checked access and exit even when a physical cache holds the descriptor. A cold cache reconstructs it from retained source within the finite source-extent bound without another charged preparation. A fresh `next_token` recognizes and consumes once; repeated End remains the same terminal occurrence. A source backing failure or ended action retains its owner and yields no completed token. `Builder::finish_document` returns a document only after its frames close and a definition exists; failed finish closes incomplete private storage without exposing a partial document. A bounded allowance is exhausted only when the next prescribed admission cannot fit and is refused, not when usage exactly reaches its ceiling. After that refusal, no new productive work starts in any lane or operation sharing the refusing account; only closing admitted before refusal and its reserved exhaustion reporting proceed. Another account's work is unaffected (`dec:sdlserde:token-occurrences`), (`dec:sdlserde:error-order`), (`alg:sdlserde:model-builder`), (`def:execution:account-action-ending`), (`rule:execution:no-calls-after-exhaustion`).

**Signature (Owner-local test support)** · `sig:sdlserde:guide-test-support` The package supplies `pn_sdl_serde::test_support` under the non-default `test-support` feature. It repeats the accepted `Site`, `Event`, `EventKind`, `Trace`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` shapes and derives of (`def:testing:shared-events`), (`def:testing:shared-inspection`) and (`dec:testing:shared-derives`) with owner `pn-sdl-serde`; those spellings are settled by the testing guide. `SdlCase` holds one input and its expected ordered model events; `LexicalCase` holds one input and its expected token kinds and checked spans. `MeterRecorder` is the package-local recording `Resources` provider; it selects an admission refusal by its logical event ordinal and exposes its trace for inspection. `inspect_model` borrows a coherent model immutably and reports only predicates it checked. These declarations are frozen guide renderings of (`tab:testing:design-adapters`); a recorder is test support, not evidence that a production provider is qualified. No item in this module depends on CBOR, CDDL, document or execution packages (`dec:testing:design-text-provider`), (`dec:testing:shared-features`).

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
pub struct MeterRecorder { /* event trace, admitted storage and closing tickets */ }
impl MeterRecorder {
    pub fn new() -> Self;
    pub fn refuse_at(admission_ordinal: usize) -> Self;
    pub fn trace(&self) -> &Trace;
}
impl crate::resources::Resources for MeterRecorder { /* package-local associated types */ }
pub fn inspect_model<S: crate::resources::ModelStore>(
    model: &crate::model::SdlDocument<'_, S>) -> Inspection;
```

## Model, source and lexical construction · `sec:sdlserde:guide-construction`

**Procedure (Flat records)** · `alg:sdlserde:guide-flat-records` Implement `model.rs` with one ordered record array, separate admitted text blocks and child-range coordinates. An explicit stack carries the open production, parent index and next field; closing a frame writes its matching end and child range. Typed handles carry the retained store anchor and record index; access tests the anchor by the four-W owner comparison, then checks the index before indexing. Keep optional absence separate from a present nonempty block, and preserve duplicate names, directive applications, roots and object fields as distinct records. Refuse an empty document, empty explicit grammar blocks, a reused occurrence and a foreign coordinate, but leave type existence and uniqueness to rules (`def:sdlserde:occurrences`), (`tab:sdlserde:definitions`), (`alg:sdlserde:model-builder`).

**Procedure (Source retention)** · `alg:sdlserde:guide-source-retention` Implement `source.rs` with a checked half-open byte span per parsed occurrence and an exact source handle. Check `start <= end <= source.bytes().len()` and compare retained owner anchors with one four-W structural owner test and ordinary administration before resolving a span; then use the typed occurrence coordinate for an accounted indexed access. Compute one-based line and scalar-column positions by an admitted scan from source origin to the requested offset, including UTF-8 and newline inspection; a physical newline index preserves that trace. LF, CRLF and lone CR each advance one line. A distinct intake enters one source-intake continuation with a structural entry, reserves one resident 128-logical-byte opaque owner anchor with prepaid close, makes one fallible local backing acquisition, associates the source and exits before returning its handle; reborrowing and `OwnedSource::copy_in` retain that anchor, and release waits until presentable spans settle. A replacement provider that needs contention fixes a positive finite association-attempt parameter at setup, default one; neither that parameter, the number of attempts used nor a machine pointer width changes the charge. An owned-source intake reserves storage and cleanup, then copies bytes before releasing the caller borrow. Generated models have no source position, and equal bytes establish no source identity (`dec:sdlserde:source-identity`), (`def:sdlserde:source-evidence`), (`tab:execution:account-primitive-charges`), (`dec:sdlserde:storage`).

**Procedure (Single lexical machine)** · `alg:sdlserde:guide-lex-machine` Implement `lexer.rs` as a byte cursor with modes for ignored input, names, numbers, ordinary strings and block strings. Its logical unconsumed occurrence retains the source anchor, language, start, recognized kind and end offset with a 128-logical-byte descriptor and closing hold until consumption or cursor close. Admit the first recognition scan from the retained immutable source; a later peek or consumption of a peeked token uses structural entry, default ordered lookup of the singleton descriptor, checked access and exit. Compare the key's anchor by the four-W owner test, then language by one fixed scalar comparison, then start offset by natural comparison. Physical eviction triggers finite reconstruction over at most the remaining source extent n consuming transitions plus one terminal transition, with at most four octets inspected per transition, and adds no charged preparation. A fresh `next_token` recognizes and consumes once; End stays unconsumed for repeated use. Admit full 1,024-octet blocks before inspected bytes, including an early mismatch. Separate UTF-8 and block-decoding passes receive their own charge. Ignore spaces, tabs, commas, BOM and line terminators outside tokens; charge comments until a line ending. Recognize `...` as one punctuator and refuse stray dots. Names use ASCII GraphQL spelling, while keywords remain Name tokens. SDL and executable parsing share this machine (`sig:sdlserde:lexer`), (`dec:sdlserde:token-occurrences`), (`alg:sdlserde:lexical-admission`), (`def:execution:account-primitive-blocks`).

**Procedure (Number and string leaves)** · `alg:sdlserde:guide-leaves` Scan an optional minus, the zero or nonzero integer branch, an optional nonempty fraction and an optional nonempty exponent; preserve the exact lexeme and refuse `01`, `1.`, `1e`, `1abc` and `1...` at the lexical boundary. Recognize triple quote before ordinary quote. Validate escapes and raw-control rules while retaining original spans; decode ordinary strings and block indentation through admitted buffers, borrowing unchanged text only when source lifetime permits. No replacement character repairs malformed UTF-8 or escapes (`alg:sdlserde:numbers`), (`alg:sdlserde:strings`). The Unicode edge follows (`open:sdlserde:guide-unicode`).

**Procedure (Syntax lookup order)** · `alg:sdlserde:guide-lookup-order` Contextual names use the common default ordered linear lookup. Compare exact UTF-8 length, then unsigned octets from the start until a difference, admitting the complete next comparison block before inspection; a physical index preserves this trace. The top-level candidate order is `schema`, `scalar`, `type`, `interface`, `union`, `enum`, `input`, `directive`, `extend`; after `extend`, omit the final two. Constant keywords are `true`, `false`, `null` before an enum-name alternative. Root operations are `query`, `mutation`, `subscription`. Directive locations take executable entries before type-system entries, each in (`tab:sdlserde:supporting-model`) order. `implements`, `repeatable` and `on` each have one candidate at their production site. Serde root markers use Document, Definition, TypeReference, ConstValue order; event tags use Begin, Text, Flag, Absent, End order, and field, kind and role candidates use their first occurrence in (`tab:sdlserde:event-fields`). A miss takes the grammar's name alternative or refusal, not schema resolution. These are serial lookups; a returned refusal stops at its prescribed position (`dec:sdlserde:syntax-recognition`), (`dec:sdlserde:operation-order`), (`dec:execution:account-logical-lookup`), (`def:execution:account-primitive-blocks`).

**Procedure (Shared constant and type readers)** · `alg:sdlserde:guide-common-parser` Implement the signatures in (`listing:sdlserde:guide-production-target`) in `lexer.rs` with explicit production frames. Each reader starts one target production, emits ordered events and original spans in a serial dependency, and calls the matching target finish only after its whole production. One token-demand gate serves all frames: it peeks once at first demand for an unconsumed occurrence, reuses the held descriptor for dispatch and returns through frames, and calls `next_token` once when a non-End token is consumed. It makes no prefetch after consumption and leaves a following delimiter held for the caller; End is peeked at most once and remains unconsumed. The type-reference reader completes its accounted temporary spine before emitting preorder events. The native SDL deserializer feeds shallow events to its seed; the executable parser supplies a target for its flat type/value records and adds variable-bearing values outside this constant grammar. An interrupted read leaves only private incomplete state for prepaid abort, returns the first reached cause, and exposes no completed result. The lexical call-site migration follows (`dec:graphql:rules-lexical-migration`), (`dec:sdlserde:shared-reader-output`), (`dec:sdlserde:operation-order`), (`alg:sdlserde:parse-machine`).

## Accounting and lifetime · `sec:sdlserde:guide-accounting`

**Argument (One cumulative provider)** · `arg:sdlserde:guide-one-account` A composed operation selects one `pn_cbor_serde::account::Context` with `Allowance`, `Ceilings`, `Count` and `begin` under (`sig:execution:account-selection-interface`). `None` selects the revision's bounded defaults, explicit bounded selection preserves zero ceilings, and explicit unbounded selection still counts. A serial caller consumes that context into `LaneAccount` and passes a shared borrow of `root`, or selects `OwnedAccount` before retained acquisition and passes `root_lane`; nested calls forward that lane and forked calls pass the selected child or continuation lane. Promotion failure returns the context, and a borrowed-only lane refuses retained acquisition with `OwnerRequired`. The SDL binding creates no local balance. Account outcome classes include `ActionEnded` alongside exhaustion, cancellation, host, source, storage and adapter causes; immediate `Stop` values borrow the original retained cause. A required operational failure latches the account-wide cause, while a finite-action ending, host failure or demonstrated supplier violation met in speculative work remains action-local until the question's returned values determine whether it is a diagnostic or the required outcome. The common capability for this classification is unresolved under (`open:execution:account-speculative-capability`); this facility prescribes only serial work and declares no speculative work of its own. Permits, reservations and closing tickets use the selected lane, with `OwnedClosingLease` retaining the owner and prepaid obligation beyond the productive call. The final report waits for those obligations; neither a dropped ticket nor a partial output claims completion (`dec:sdlserde:resource-binding`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-owned-closing`), (`dec:execution:account-started-failure`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Procedure (Admission and cleanup)** · `alg:sdlserde:guide-admission` Charge source inspection, first token recognition, model construction and rendering as distinct prescribed traversals; repeated token use takes the prepared-use trace regardless of cache state. Each primitive admission carries the account's common administration once, and the port adds no local metering charge of its own. Contiguous byte runs admit full 1,024-octet logical blocks before inspection, retaining the block's charge on an early mismatch. Record, child, span and frame sequences begin at zero capacity, request four 128-logical-byte slots on first insertion and double before insertion beyond capacity, admitting the full replacement before moving occupied slots. Move slots in increasing logical index order; each reached occupied slot is a separate 128-octet copy block charging 128 source reads and 128 destination writes, 256 base W, plus one ordinary administrative charge before its move. Capacity doubling, byte-capacity multiplication and the loop's index comparison and increment use the common exact-natural primitives in that order. Release the old reservation only after the final move; an empty replacement has no move block. Text, copied source and output reserve 1,024-octet logical pages from their content origins, including a full final short page, and empty sequences reserve nothing. Each source anchor, each model-store anchor, the cursor's retained token descriptor and each operation relay reserves one 128-logical-byte slot without growth. Logical requests and replacement capacities do not depend on host allocation size, page layout or spare buffers. The complete printer output is one logical write from output origin, regardless of append partitions. Before growth, quote productive work and enlarged prepaid closing work, including counter growth from holds; a refused admission leaves the previous resource and ticket intact. Temporary reservations close in reverse acquisition order; retained results close at their declared owner checkpoint, ordered by reservation occurrence rather than physical drop time. Under an account whose bounded allowance refuses the next prescribed admission, only its already admitted closing and reserved exhaustion reporting may proceed, in any lane or operation sharing it; other accounts are unaffected, and an ended action is not retried. A returned resident model or owned text carries its owned closing authority beyond the productive call, with iterative Drop and no new admission (`dec:sdlserde:storage`), (`dec:sdlserde:token-occurrences`), (`dec:sdlserde:error-order`), (`def:sdlserde:account-schedule`), (`dec:execution:account-closing-transitions`), (`def:execution:account-action-ending`), (`rule:execution:no-calls-after-exhaustion`).

**Argument (Finite syntax actions)** · `arg:sdlserde:guide-finite-actions` Source intake performs one local backing acquisition or at most the positive finite association-attempt parameter fixed at setup, default one; zero and unbounded settings fail configuration before admission. Token recognition and its cold reconstruction use finite checked source spans and offsets, with no external-progress retry; a remaining extent n bounds reconstruction by n consuming transitions plus one terminal transition. Model construction, event traversal, equality, copying and diagnostics consume finite checked record, text or source extents, with no retry based on a global issuance counter or physical cache. A host failure or final non-progress ending retains its source, descriptor, model buffer and prepaid release owner, returns the original cause and yields no completed syntax value. Re-entry on an ended handle returns that state without advancement or another settlement (`tab:execution:account-finite-families`), (`dec:sdlserde:source-identity`), (`dec:sdlserde:token-occurrences`), (`dec:sdlserde:operation-order`), (`def:execution:account-action-ending`).

**Caveat (Provider qualification)** · `cav:sdlserde:guide-provider-evidence` The common-account binding's account side is fixed by (`listing:execution:account-capability-types`); its SDL side is the port of (`listing:sdlserde:guide-resource-signatures`) under (`dec:sdlserde:resource-binding`), and its qualification needs the evidence of (`verif:sdlserde:resource-controls`). A detached caller-owned provider also needs actual read, write, refusal and retained close evidence with no CBOR, CDDL, document or execution dependency in its selected graph. `MeterRecorder` and the codec's account recorder supply traces only; neither qualifies either provider. No asynchronous close, runtime scheduling or resolver policy enters this resident syntax facility (`open:sdlserde:resource-reconciliation`), (`verif:sdlserde:resource-controls`), (`cav:sdlserde:external-serde`).

## Files and integration requests · `sec:sdlserde:guide-files`

**Procedure (Exclusive source)** · `alg:sdlserde:guide-file-recipe` The `pn-sdl-serde` builder writes `packages/sdl-serde/src/model.rs` for flat records, typed views and builder, `source.rs` for source and spans, `lexer.rs` for tokenization and decoding, and `resources.rs` for the lower resource facade. It writes `packages/sdl-serde/src/test_support/model_lexer.rs` with the SDL items of (`sig:sdlserde:guide-test-support`), and focused `packages/sdl-serde/tests/sdl_model_lexer.rs` with independent ordered-model and lexical cases. The `pn-graphql-cbor` builder writes `packages/graphql-cbor/src/sdl_resources.rs` for the common-account adapter, with its retained-close controls in that file's inline `#[cfg(test)]` module. No SDL Serde printer or executable grammar belongs in these leaves (`impl:sdlserde:production`), (`dec:sdlserde:ownership`).

**Procedure (Package integration requests)** · `alg:sdlserde:guide-package-requests` The `pn-sdl-serde` package integration owner creates `packages/sdl-serde/Cargo.toml` with workspace package metadata, no normal dependency in this facility (Serde belongs to the native text facility as its external language dependency), no feature gate on model/lexical/source/resources/error, a `[features]` table with `default = []` and `test-support = []`, and `pn-transport-test-fixtures` as a development dependency when that crate is admitted. It creates `src/lib.rs` with the crate attribute `#![warn(missing_docs, missing_debug_implementations)]` that the existing package roots carry, then `pub mod model; #[path = "lexer.rs"] pub mod lexical; pub mod source; pub mod resources; pub mod error; #[cfg(feature = "test-support")] pub mod test_support;`, places the frozen public failure declarations in its owned `src/error.rs`, and creates the support root `src/test_support/mod.rs` holding the accepted shared shapes named in (`sig:sdlserde:guide-test-support`) and `mod model_lexer; pub use model_lexer::{SdlCase, LexicalCase, ExpectedModelEvent, MeterRecorder, inspect_model};`. The `pn-graphql-cbor` package integration owner adds its dependency on `pn-sdl-serde` and on `pn-cbor-serde` with `default-features = false` and `features = ["serde"]` only for the rules-owned binding, because (`dec:execution:account-concrete-interface`) exposes the account under `serde` or `value` and the binding needs no value decoder, declares `pub(crate) mod sdl_resources;` in `src/lib.rs`, and adds a non-default `test-support` feature forwarding `pn-cbor-serde/test-support` for the binding's inline controls. The shared readers reside in `packages/sdl-serde/src/lexer.rs` and the binding in `packages/graphql-cbor/src/sdl_resources.rs`. The executable parser supplies rules callers and production-target adapters; the legacy compatibility migration replaces or retires the existing `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs`, with no old-helper preflight or fallback on the new parser route (`dec:sdlserde:ownership`), (`impl:sdlserde:production`), (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`).

**Procedure (Repository integration requests)** · `alg:sdlserde:guide-repository-requests` The harness integrator, which owns the root manifest and lock, the `.linter/` declarations and the verification entry as in (`alg:testing:shared-root-request`), appends `"packages/sdl-serde"` to root `Cargo.toml` workspace members and adds `pn-sdl-serde = { path = "packages/sdl-serde" }` under `[workspace.dependencies]`; it uses the existing workspace Serde dependency when the native Serde facility lands and regenerates root `Cargo.lock`. That owner registers the SDLSERDE code home by mirroring the existing CDDLSERDE entries: in `.linter/owners.toml` it adds `"SDLSERDE"` to `owners`, the partition `{ name = "sdl-serde-package", owner = "SDLSERDE", pattern = '%s"packages/sdl-serde/" *VCHAR' }`, and the `may_cite` pairs `{ owner = "SDLSERDE", target = "PNTRANSPORT" }` and `{ owner = "PNTRANSPORT", target = "SDLSERDE" }`, plus `{ owner = "GRAPHQLCBOR", target = "SDLSERDE" }` if the binding cites a label minted in the SDL package; in `.linter/policies.toml` and `.linter/lists.toml` it adds SDLSERDE rows for the same policies CDDLSERDE carries. It extends the applicable `ci/check.sh` and successor verification selections with the new package, its focused test target and the SDL commands of (`tab:testing:shared-support-commands`) when code exists, without changing unrelated gate policy. The verification owner adds the detached consumer `testing/verification/consumers/sdl-serde/` and its descriptor only with an admitted caller-owned provider. The status/README owner adds a guide navigation entry when this guide lands and records code implementation facts only at the code commit; the harness integrator, which owns the testing guide and its index, adds `packages/sdl-serde/tests/sdl_model_lexer.rs`, the support files `packages/sdl-serde/src/test_support/{mod,model_lexer}.rs` and the inline test module of `packages/graphql-cbor/src/sdl_resources.rs` to `docs/testing.md` only when each exists, and the status entry's owner records the deferred entries of (`cav:sdlserde:guide-backlog`) in the existing completion record (`dec:practice:code-home`), (`rule:testing:test-file-index`), (`impl:sdlserde:production`).

## Trace and verification · `sec:sdlserde:guide-verification`

**Table (Implementation trace)** · `tab:sdlserde:guide-trace` Each assertion runs in tests against the accepted signature; no new invariant is adopted by this table (`rule:practice:invariant-adoption`), (`verif:sdlserde:grammar-controls`).

|Region|Ground and argument|Assertion and broken control|
|------|-------------------|----------------------------|
|Flat model|(`def:sdlserde:occurrences`) retains ordered occurrences for later rules.|`sdl_model_lexer::duplicate_occurrences` compares two stored coordinates; a de-duplicating map must fail.|
|Source spans|(`def:sdlserde:source-evidence`) ties positions to exact bytes.|`sdl_model_lexer::crlf_span` checks half-open byte offsets and one line break; treating CRLF as two must fail.|
|Source identity|(`dec:sdlserde:source-identity`) distinguishes intake owners rather than content.|`sdl_model_lexer::source_identity` compares distinct equal-byte intakes, a reborrow and an owned copy; caller-supplied or recycled labels must fail.|
|Source intake bound|(`dec:sdlserde:source-identity`) fixes one local acquisition or a provider's positive finite association-attempt parameter.|`sdl_model_lexer::source_intake_end` reaches its last non-progress attempt, retains the owner and original cause, and rejects ended re-entry without another attempt.|
|Token occurrence|(`dec:sdlserde:token-occurrences`) gives first recognition and every repeated use distinct logical traces.|`sdl_model_lexer::peek_trace` checks the recognition trace once and the repeated-use boundary on every later peek or consumption, with the same charge for present, absent, evicted and contended physical caches.|
|Lookup and comparison|(`dec:sdlserde:syntax-recognition`) and (`dec:sdlserde:operation-order`) fix candidate order and full comparison blocks.|`sdl_model_lexer::lookup_trace` checks a miss in the first and a later comparison block with the entire block charged in both cases.|
|Shared readers|(`dec:sdlserde:shared-reader-output`) gives the caller one complete production.|`sdl_model_lexer::production_target` records typed events and the next delimiter; a copied intermediate component or early completion must fail.|
|Reader demands|(`alg:sdlserde:parse-machine`) fixes one peek per demanded occurrence and one consumption use per consumed token.|`sdl_model_lexer::production_target` counts recognitions and repeated-use boundaries through nested frame returns; a reader that peeks again at a frame return or prefetches after consumption must fail.|
|Number leaf|(`alg:sdlserde:numbers`) preserves syntax lexemes.|`sdl_model_lexer::number_boundary` refuses `1...`; splitting it into Int and Spread must fail.|
|String leaf|(`alg:sdlserde:strings`) decodes without repair and borrows unchanged text.|`sdl_model_lexer::string_decode` compares decoded bytes with literal expectations; a decoder that strips escapes without decoding them, or always copies, must fail.|
|Lexical refusals|(`def:sdlserde:lexical-refusals`) and (`dec:sdlserde:error-order`) report the first reached failure.|`sdl_model_lexer::lexical_refusals` checks code and offset; a lexer that skips a malformed byte or reports a later fault must fail.|
|Builder integrity|(`alg:sdlserde:model-builder`) refuses unrepresentable documents and closes incomplete storage.|`sdl_model_lexer::builder_refusals` checks the refusal and the close events; a builder returning a partial document must fail.|
|Component store|(`dec:sdlserde:component-store`) gives a standalone root its own store.|`sdl_model_lexer::component_store` finishes one TypeReference component and refuses a wrong category, a second root and an open frame; a component built as a document without definitions must fail.|
|Iterative walks|(`dec:execution:iterative-accounted-walks`) bounds call-stack use by explicit frames.|`sdl_model_lexer::deep_nesting` lexes, builds, compares, copies and drops beyond recursive depth; a recursive drop or comparison must overflow and fail.|
|Root borrow|(`sig:sdlserde:root-api`) lets one borrow lifetime stand for the source lifetime.|`sdl_model_lexer::root_borrow` compiles a function from `&'a SdlDocument<'src, S>` to `RootRef<'a, S>`; a private field that makes `SdlDocument` invariant in `'src` stops the target compiling.|
|Closing|(`dec:execution:account-cleanup-reservation`) holds release before growth.|`sdl_model_lexer::retained_close` refuses the next prescribed admission under its bounded account and settles that account's prepaid close without new admission; exact ceiling use alone does not stop it.|
|Logical storage|(`dec:sdlserde:storage`) fixes record growth and text pages from content origin.|`sdl_model_lexer::logical_storage` compares physical capacities and append partitions against one request and close trace.|
|Span storage|(`dec:sdlserde:storage`) assigns occurrence spans their own record sequence.|`sdl_model_lexer::span_rows` crosses its first growth and checks row order, per-slot copy charges, original owner and prepaid close.|
|Copied source|(`dec:sdlserde:source-identity`) retains one source anchor across an admitted byte copy.|`sdl_resources::tests::copied_source_owner` retains `ParserCopiedSource` after the lane-handle loan ends, including input with invalid UTF-8.|
|Output backing|(`def:sdlserde:account-schedule`) charges one complete logical output write.|`sdl_resources::tests::output_backing` compares append partitions, then tests successful freeze and failed abort with their retained closing authority.|
|Error surface|(`def:sdlserde:errors`) distinguishes unsupported capability and typed failures.|`sdl_model_lexer::error_debug` compiles the generic `Error<Stop>` and fixed-size payload `Debug` bounds without traversing source or model text.|
|Common binding|(`assum:sdlserde:resource-handoff`) forwards to the one common account and retains a closing lease.|`sdl_resources::tests::binding_retained_close` releases a retained model after that account's bounded allowance refuses the next admission, without new admission under it; a binding that borrows the productive context, or opens a second balance, must fail.|

**Table (Focused cases)** · `tab:sdlserde:guide-cases` The table specifies tests to implement. Literal inputs and expected bytes come from (`tab:sdlserde:byte-vectors`) through `pn_transport_test_fixtures::text::sdl_cases()`, whose owner allocates each cited vector identity; `␊` denotes byte 0a as in (`def:sdlserde:vector-notation`). Cases in `pn-sdl-serde` use its own `test_support`. The binding cases in `pn-graphql-cbor` use `pn_cbor_serde::test_support`, whose payloads (`sig:execution:account-recorder-interface`) fixes. Model cases drive the builder of (`sig:sdlserde:guide-builder`) through `MeterRecorder` under (`sig:sdlserde:guide-test-support`) (`sec:testing:shared-interface`), (`sig:testing:shared-account`).

|Case and file|Input and expected result|Support and fault boundary|
|-------------|-------------------------|--------------------------|
|`duplicate_occurrences`, `tests/sdl_model_lexer.rs`|Builder input for the constant of the duplicate-constant-fields row, `{a:1 a:2}`, retains two ObjectField occurrences with distinct coordinates, in order, each named `a`, with lexemes `1` and `2`. Its printed bytes are the native SDL Serde facility's evidence.|Independent builder oracle with no parser; `inspect_model` coverage complete; no semantic uniqueness check.|
|`peek_trace`, same file|Bytes `#x␊scalar X`: two `peek_token` calls and one `next_token` each yield Name `scalar` at span 3..9.|The first peek charges recognition and retains one 128-logical-byte descriptor; the second peek and consumption each charge structural entry, ordered singleton lookup with anchor, language and offset equality in that order, checked access and exit. Physical cache states give equal traces; a full second recognition charge fails.|
|`number_boundary`, same file|`01`, `1.`, `1e`, `1abc`, `1...` refuse with `InvalidNumber`; `-0`, `1.0`, `1e0`, `1E+00` keep exact raw lexemes and kinds Int, Float, Float, Float.|Lexer first-error site and raw span; numeric conversion is absent.|
|`crlf_span`, same file|Bytes `scalar X\r\nscalar Y`: the Name `Y` has span 17..18, line 2, column 8.|Raw byte oracle, not parser reprint; counting CRLF as two breaks gives line 3 and fails.|
|`source_identity`, same file|Two independent `Source::borrowed` calls on identical bytes have distinct owner anchors; a reborrow and `OwnedSource::copy_in` retain the first anchor and original offsets.|`SourceId::same_owner` charges one four-W structural owner test and administration regardless of pointer width or unrelated intake history; a stale span cannot resolve against the second intake.|
|`source_intake_end`, same file|A contended source provider with a positive finite attempts parameter reaches its final non-progress association attempt without issuing a handle.|The ended action retains owner and original cause; re-entry makes no new attempt or charge, and its finite settlement creates no completed source.|
|`production_target`, same file|`[Int!]` emits ordered TypeReference events and original spans; the following `)` remains the unconsumed logical occurrence. A constant `{a:1 a:2}` emits both ObjectField occurrences and finishes only after `}`; a `ProductionReader` stepped by `next_event` yields the same events, then `None` once. Through the token-demand gate, `[Int!])`, bytes `5b 49 6e 74 21 5d 29`, records five recognitions (`[` 0..1, `Int` 1..4, `!` 4..5, `]` 5..6, `)` 6..7) and four repeated-use consumption boundaries, with `)` held.|Recording target with a prepaid abort path; an injected target refusal exposes no output, and a reader that consumes `)`, records a sixth recognition or a fifth repeated-use boundary fails.|
|`string_decode`, same file|The input of the string-escapes row of (`tab:sdlserde:byte-vectors`), which spells `a` as a four-hex-digit Unicode escape followed by an escaped solidus and `\n`, decodes to owned bytes `61 2f 0a`; the block-value row `"""␊  a␊  b␊"""` decodes to `a␊b`; `"abc"` returns `DecodedText::Borrowed("abc")`.|`MeterRecorder` shows separate charges for each block-string pass; no replacement character appears.|
|`lexical_refusals`, same file|`a.b` refuses at offset 1; `"a␊b"` refuses the raw LF at offset 2; `"\x"` refuses with `InvalidEscape`; `X ` followed by byte ff returns Name `X`, then `InvalidUtf8` at offset 2.|Lexer first-error site; the token before the fault is returned unchanged.|
|`builder_refusals`, same file|`finish_document` with no definition refuses; a coordinate from a second document built from equal input is refused by the owner test before its index is checked; `finish_document` with an open frame refuses.|`MeterRecorder` close events for the incomplete storage; no document is returned.|
|`component_store`, same file|Builder input for the type reference `[Int!]` finished with `finish_component(ComponentKind::TypeReference)` returns one `SdlComponent` whose `root().at()` is a `RootAt::TypeReference`; the same input finished with `ComponentKind::ConstValue`, input holding a second completed root and input with an open frame each refuse with `ModelShape`.|`MeterRecorder` shows one model-store anchor reservation per builder and close events for refused storage; no empty document or synthetic definition is built.|
|`deep_nesting`, same file|100,000 nested `[` bytes lex as 100,000 punctuator tokens; a list type reference nested 100,000 levels deep is built, compared, copied and dropped under explicit unbounded selection.|Explicit frames only; drop records close events without admission.|
|`root_borrow`, same file|`fn shorten<'a, 'src: 'a, S: ModelStore>(d: &'a SdlDocument<'src, S>) -> RootRef<'a, S>` built from `SdlDocument::root` compiles, and a `RootRef` from a parsed document is passed to a function taking `RootRef<'_, S>`.|Compiler as oracle; a lost covariance fails the target's build rather than a runtime assertion.|
|`lookup_trace`, same file|A top-level keyword miss checks candidates in the order of (`dec:sdlserde:syntax-recognition`); model equality differs within its first and a later 1,024-octet text comparison block.|Recorded ordered length and octet comparisons charge each full admitted block even when the first compared octet differs.|
|`logical_storage`, same file|Insert a fifth model record after the first four, then build copied text across a 1,024-octet boundary under different physical capacities.|The logical record replacement reserves eight full 128-logical-byte slots; text reserves two 1,024-octet pages from origin; physical append partitions and capacities preserve those requests and the closing checkpoints.|
|`span_rows`, same file|Insert a fifth checked occurrence span after four, then read the first and fifth from a parsed owner.|The replacement reserves eight 128-logical-byte slots, moves the four occupied slots in index order with one 128-read and 128-write block each, and releases the old reservation after the last move.|
|`retained_close`, same file|A one-short selection refuses the next prescribed store growth under its bounded account, leaving the prior store and its close ticket; an exact selection completes even when usage equals its ceiling. A completed document retained after the productive call settles its prepaid close with no new admission under that account.|`MeterRecorder` admission and close trace; it qualifies no production provider.|
|`copied_source_owner`, inline test in `packages/graphql-cbor/src/sdl_resources.rs`|Copy source bytes containing invalid UTF-8, end the lane-handle loan and retain `ParserCopiedSource` for a later lexical refusal.|The copied backing owns the original byte reservations and close authority, preserves `SourceId`, and adds no source-copy request on later borrowing.|
|`output_backing`, same inline test|Append one output through different physical partitions, then freeze; inject a returned backing failure before freeze in a second case.|The complete logical write and page reservations agree across partitions; the failed output retains its buffer and prepaid abort ticket and yields no `Frozen`.|
|`error_debug`, `tests/sdl_model_lexer.rs`|Construct each fixed error alternative with an opaque `Stop: Debug`; format its structural tag without visiting source or model text.|Compiler checks the Serde bound and a long input leaves the fixed-size debug path unchanged.|
|`binding_retained_close`, inline test in `packages/graphql-cbor/src/sdl_resources.rs`|The same refusal and retained drop through the common account.|`AccountProbe` and `AllocationPlan` of (`sig:execution:account-recorder-interface`); the owned provider's admission and qualification remain under (`open:execution:account-owned-promotion`).|

**Verification (Selections and limits)** · `verif:sdlserde:guide-selections` Once implementation exists, run the repository's current `ci/check.sh` entry in its qualified environment and, from the repository root, the SDL gate and release commands and the rules/records gate and release commands of (`tab:testing:shared-support-commands`), which select `test-support` for `pn-sdl-serde` and `pn-graphql-cbor`; the focused target alone is `cargo +nightly test -p pn-sdl-serde --features test-support --test sdl_model_lexer --offline --locked --profile gate`. Detached consumer compilation and the read, write, refusal and retained-close cases run when the caller-owned provider is admitted. Select the same source and feature graph used by the accepted entry; no result is claimed by this guide. Compare SDL and executable token streams on ignored bytes, strings, number boundaries and query punctuation, and use independent model expectations rather than only round trips. Deep nesting must exercise iterative construction, equality, copying and cleanup beyond recursive call-stack depth. The SDL Serde printer's bytes and completion controls remain the later facility's evidence (`verif:sdlserde:grammar-controls`), (`verif:sdlserde:resource-controls`), (`verif:sdlserde:serde-controls`).

## Compatibility and conditions · `sec:sdlserde:guide-close`

**Argument (Consumer boundary)** · `arg:sdlserde:guide-compatibility` The package supplies a source-independent model and lexer; it does not reinterpret served SDL or publish a schema. Executable parsing compares its lexical errors, refusal order, feature graph and account charges against this shared interface. The rules owner checks type existence, directive applicability, contract carriers and resolver agreement against exact retained source, and a generated print is a separately completed snapshot. Library-assigned editions remain zero before stable; from stable, a changed mapping takes a new edition under (`dec:transport:stable-identities`) (`dec:sdlserde:served-handoff`), (`dec:sdlserde:printer-edition`).

**Caveat (Deferred tests)** · `cav:sdlserde:guide-backlog` The focused cases cover the named lexical boundaries, builder refusals, iterative walks and retained close; the following scenarios lie beyond that floor and are recorded in the existing completion record in the form of (`def:testing:deferred-test`). First, for `pn-sdl-serde` lexing: randomized differential token streams between the SDL and executable parser entries over generated ignored source, comments, strings and punctuation, at risk (`def:sdlserde:lexical-handoff`), which could reveal a divergent lexical error for an identical prefix; present evidence is the named comparisons of (`verif:sdlserde:grammar-controls`), limited to chosen inputs; it waits until the executable parser consumes the shared lexer, triggered by that adoption, and its owner is the executable parser's package owner. Second, for `pn-sdl-serde` model construction: extended random builder sequences across all definition and extension variants, at risk (`def:sdlserde:occurrences`), which could reveal a lost or reused occurrence under an unusual field order; present evidence is each variant's smallest and optional forms, limited to those shapes; its trigger is the accepted builder shape and its owner the `pn-sdl-serde` package owner. Third, for both packages: sustained create-and-drop churn of retained documents and text under bounded selections, at risk (`dec:sdlserde:storage`), which could reveal a held reservation that leaks across many retained results; present evidence is single retained-close cases, limited to one result; its trigger is the first long-lived consumer of retained models and its owner the SDL package owner with the binding's owner. These entries add no test file and replace no required case (`rule:testing:focused-floor`), (`rule:practice:completion-record`).

**Open Question (Unicode interpretation)** · `open:sdlserde:guide-unicode` Unresolved: the interpretation of supplementary source scalars and of paired versus isolated surrogate escapes. Settles with (`open:sdlserde:unicode-contract`). Complete October 2021 readiness and the affected vectors wait for it; if it needs a basis change, the policy-maker adopts that amendment in the transport basis record, as the design states. The scalar interpretation the design proposes is evidence for that decision, not an accepted extension or a hidden input cutoff (`open:sdlserde:unicode-contract`), (`dec:transport:specifiedby-departure`).

**Open Question (Remaining joins)** · `open:sdlserde:guide-ready` Production provider qualification follows (`open:sdlserde:resource-reconciliation`), the scalar interpretation follows (`open:sdlserde:unicode-contract`), and the admitted retained owner follows (`open:execution:account-owned-promotion`) and (`open:execution:account-retained-owner-lifetime`). Unresolved: the action-local diagnostic and account-only capability needed by an enclosing speculative operation. Settles with (`open:execution:account-speculative-capability`). The component owner follows (`dec:sdlserde:component-store`); source identity, shared readers, lexical call sites, account receiver and failure boundaries follow (`dec:sdlserde:source-identity`), (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`), (`dec:sdlserde:resource-binding`) and (`dec:execution:account-shared-borrow`). A recording provider alone establishes no production qualification (`dec:transport:component-guide-boundary`), (`crit:practice:finished-set`).

**Criterion (Evidence record)** · `crit:sdlserde:guide-examination` The SDL and Accounting contracts govern this guide; the existing status entry records remaining open conditions. Source, dependency graph, account traces and provider qualification supply the separate implementation evidence. The guide alone establishes neither a working package nor provider readiness (`rule:practice:commit-writer`), (`gate:practice:commit-publication`), (`cav:sdlserde:readiness`).
