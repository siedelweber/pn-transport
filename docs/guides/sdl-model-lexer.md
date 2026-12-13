# SDL model and shared lexical facilities · `guide:sdlserde:model-lexer`

**Abstract (Buildable boundary)** · `abst:sdlserde:model-lexer-scope` This guide specifies the `pn-sdl-serde` ordered SDL model, source evidence, resource facade and shared GraphQL lexer, together with the common-account binding in `pn-graphql-cbor`. It describes a change to build, not code already present at `eb441d267b2d21c3c3714518b5a44a129341c499`. Native Serde conversion, the edition-one printer and executable grammar follow as separate facilities. The lexical and model boundary follows (`dec:sdlserde:ownership`), (`impl:sdlserde:production`), (`def:practice:document-stages`).

## Interface contract · `sec:sdlserde:model-lexer-interface`

**Decision (Contract status and consumers)** · `dec:sdlserde:model-lexer-contract-status` This section is the change's Interface contract, and it freezes when the guide is accepted. Every declaration here that renders what the SDL design fixes, or delegates to the guide as a name, lifetime, width, field spelling or module path, is frozen: the module surface, the source and lexical declarations, the model with its builder, views, equality and copy, the source and failure payloads, the shared production readers and target, the `Session` and `Output` operation names, and the test-support vocabulary. The standalone component store remains **proposed** with its question in (`open:sdlserde:guide-component-store`), and the failure class of an exhausted source identity space is **proposed** with its question in (`open:sdlserde:guide-ready`). The resource port and Unicode interpretation remain **unresolved** under their named design questions; a signature generic over `R: Resources` freezes as written while the trait's own open items wait. `pn-graphql-cbor`'s executable parser consumes `lexical`, the SDL Serde facility consumes model, source, resources and lexical, and the rules and checked-view facilities consume typed SDL roots and exact source evidence (`dec:transport:component-guide-boundary`), (`dec:sdlserde:shared-reader-output`), (`dec:sdlserde:source-identity`), (`assum:sdlserde:neighbour-owners`).

**Signature (Feature and module surface)** · `sig:sdlserde:guide-modules` The `pn_sdl_serde` crate has no feature switch on its model, `lexical`, `source`, `resources` or `error` modules. The design's public `serde` module and its Serde dependency arrive with the later native text facility, which owns their manifest request; the design specifies no feature gate for that module, and the current change adds no context-free `Deserialize` or text printer. The public modules this change delivers are `model`, `lexical`, `source`, `resources` and `error`, with no crate-root re-exports, so callers import `pn_sdl_serde::lexical::LanguageEdition` and the other declarations by their module path. The owner-local `test_support` module exists only under the explicit, non-default `test-support` feature of (`def:testing:shared-events`). `pn_graphql_cbor::sdl_resources` is crate-visible and its constructor authority remains with the operation that holds the common account (`dec:sdlserde:ownership`), (`dec:sdlserde:serde-entry`), (`assum:sdlserde:resource-handoff`), (`dec:testing:shared-features`).

**Listing (Source and lexical declarations)** · `listing:sdlserde:guide-lexical-signatures` These declarations expose exact raw byte spans and one cached lookahead. `Span` and `SourceId` are `pn-sdl-serde`'s own types; a consumer with its own span maps from this one. `SourceId` has no public constructor or field: `Source::borrowed` obtains a fresh opaque identity from the source module for a distinct intake, while reborrowing or `OwnedSource::copy_in` retains that intake's identity. A private monotonic `AtomicU64` in `source.rs` issues values starting at one and never wraps or reuses a value. Each issuance is admitted once, at a fixed charge, before its first compare-and-exchange attempt; a retry caused by another thread's issuance belongs to that one admitted primitive, so the charge never depends on other threads. A failed issuance returns before source creation; exhaustion of the identity space returns `HostResource` with `requested: None`, which is **proposed**, with its question in (`open:sdlserde:guide-ready`). The identity is local to the running program, and a span cannot remain live across that program's end. Equal bytes never establish identity. `Source::borrowed` does not validate input bytes; `Lexer` validates them as it scans, preserving the first reached failure. `OwnedSource::copy_in` admits storage and its closing hold, copies the exact bytes and retains their offsets before releasing the caller's borrow (`dec:sdlserde:source-identity`), (`def:sdlserde:source-evidence`), (`sig:sdlserde:lexer`), (`dec:sdlserde:error-order`).

```rust
// pn_sdl_serde::source
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceId(u64); // source module assigns; no caller constructor
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span { pub source: SourceId, pub start: usize, pub end: usize }
#[derive(Clone, Copy, Debug)]
pub struct Source<'src> { bytes: &'src [u8], id: SourceId }
impl<'src> Source<'src> {
    pub fn borrowed<R: Resources>(bytes: &'src [u8], session: &Session<R>)
        -> Result<Self, Error<R::Stop>>;
    pub fn bytes(&self) -> &'src [u8];
    pub fn id(&self) -> SourceId;
}
pub struct OwnedSource<R: Resources> { /* admitted copy and its closing ticket */ }
impl<R: Resources> OwnedSource<R> {
    pub fn copy_in(source: Source<'_>, session: &Session<R>)
        -> Result<Self, Error<R::Stop>>;
    pub fn source(&self) -> Source<'_>;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'src> { pub kind: TokenKind, pub span: Span,
    pub raw: &'src [u8] }
pub struct Lexer<'src, 'op, R: Resources> { /* private cursor and one-token cache */ }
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

**Listing (Shared reader declarations)** · `listing:sdlserde:guide-production-target` These source and target borrows remain live across the explicit continuation stack; `parse_type_reference` and `parse_constant` each stop before the next delimiter, leave it in the lexer cache, and return no coordinate on lexical, target or account failure. On a failure after `begin`, the reader calls the target's `abort` once before returning the first reached cause. `ProductionReader` is the resumable machine both readers drive: `new` allocates nothing, each `next_event` returns the next located event in order or, once, `None` after the production's final End with the following delimiter still cached, and its frame storage is admitted through the session as it grows. A failure or `None` leaves it spent, and `abort` releases its private frames with prepaid authority. The native SDL deserializer calls `next_event` once per shallow event it serves, so it holds no buffered copy of a constant (`dec:sdlserde:shared-reader-output`), (`alg:sdlserde:deserialize`), (`alg:sdlserde:type-lookahead`).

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

**Signature (Model coordinates and roots)** · `sig:sdlserde:guide-model` The types below expose an ordered store by typed coordinates and are frozen. A coordinate is meaningful only with its originating store; the private store key prevents importing another document's index, and `SdlDocument::root` refuses a foreign coordinate with `ModelShape`. `RootRef<'a, S>` borrows a typed root and its backing store together, exactly as (`sig:sdlserde:root-api`) writes it: `SdlDocument` holds `'src` only in shared-borrow positions, so it is covariant in `'src` and a `&'a SdlDocument<'src, S>` coerces to `&'a SdlDocument<'a, S>`, which lets the one borrow lifetime stand for the source lifetime shortened to the borrow. The private layout must keep that covariance; no `Cell`, mutable reference or invariant generic may mention `'src`. Root, iteration, cursor, span, equality and copy operations take any `R: Resources`, so a model built under one provider can be written or compared under another, as the printer's `write` takes its model store independently of its provider (`listing:sdlserde:printer-guide-roots`). An SDL value never owns recursively nested children, and generated roots have no fabricated source span (`def:sdlserde:document-model`), (`def:sdlserde:occurrences`), (`def:sdlserde:source-evidence`), (`def:sdlserde:equality`).

**Signature (Builder input and views)** · `sig:sdlserde:guide-builder` The builder renders (`alg:sdlserde:model-builder`) as one typed input grammar and is frozen. A caller opens a production with `begin`, a list with `begin_list` and a present optional production with `begin_present`, records an absent one with `set_absent`, supplies text and flags with `set_text`, `set_text_copied` and `set_flag`, adds a name or location occurrence inside a list with `push_text` or `push_text_copied`, adds an explicit metered copy of an existing occurrence with `push_copy`, and closes the innermost frame with `end`. The productions, roles and their order are exactly the inventory of (`tab:sdlserde:definitions`) and (`tab:sdlserde:supporting-model`) in the grammar field order that (`tab:sdlserde:event-fields`) also follows, so the native SDL seed's events and an executable parser's constants drive the same calls. A borrowed `set_text` keeps an unchanged source slice for `'src`; a copied form admits storage and copies before returning. Each call admits its work before checking or copying content and refuses a field out of order, an empty required block, a bare extension, NonNull directly inside NonNull or a keyword enum value with `ModelShape`; `end` returns the typed coordinate of a closed production that has one. Reading uses the same vocabulary: `RootRef::cursor` yields `ModelEvent` values in grammar field order, and `skip` passes a whole production through its matching-end coordinate without visiting its children. `equivalent_structure` and `try_clone_in` render (`def:sdlserde:equality`) with paired flat cursors and charged comparisons; no derived recursive `PartialEq`, `Clone`, `Hash` or `Debug` walks a model, and `SdlDocument`'s `Debug` prints no input-sized content (`alg:sdlserde:model-builder`), (`def:sdlserde:occurrences`), (`dec:execution:iterative-accounted-walks`).

**Listing (Model declarations)** · `listing:sdlserde:guide-model-signatures` All stored text is either a source borrow or admitted owned text; private record layout and range indices are not public ABI. `SdlComponent` and `Builder::finish_component` are **proposed** under (`open:sdlserde:guide-component-store`); every other declaration is frozen.

```rust
// pn_sdl_serde::model
pub struct SdlDocument<'src, S: ModelStore> { /* private flat records and close ticket */ }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionRef { key: u64, index: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldRef { key: u64, index: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputValueRef { key: u64, index: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectiveRef { key: u64, index: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstRef { key: u64, index: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRef { key: u64, index: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node { Document, Definition(DefinitionRef), Field(FieldRef),
    InputValue(InputValueRef), Directive(DirectiveRef), Const(ConstRef), Type(TypeRef) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootAt { Document, Definition(DefinitionRef), TypeReference(TypeRef),
    ConstValue(ConstRef) }
// Clone, Copy and Debug are written by hand, with no bound on S.
pub struct RootRef<'a, S: ModelStore> { /* private borrow of the backing store and RootAt */ }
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
    // Proposed:
    pub fn finish_component(self) -> Result<SdlComponent<'src, R::Store>, Error<R::Stop>>;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
// Proposed:
pub struct SdlComponent<'src, S: ModelStore> { /* one root, its store and close ticket */ }
impl<'src, S: ModelStore> SdlComponent<'src, S> {
    pub fn root(&self) -> RootRef<'_, S>;
}
```

**Open Question (Component store)** · `open:sdlserde:guide-component-store` (`sig:sdlserde:root-api`) has `read_component` return a typed component root, and (`def:sdlserde:occurrences`) requires a document's definition list to be nonempty, so a lone type reference or constant cannot be returned as an `SdlDocument`, and the design names no store that owns it. `SdlComponent` and `Builder::finish_component` are therefore proposed: a component owns its own store, one closed root of the selected production, its span-free records and its closing ticket. The question for the SDL design owner is whether a component root owns a store of its own, distinct from a document, or is returned inside a document that carries no definition list. The printer's `read_component` result `ParsedComponent` waits on the same answer (`sig:sdlserde:root-api`), (`def:sdlserde:document-model`), (`listing:sdlserde:printer-guide-roots`).

**Signature (Resource boundary)** · `sig:sdlserde:guide-resources` Unresolved: the items of `Resources`, `ModelStore` and `Closing`, the `Primitive` roster, the storage behind `Output`, `OwnedSource` and `R::Text`, and the provider's `Send` and `Sync` status. Settles with (`open:sdlserde:resource-reconciliation`). Frozen around that join: the trait and type names, which the design fixes, the associated types `Stop`, `Store` and `Frozen`, which (`sig:sdlserde:root-api`) and (`def:sdlserde:errors`) name, and the `Session` and `Output` operations below, whose freeze covers their names, parameter roles and order, and result classes. A `Closing` ticket owns prepaid release authority and survives the productive `Session`; its only operations settle or release that authority and neither admits productive work. A store or output failure leaves its prior owned resource available for closing and never returns a completed model or text. The `Resources` implementor owns typed storage admission and output admission, including internal allocation requests; outer syntax code admits its own inspection and structural work without charging those internals twice (`assum:sdlserde:resource-handoff`), (`dec:sdlserde:storage`), (`dec:execution:account-cleanup-reservation`).

**Listing (Resource declarations)** · `listing:sdlserde:guide-resource-signatures` The trait items below are the unresolved port as this guide reads (`assum:sdlserde:resource-handoff`); a builder must not substitute them for the reconciled port. `ModelStore` shows only growth reservation: the typed record and text-block write, read and release operations that `model.rs` needs, and the bounds through which callers read `Text` and `Frozen`, settle with the same label, so `model.rs` is complete only once they do. The `Send` and `Sync` status of `Session`, `Lexer`, `Builder`, `SdlDocument`, `Parsed`, `Output` and closing tickets follows the provider's associated types; under the common binding they hold the account's `ClosingLease`, which is neither Send nor Sync (`dec:execution:account-capability-limits`). `Output` is borrowed mutably by the printer's `write` (`listing:sdlserde:printer-guide-roots`) and `Serializer::new` (`listing:sdlserde:printer-guide-traits`), so `freeze` and `abort` take `&mut self`, return the frozen bytes or settle the abort, and leave the output spent; a spent output refuses further appends. The completion token `CompleteText` belongs to the native Serde and printer change, which wraps the frozen bytes with the printer edition (`impl:sdlserde:production`), (`listing:sdlserde:printer-guide-failure`); this guide declares no completion token. Every public declaration in this contract implements `Debug` and carries documentation, derived where its fields allow and written by hand where it holds a provider, because the package root warns on a missing documentation comment or `Debug` implementation and the entry rejects warnings. Each `Primitive` contains an observed size of an actual backed operation; the provider accumulates these calls in widening counters rather than treating `usize` as an account ceiling (`dec:execution:account-widening-naturals`).

```rust
// pn_sdl_serde::resources; trait items unresolved at open:sdlserde:resource-reconciliation
pub enum Primitive { InspectBytes(usize), WriteBytes(usize), CopyBytes(usize),
    FixedWords(usize), NaturalAdd { left_limbs: usize, right_limbs: usize },
    NaturalMultiply { left_limbs: usize, right_limbs: usize },
    NaturalCompare { left_limbs: usize, right_limbs: usize },
    StructuralEnter, StructuralExit, IndexedAccess,
    Allocate { bytes: usize }, Reserve { bytes: usize },
    AdapterDispatch, ObserveCancellation }
pub trait Admission { type Stop; fn start(self) -> Result<(), Self::Stop>; }
pub trait DepthGuard {}
pub trait Resources {
    type Stop;
    type Store: ModelStore<Stop = Self::Stop>;
    type Text;
    type Frozen;
    type Closing: Closing<Stop = Self::Stop>;
    type Permit<'a>: Admission<Stop = Self::Stop> where Self: 'a;
    type Depth<'a>: DepthGuard where Self: 'a;
    fn admit(&self, primitive: Primitive) -> Result<Self::Permit<'_>, Self::Stop>;
    fn enter_depth(&self) -> Result<Self::Depth<'_>, Self::Stop>;
    fn reserve_close(&self, bytes: usize) -> Result<Self::Closing, Self::Stop>;
    fn new_store(&self) -> Result<Self::Store, Self::Stop>;
    fn begin_output(&self) -> Result<Output<Self>, Self::Stop> where Self: Sized;
}
pub trait Closing {
    type Stop;
    fn close(self) -> Result<(), Self::Stop>;
}
pub trait ModelStore {
    type Stop;
    fn reserve(&mut self, additional: usize) -> Result<(), Self::Stop>;
}
pub struct Output<R: Resources> { /* private resident buffer, abort ticket and spent flag */ }
impl<R: Resources> Output<R> {
    pub fn append(&mut self, bytes: &[u8]) -> Result<(), R::Stop>;
    pub fn freeze(&mut self) -> Result<R::Frozen, R::Stop>;
    pub fn abort(&mut self) -> Result<(), R::Stop>;
}
pub struct Session<R: Resources> { provider: R }
impl<R: Resources> Session<R> {
    pub fn new(provider: R) -> Self;
    pub fn provider(&self) -> &R;
}
```

**Signature (Rules-owned account receiver)** · `sig:sdlserde:guide-account-receiver` The rules-owned binding borrows the common account through `&Context`; it never requires exclusive account access across lexical work, nested callbacks or retained leases. Its account-side calls use the accepted `Context::{admit, hold_close, fail}` and `ClosingLease::{enlarge, settle, close}` with a borrowed `Stop`. The binding's loan is local and neither Send nor Sync (`dec:execution:account-shared-borrow`), (`listing:execution:account-capability-types`), (`dec:execution:account-capability-limits`). Unresolved: the binding's `Resources` implementation. Settles with (`open:sdlserde:resource-reconciliation`).

**Listing (Account receiver declaration)** · `listing:sdlserde:guide-account-receiver` `AccountResources::new` creates no account or allocation; the caller retains `Context` until every model, output and closing lease that borrows it has settled (`dec:execution:account-cleanup-reservation`), (`sig:execution:account-capability-interface`).

```rust
// pn_graphql_cbor::sdl_resources
pub(crate) struct AccountResources<'a> { account: &'a pn_cbor_serde::account::Context }
impl<'a> AccountResources<'a> {
    pub(crate) fn new(account: &'a pn_cbor_serde::account::Context) -> Self;
}
```

**Signature (Source and failure shape)** · `sig:sdlserde:guide-source-failure` A parsed root retains the original source and an occurrence span side table; a generated root has no such table. The design fixes the error classes and each payload's content; the Rust payloads below render that content and are frozen, typed rather than formatted strings. Source and model failure do not consume a caller-owned source buffer. Any incomplete builder or decoder buffer is closed through its already held authority; dropping a returned document runs only the resident, prepaid close path (`def:sdlserde:source-evidence`), (`def:sdlserde:errors`), (`dec:sdlserde:resident-storage`).

**Listing (Source and failure declarations)** · `listing:sdlserde:guide-source-failure-signatures` `Stop` is opaque to SDL; the account adapter must preserve the original account cause without collapsing it into a syntax code. A syntax failure carries its fixed code, the actual token kind with `TokenKind::End` for end of input and `None` where a lexical fault arises before any token is formed, the expected production or static token set, the primary span and an optional opener span; the expected set is static, so reporting it allocates nothing (`dec:sdlserde:error-order`). A model failure carries the typed coordinate of the failing occurrence, or for a supporting occurrence without a public coordinate its nearest enclosing one, and the exact field role. `Parsed::span` takes any typed coordinate of the parsed model and returns `None` for `Node::Document` and for a coordinate the side table does not hold (`def:sdlserde:errors`), (`def:sdlserde:source-evidence`).

```rust
// pn_sdl_serde::source
pub struct Parsed<'src, S: ModelStore> { /* model, source, spans and close ticket */ }
impl<'src, S: ModelStore> Parsed<'src, S> {
    pub fn document(&self) -> &SdlDocument<'src, S>;
    pub fn source(&self) -> Source<'src>;
    pub fn span<R: Resources>(&self, node: Node, session: &Session<R>)
        -> Result<Option<Span>, Error<R::Stop>>;
}
// pn_sdl_serde::lexical
pub enum DecodedText<'src, T> { Borrowed(&'src str), Owned(T) }
// pn_sdl_serde::error
pub enum Error<Stop> {
    UnsupportedEdition, UnsupportedSerdeShape,
    Lexical(SyntaxFailure), Syntax(SyntaxFailure), ModelShape(ModelFailure),
    Source(SourceFailure), Sink(SinkFailure), HostResource(HostFailure),
    Stopped(Stop),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxCode { InvalidUtf8, InvalidEscape, InvalidNumber,
    UnexpectedToken, UnexpectedEnd, EmptyProduction, InvalidEventOrder,
    TrailingInput }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected { pub production: Option<Production>,
    pub tokens: &'static [TokenKind] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxFailure { pub code: SyntaxCode, pub actual: Option<TokenKind>,
    pub expected: Expected, pub primary: Span, pub opener: Option<Span> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelFailure { pub occurrence: Node, pub role: FieldRole }
pub struct SourceFailure { pub offset: usize }
pub struct SinkFailure { pub offset: usize }
pub struct HostFailure { pub requested: Option<usize> }
```

**Argument (Ownership across failure)** · `arg:sdlserde:guide-failure-ownership` `Lexer::next_token` consumes only the prefix it has admitted and leaves its cursor at the first failure; repeated `peek_token` reads the cached token without rescanning. `Builder::finish_document` consumes the builder and returns a document only when every frame closes and at least one definition exists. A failed finish consumes and closes incomplete private storage; it never exposes a partial document. `Session` can be reused only while its provider has no latched stop, and a closing ticket cannot restart productive work. These transitions follow (`dec:sdlserde:error-order`), (`alg:sdlserde:model-builder`), (`def:sdlserde:session`).

**Signature (Owner-local test support)** · `sig:sdlserde:guide-test-support` This change delivers `pn_sdl_serde::test_support` under the non-default `test-support` feature. It repeats the accepted `Site`, `Event`, `EventKind`, `Trace`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` shapes and derives of (`def:testing:shared-events`), (`def:testing:shared-inspection`) and (`dec:testing:shared-derives`) with owner `pn-sdl-serde`; those spellings are settled by the accepted testing guide. It also delivers the four SDL items the Testing design names, `SdlCase`, `LexicalCase`, `MeterRecorder` and `inspect_model`, which the native SDL Serde facility reuses rather than defining a second recorder. `inspect_model<S: ModelStore>(model: &SdlDocument<'_, S>) -> Inspection` is frozen: it borrows a coherent model immutably and reports only the predicates it checked. Unresolved: the signatures of `MeterRecorder`, which implements the resource port and records admission, storage, output and close events without granting work, and of `SdlCase` and `LexicalCase`, which drive a builder or lexer through it. Settles with (`open:sdlserde:resource-reconciliation`). No item in this module depends on CBOR, CDDL, document or execution packages, and `MeterRecorder` never qualifies a production provider (`tab:testing:design-adapters`), (`dec:testing:design-text-provider`), (`dec:testing:shared-features`).

## Model, source and lexical construction · `sec:sdlserde:guide-construction`

**Procedure (Flat records)** · `alg:sdlserde:guide-flat-records` Implement `model.rs` with one ordered record array, separate admitted text blocks and child-range coordinates. An explicit stack carries the open production, parent index and next field; closing a frame writes its matching end and child range. Typed handles carry the store key and record index; access checks both before indexing. Keep optional absence separate from a present nonempty block, and preserve duplicate names, directive applications, roots and object fields as distinct records. Refuse an empty document, empty explicit grammar blocks, a reused occurrence and a foreign coordinate, but leave type existence and uniqueness to rules (`def:sdlserde:occurrences`), (`tab:sdlserde:definitions`), (`alg:sdlserde:model-builder`).

**Procedure (Source retention)** · `alg:sdlserde:guide-source-retention` Implement `source.rs` with a checked half-open byte span per parsed occurrence and an exact source handle. Check `start <= end <= source.bytes().len()` and matching source identity before recording or resolving a span. Compute one-based line and scalar-column positions by an admitted scan from the nearest retained checkpoint; LF, CRLF and lone CR each advance one line. The source module assigns one opaque identity at distinct intake, keeps it with the source owner and every presentable span, and preserves it when that handle is reborrowed or copied into `OwnedSource`; it must not reuse an identity while a stale span could resolve against another intake. An owned-source intake first reserves storage and cleanup, then copies bytes before releasing the caller borrow. Do not invent positions for a generated model or infer source identity from a matching byte sequence (`dec:sdlserde:source-identity`), (`def:sdlserde:source-evidence`), (`dec:sdlserde:storage`).

**Procedure (Single lexical machine)** · `alg:sdlserde:guide-lex-machine` Implement `lexer.rs` as a byte cursor with modes for ignored input, names, numbers, ordinary strings and block strings. The cache holds one complete token with its raw span. Admission precedes each inspected run; each real second pass, such as UTF-8 validation or block-string normalization, receives its own charge. Ignore spaces, tabs, commas, BOM and line terminators outside tokens; charge comments until a line ending. Recognize `...` as one punctuator and refuse stray dots. Names use ASCII GraphQL spelling, while keywords remain Name tokens. Neither SDL nor executable parsing gets a second lexer or a preflight delimiter walk (`sig:sdlserde:lexer`), (`alg:sdlserde:lexical-admission`), (`def:sdlserde:lexical-refusals`).

**Procedure (Number and string leaves)** · `alg:sdlserde:guide-leaves` Scan an optional minus, the zero or nonzero integer branch, an optional nonempty fraction and an optional nonempty exponent; preserve the exact lexeme and refuse `01`, `1.`, `1e`, `1abc` and `1...` at the lexical boundary. Recognize triple quote before ordinary quote. Validate escapes and raw-control rules while retaining original spans; decode ordinary strings and block indentation through admitted buffers, borrowing unchanged text only when source lifetime permits. No replacement character repairs malformed UTF-8 or escapes (`alg:sdlserde:numbers`), (`alg:sdlserde:strings`). Unresolved: the Unicode scalar and surrogate edge. Settles with (`open:sdlserde:unicode-contract`).

**Procedure (Shared constant and type readers)** · `alg:sdlserde:guide-common-parser` Implement the signatures in (`listing:sdlserde:guide-production-target`) in `lexer.rs` with explicit production frames. Each reader starts one target production, emits the ordered events and original spans as its lexical cursor advances, and calls the matching target finish only after its whole production. The native SDL deserializer feeds these shallow events to its seed; the executable parser supplies a target for its own flat type/value records and adds variable-bearing values outside this constant grammar. An interrupted read leaves only the target's private incomplete state for prepaid abort, returns the first reached cause, and exposes no completed result. The next delimiter stays in the cursor cache for the caller. The old `packages/graphql-cbor/src/lexical.rs` path remains with compatibility migration, as (`dec:graphql:rules-lexical-migration`) assigns (`dec:sdlserde:shared-reader-output`), (`def:sdlserde:lexical-handoff`).

## Accounting and lifetime · `sec:sdlserde:guide-accounting`

**Argument (One cumulative provider)** · `arg:sdlserde:guide-one-account` A composed operation begins one `pn_cbor_serde::account::Context` using the accepted `Allowance`, `Ceilings`, `Count` and `begin` declarations from the account guide's Interface contract at `eb441d267b2d21c3c3714518b5a44a129341c499`. `None` chooses bounded defaults, an explicit bounded selection preserves every zero ceiling, and explicit unbounded still counts. The SDL session forwards into that account; neither `pn-sdl-serde` nor its binding creates a local balance. The account's owned outcome classes are `Exhausted`, `Malformed`, `Nonconforming`, `Unsupported`, `EvidenceUnavailable`, `AdapterContractViolation`, `HostResourceFailure`, `Source`, `Storage` and `Cancelled`; immediate failures return borrowed `Stop` handles. `Ambiguous` belongs to document selection and enters neither the account nor the SDL error enum. When a started action returns a host, source or storage failure, a cancellation or an adapter-contract violation, the binding records it through the account's first-cause latch with `Context::fail` before returning; later productive calls return the retained cause without fresh admission, and only prepaid closing or reporting proceeds. On the account side the binding admits each primitive through shared-borrow `Context::admit` and starts the returned `Permit`, takes a closing hold with `Context::hold_close`, raises it with `ClosingLease::enlarge` before growth, and settles and closes through the lease. A retained model or text keeps its lease and the account outlives it (`sig:execution:allowance-guide-selection`), (`sig:execution:account-capability-interface`), (`listing:execution:account-capability-types`), (`sig:execution:account-error-interface`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-started-failure`), (`dec:cbor:foundation-outcome-carriers`).

**Procedure (Admission and cleanup)** · `alg:sdlserde:guide-admission` Charge source inspection, token recognition, model construction and rendering as distinct performed traversals; repeated peek charges only actual cache access. Use the existing 1,024-octet blocks for contiguous byte runs. Before each allocation or retained growth, quote both productive work and enlarged prepaid closing work, including counter growth caused by holds. A refused quote leaves the previous resource and its close ticket intact. After a latch, only admitted closing actions run; no source scan, parse step or callback resumes. A returned resident model or owned text carries its closing authority beyond the productive call, and iterative Drop uses no fresh admission or recursive descent (`def:sdlserde:account-schedule`), (`dec:execution:account-cleanup-reservation`), (`dec:sdlserde:resident-storage`).

**Caveat (Provider qualification)** · `cav:sdlserde:guide-provider-evidence` The common-account binding's account side is fixed by (`listing:execution:account-capability-types`); its SDL side waits with the port, and its qualification needs the evidence of (`verif:sdlserde:resource-controls`). A detached caller-owned provider also needs actual read, write, refusal and retained close evidence with no CBOR, CDDL, document or execution dependency in its selected graph. `MeterRecorder` and the codec's account recorder supply traces only; neither qualifies either provider. No asynchronous close, runtime scheduling or resolver policy enters this resident syntax facility (`open:sdlserde:resource-reconciliation`), (`verif:sdlserde:resource-controls`), (`cav:sdlserde:external-serde`).

## Files and integration requests · `sec:sdlserde:guide-files`

**Procedure (Exclusive source)** · `alg:sdlserde:guide-file-recipe` The `pn-sdl-serde` builder writes `packages/sdl-serde/src/model.rs` for flat records, typed views and builder, `source.rs` for source and spans, `lexer.rs` for tokenization and decoding, and `resources.rs` for the lower resource facade. It writes `packages/sdl-serde/src/test_support/model_lexer.rs` with the SDL items of (`sig:sdlserde:guide-test-support`), and focused `packages/sdl-serde/tests/sdl_model_lexer.rs` with independent ordered-model and lexical cases. The `pn-graphql-cbor` builder writes `packages/graphql-cbor/src/sdl_resources.rs` for the common-account adapter, with its retained-close controls in that file's inline `#[cfg(test)]` module. No SDL Serde printer or executable grammar belongs in these leaves (`impl:sdlserde:production`), (`dec:sdlserde:ownership`).

**Procedure (Package integration requests)** · `alg:sdlserde:guide-package-requests` The `pn-sdl-serde` package integration owner creates `packages/sdl-serde/Cargo.toml` with workspace package metadata, no normal dependency in this change (Serde arrives with the native Serde facility as the only external language dependency), no feature gate on model/lexical/source/resources/error, a `[features]` table with `default = []` and `test-support = []`, and `pn-transport-test-fixtures` as a development dependency once that crate is admitted. It creates `src/lib.rs` with the crate attribute `#![warn(missing_docs, missing_debug_implementations)]` that the existing package roots carry, then `pub mod model; #[path = "lexer.rs"] pub mod lexical; pub mod source; pub mod resources; pub mod error; #[cfg(feature = "test-support")] pub mod test_support;`, places the frozen public failure declarations in its owned `src/error.rs`, and creates the support root `src/test_support/mod.rs` holding the accepted shared shapes named in (`sig:sdlserde:guide-test-support`) and `mod model_lexer; pub use model_lexer::{SdlCase, LexicalCase, MeterRecorder, inspect_model};`. The `pn-graphql-cbor` package integration owner adds its dependency on `pn-sdl-serde` and on `pn-cbor-serde` with `default-features = false` and `features = ["serde"]` only for the rules-owned binding, because (`dec:execution:account-concrete-interface`) exposes the account under `serde` or `value` and the binding needs no value decoder, declares `pub(crate) mod sdl_resources;` in `src/lib.rs`, and adds a non-default `test-support` feature forwarding `pn-cbor-serde/test-support` for the binding's inline controls. This change delivers the shared readers in `packages/sdl-serde/src/lexer.rs` and the binding in `packages/graphql-cbor/src/sdl_resources.rs`. The executable parser change adds new rules callers and production-target adapters; the legacy compatibility migration replaces or retires the existing `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs`, with no old-helper preflight or fallback on the new parser route (`dec:sdlserde:ownership`), (`impl:sdlserde:production`), (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`).

**Procedure (Repository integration requests)** · `alg:sdlserde:guide-repository-requests` The harness integrator, which owns the root manifest and lock, the `.linter/` declarations and the verification entry as in (`alg:testing:shared-root-request`), appends `"packages/sdl-serde"` to root `Cargo.toml` workspace members and adds `pn-sdl-serde = { path = "packages/sdl-serde" }` under `[workspace.dependencies]`; it uses the existing workspace Serde dependency when the native Serde facility lands and regenerates root `Cargo.lock`. That owner registers the SDLSERDE code home by mirroring the existing CDDLSERDE entries: in `.linter/owners.toml` it adds `"SDLSERDE"` to `owners`, the partition `{ name = "sdl-serde-package", owner = "SDLSERDE", pattern = '%s"packages/sdl-serde/" *VCHAR' }`, and the `may_cite` pairs `{ owner = "SDLSERDE", target = "PNTRANSPORT" }` and `{ owner = "PNTRANSPORT", target = "SDLSERDE" }`, plus `{ owner = "GRAPHQLCBOR", target = "SDLSERDE" }` if the binding cites a label minted in the SDL package; in `.linter/policies.toml` and `.linter/lists.toml` it adds SDLSERDE rows for the same policies CDDLSERDE carries. It extends the applicable `ci/check.sh` and successor verification selections with the new package, its focused test target and the SDL commands of (`tab:testing:shared-support-commands`) when code exists, without changing unrelated gate policy. The verification owner adds the detached consumer `testing/verification/consumers/sdl-serde/` and its descriptor only with an admitted caller-owned provider. The status/README owner adds a guide navigation entry when this guide lands and records code implementation facts only at the code commit; the harness integrator, which owns the testing guide and its index, adds `packages/sdl-serde/tests/sdl_model_lexer.rs`, the support files `packages/sdl-serde/src/test_support/{mod,model_lexer}.rs` and the inline test module of `packages/graphql-cbor/src/sdl_resources.rs` to `docs/testing.md` only when each exists, and the status entry's owner records the deferred entries of (`cav:sdlserde:guide-backlog`) in the existing completion record (`dec:practice:code-home`), (`rule:testing:test-file-index`), (`impl:sdlserde:production`).

## Trace and verification · `sec:sdlserde:guide-verification`

**Table (Implementation trace)** · `tab:sdlserde:guide-trace` Each assertion runs in tests against the accepted signature; no new invariant is adopted by this table (`rule:practice:invariant-adoption`), (`verif:sdlserde:grammar-controls`).

|Region|Ground and argument|Assertion and broken control|
|------|-------------------|----------------------------|
|Flat model|(`def:sdlserde:occurrences`) retains ordered occurrences for later rules.|`sdl_model_lexer::duplicate_occurrences` compares two stored coordinates; a de-duplicating map must fail.|
|Source spans|(`def:sdlserde:source-evidence`) ties positions to exact bytes.|`sdl_model_lexer::crlf_span` checks half-open byte offsets and one line break; treating CRLF as two must fail.|
|Source identity|(`dec:sdlserde:source-identity`) distinguishes intake owners rather than content.|`sdl_model_lexer::source_identity` compares distinct equal-byte intakes, a reborrow and an owned copy; caller-supplied or recycled labels must fail.|
|Lexer cache|(`sig:sdlserde:lexer`) makes peek idempotent over scanning.|`sdl_model_lexer::peek_trace` compares the `MeterRecorder` inspection trace after one and two peeks; a rescan must fail.|
|Shared readers|(`dec:sdlserde:shared-reader-output`) gives the caller one complete production.|`sdl_model_lexer::production_target` records typed events and the next delimiter; a copied intermediate component or early completion must fail.|
|Number leaf|(`alg:sdlserde:numbers`) preserves syntax lexemes.|`sdl_model_lexer::number_boundary` refuses `1...`; splitting it into Int and Spread must fail.|
|String leaf|(`alg:sdlserde:strings`) decodes without repair and borrows unchanged text.|`sdl_model_lexer::string_decode` compares decoded bytes with literal expectations; a decoder that strips escapes without decoding them, or always copies, must fail.|
|Lexical refusals|(`def:sdlserde:lexical-refusals`) and (`dec:sdlserde:error-order`) report the first reached failure.|`sdl_model_lexer::lexical_refusals` checks code and offset; a lexer that skips a malformed byte or reports a later fault must fail.|
|Builder integrity|(`alg:sdlserde:model-builder`) refuses unrepresentable documents and closes incomplete storage.|`sdl_model_lexer::builder_refusals` checks the refusal and the close events; a builder returning a partial document must fail.|
|Iterative walks|(`dec:execution:iterative-accounted-walks`) bounds call-stack use by explicit frames.|`sdl_model_lexer::deep_nesting` lexes, builds, compares, copies and drops beyond recursive depth; a recursive drop or comparison must overflow and fail.|
|Root borrow|(`sig:sdlserde:root-api`) lets one borrow lifetime stand for the source lifetime.|`sdl_model_lexer::root_borrow` compiles a function from `&'a SdlDocument<'src, S>` to `RootRef<'a, S>`; a private field that makes `SdlDocument` invariant in `'src` stops the target compiling.|
|Closing|(`dec:execution:account-cleanup-reservation`) holds release before growth.|`sdl_model_lexer::retained_close` drops after exhaustion with no new admission; a fresh close quote must fail.|
|Common binding|(`assum:sdlserde:resource-handoff`) forwards to the one common account and retains a closing lease.|`sdl_resources::tests::binding_retained_close` releases a retained model after exhaustion without admission; a binding that borrows the productive context, or opens a second balance, must fail.|

**Table (Focused cases)** · `tab:sdlserde:guide-cases` The table specifies tests to implement, not tests already run. Literal inputs and expected bytes come from (`tab:sdlserde:byte-vectors`) through `pn_transport_test_fixtures::text::sdl_cases()`, whose owner allocates each cited row's vector identity; `␊` denotes byte 0a as in (`def:sdlserde:vector-notation`). Cases in `pn-sdl-serde` use only its own `test_support` and never the codec's account recorder, which would add a CBOR edge to the SDL test graph. Only the binding case in `pn-graphql-cbor` uses `pn_cbor_serde::test_support`, whose payloads (`sig:execution:account-recorder-interface`) fixes. Cases that build models drive the builder of (`sig:sdlserde:guide-builder`) through `MeterRecorder`, so they run once the resource port settles (`sec:testing:shared-interface`), (`sig:testing:shared-account`), (`sig:sdlserde:guide-test-support`).

|Case and file|Input and expected result|Support and fault boundary|
|-------------|-------------------------|--------------------------|
|`duplicate_occurrences`, `tests/sdl_model_lexer.rs`|Builder input for the constant of the duplicate-constant-fields row, `{a:1 a:2}`, retains two ObjectField occurrences with distinct coordinates, in order, each named `a`, with lexemes `1` and `2`. Its printed bytes are the native SDL Serde facility's evidence.|Independent builder oracle with no parser; `inspect_model` coverage complete; no semantic uniqueness check.|
|`peek_trace`, same file|Bytes `#x␊scalar X`: two `peek_token` calls and one `next_token` each yield Name `scalar` at span 3..9.|`MeterRecorder` inspection events equal after the first and second peek; a second scan is the broken control.|
|`number_boundary`, same file|`01`, `1.`, `1e`, `1abc`, `1...` refuse with `InvalidNumber`; `-0`, `1.0`, `1e0`, `1E+00` keep exact raw lexemes and kinds Int, Float, Float, Float.|Lexer first-error site and raw span; numeric conversion is absent.|
|`crlf_span`, same file|Bytes `scalar X\r\nscalar Y`: the Name `Y` has span 17..18, line 2, column 8.|Raw byte oracle, not parser reprint; counting CRLF as two breaks gives line 3 and fails.|
|`source_identity`, same file|Two independent `Source::borrowed` calls on identical bytes yield different IDs; a reborrow and `OwnedSource::copy_in` retain the first ID and original offsets.|Source-owner comparison and a stale-span mismatch against the second intake; no content hash or caller label.|
|`production_target`, same file|`[Int!]` emits ordered TypeReference events and original spans; the following `)` remains cached. A constant `{a:1 a:2}` emits both ObjectField occurrences and finishes only after `}`; a `ProductionReader` stepped by `next_event` yields the same events, then `None` once.|Recording target with a prepaid abort path; an injected target refusal exposes no output, and a reader that consumes `)` fails.|
|`string_decode`, same file|The input of the string-escapes row of (`tab:sdlserde:byte-vectors`), which spells `a` as a four-hex-digit Unicode escape followed by an escaped solidus and `\n`, decodes to owned bytes `61 2f 0a`; the block-value row `"""␊  a␊  b␊"""` decodes to `a␊b`; `"abc"` returns `DecodedText::Borrowed("abc")`.|`MeterRecorder` shows separate charges for each block-string pass; no replacement character appears.|
|`lexical_refusals`, same file|`a.b` refuses at offset 1; `"a␊b"` refuses the raw LF at offset 2; `"\x"` refuses with `InvalidEscape`; `X ` followed by byte ff returns Name `X`, then `InvalidUtf8` at offset 2.|Lexer first-error site; the token before the fault is returned unchanged.|
|`builder_refusals`, same file|`finish_document` with no definition refuses; a coordinate from a second document is refused; `finish_document` with an open frame refuses.|`MeterRecorder` close events for the incomplete storage; no document is returned.|
|`deep_nesting`, same file|100,000 nested `[` bytes lex as 100,000 punctuator tokens; a list type reference nested 100,000 levels deep is built, compared, copied and dropped under explicit unbounded selection.|Explicit frames only; drop records close events without admission.|
|`root_borrow`, same file|`fn shorten<'a, 'src: 'a, S: ModelStore>(d: &'a SdlDocument<'src, S>) -> RootRef<'a, S>` built from `SdlDocument::root` compiles, and a `RootRef` from a parsed document is passed to a function taking `RootRef<'_, S>`.|Compiler as oracle; a lost covariance fails the target's build rather than a runtime assertion.|
|`retained_close`, same file|A one-short selection refuses the growth of a store holding one definition, leaving the prior store and its close ticket; a completed document retained after the productive call drops with close events and no admission.|`MeterRecorder` admission and close trace; it qualifies no production provider.|
|`binding_retained_close`, inline test in `packages/graphql-cbor/src/sdl_resources.rs`|The same refusal and retained drop through the common account.|`AccountProbe` and `AllocationPlan` of (`sig:execution:account-recorder-interface`); runs once the SDL port settles.|

**Verification (Selections and limits)** · `verif:sdlserde:guide-selections` Once implementation exists, run the repository's current `ci/check.sh` entry in its qualified environment and, from the repository root, the SDL gate and release commands and the rules/records gate and release commands of (`tab:testing:shared-support-commands`), which select `test-support` for `pn-sdl-serde` and `pn-graphql-cbor`; the focused target alone is `cargo +nightly test -p pn-sdl-serde --features test-support --test sdl_model_lexer --offline --locked --profile gate`. Detached consumer compilation and the read, write, refusal and retained-close cases run when the caller-owned provider is admitted. Select the same source and feature graph used by the accepted entry; no result is claimed by this guide. Compare SDL and executable token streams on ignored bytes, strings, number boundaries and query punctuation, and use independent model expectations rather than only round trips. Deep nesting must exercise iterative construction, equality, copying and cleanup beyond recursive call-stack depth. The SDL Serde printer's bytes and completion controls remain the later facility's evidence (`verif:sdlserde:grammar-controls`), (`verif:sdlserde:resource-controls`), (`verif:sdlserde:serde-controls`).

## Compatibility, conditions and examination · `sec:sdlserde:guide-close`

**Argument (Consumer boundary)** · `arg:sdlserde:guide-compatibility` The new package adds a source-independent model and lexer; it does not reinterpret existing served SDL or publish a schema. A later executable-parser change must compare its accepted lexical errors and refusal order, feature graph and account charges against this shared interface. The rules owner still checks type existence, directive applicability, contract carriers and resolver agreement against exact retained source, and a generated print is a separately completed snapshot. Any altered public names, bytes, refusals, bounds or charges require notice to the known consumers of their pinned revisions (`dec:sdlserde:served-handoff`), (`rule:practice:consumer-notice`).

**Caveat (Deferred tests)** · `cav:sdlserde:guide-backlog` The focused cases cover the named lexical boundaries, builder refusals, iterative walks and retained close; the following scenarios lie beyond that floor and are recorded in the existing completion record in the form of (`def:testing:deferred-test`). First, for `pn-sdl-serde` lexing: randomized differential token streams between the SDL and executable parser entries over generated ignored source, comments, strings and punctuation, at risk (`def:sdlserde:lexical-handoff`), which could reveal a divergent lexical error for an identical prefix; present evidence is the named comparisons of (`verif:sdlserde:grammar-controls`), limited to chosen inputs; it waits until the executable parser consumes the shared lexer, triggered by that adoption, and its owner is the executable parser's package owner. Second, for `pn-sdl-serde` model construction: extended random builder sequences across all definition and extension variants, at risk (`def:sdlserde:occurrences`), which could reveal a lost or reused occurrence under an unusual field order; present evidence is each variant's smallest and optional forms, limited to those shapes; its trigger is the accepted builder shape and its owner the `pn-sdl-serde` package owner. Third, for both packages: sustained create-and-drop churn of retained documents and text under bounded selections, at risk (`dec:sdlserde:storage`), which could reveal a held reservation that leaks across many retained results; present evidence is single retained-close cases, limited to one result; its trigger is the first long-lived consumer of retained models and its owner the SDL package owner with the binding's owner. These entries add no test file and replace no required case (`rule:testing:focused-floor`), (`rule:practice:completion-record`).

**Open Question (Unicode interpretation)** · `open:sdlserde:guide-unicode` Unresolved: the interpretation of supplementary source scalars and of paired versus isolated surrogate escapes. Settles with (`open:sdlserde:unicode-contract`). Complete October 2021 readiness and the affected vectors wait for it; if it needs a basis change, the policy-maker adopts that amendment in the transport basis record, as the design states. The scalar interpretation the design proposes is evidence for that decision, not an accepted extension or a hidden input cutoff (`open:sdlserde:unicode-contract`), (`dec:transport:specifiedby-departure`).

**Open Question (Proposed declarations and remaining joins)** · `open:sdlserde:guide-ready` Two declarations are proposed. The standalone component store remains proposed, with its precise question in (`open:sdlserde:guide-component-store`). The `HostResource` refusal for an exhausted source identity space is proposed because (`dec:sdlserde:source-identity`) requires identities that are never reused but does not classify the failure when none remains, while (`def:sdlserde:errors`) gives `HostResource` to a checked host index or layout conversion that fails inside this crate and `Source` to a failure at a source offset. The question for the SDL design owner is whether exhaustion of the identity space is a `HostResource` failure or needs a class of its own. Unresolved: the concrete resource port and its provider qualification. Settles with (`open:sdlserde:resource-reconciliation`). Unresolved: the Unicode scalar and surrogate interpretation. Settles with (`open:sdlserde:unicode-contract`). The source identity owner, shared reader output, old lexical call-site owner, account receiver and failure ownership are fixed by (`dec:sdlserde:source-identity`), (`dec:sdlserde:shared-reader-output`), (`dec:graphql:rules-lexical-migration`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-started-failure`) and (`dec:cbor:foundation-outcome-carriers`). A recording provider cannot close implementation or detached readiness claims, and the actual model, lexer and common binding require independent implementation review and the selected repository checks before code status changes (`dec:transport:component-guide-boundary`), (`crit:practice:finished-set`).

**Criterion (Examination record)** · `crit:sdlserde:guide-examination` Independent guide examination checks this contract against the SDL design and the accepted account guide revision, records remaining open conditions, and records the guide's accepted commit in the status entry. Later code examination checks actual source, dependency graph, account traces and real provider qualification against the accepted guide and records its separate commit and gate result. Guide acceptance alone asserts neither a working package nor a public readiness notice (`rule:practice:commit-writer`), (`gate:practice:commit-publication`), (`cav:sdlserde:readiness`).
