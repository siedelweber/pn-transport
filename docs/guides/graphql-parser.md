# Executable GraphQL parser · `guide:graphql:parser`

**Abstract (Owned executable syntax)** · `abst:graphql:parser-guide` This guide specifies the `pn-graphql-cbor` flat, source-retaining parser for October 2021 executable documents. Parsing does not validate a document against a schema, choose an operation or execute a field. The existing upstream-parser facade is a separate migration input; the declarations below specify the new implementation rather than claiming that it already compiles. Implementation status belongs in (`tab:transport:implementation-gaps`), by code commit (`dec:graphql:rules-parser-delivery`), (`def:practice:document-stages`).

## Interface contract · `sec:graphql:parser-interface`

**Decision (Contract status)** · `dec:graphql:parser-provider-status` The Rules design fixes the `ParsedExecutable` success token with private constructors, the `parse(source, language, lane: &Lane<'_>)` operation, borrowed, copied and custody intake, the `LanguageEdition::October2021` selection, the syntax inventory and the failure categories (`def:graphql:rules-states`), (`sig:graphql:rules-operations`), (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`), (`dec:graphql:rules-language`), (`def:graphql:rules-document`), (`def:graphql:rules-nodes`), (`def:graphql:rules-errors`). The declarations here freeze Rust storage and primitive sequences delegated to this guide; a signature with unresolved parameter types freezes its name, parameter roles and order, and result class (`dec:graphql:rules-parser-delivery`). The executable token-demand gate follows (`dec:graphql:rules-logical-sequences`) and (`alg:graphql:parser-frames`). Every productive parser entry takes that selected shared `&Lane<'_>`: a serial caller obtains its root from `LaneAccount::root` or `OwnedAccount::root_lane`, and nested or forked callers pass their selected lane. `Context` remains setup, observation and the serial substrate; it is not a productive port receiver. A borrowed result retains the same account beyond the shorter lane-handle loan, while a result that outlives that account borrow uses an owned-backed lane and its original `OwnedClosingLease`; neither route creates a second balance or obtains authority from a frozen root (`dec:graphql:rules-account`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`), (`dec:execution:account-owned-closing`), (`listing:execution:account-capability-types`). [Shared testing support](../testing.md) and [tools](testing-tools.md) supply observation vocabulary, not production resources. The SDL model and lexer design fixes source-owned identity and first-recognition/repeated-use token traces (`dec:sdlserde:source-identity`), (`dec:sdlserde:token-occurrences`); the lexical signatures and production-target protocol come from the [SDL model and lexer guide](sdl-model-lexer.md). `Session::new(AccountResources::new(lane))` supplies the common lexical session; its production binding still requires qualification (`listing:sdlserde:guide-account-receiver`), (`open:sdlserde:resource-reconciliation`). Source and coordinate equality use the charged owner test of (`dec:sdlserde:source-identity`) and the ordered kind and slot trace of (`def:graphql:rules-lookup-operands`), never derived `PartialEq` on an anchor.

**Signature (Public surface)** · `sig:graphql:parser-public` The module `pn_graphql_cbor::rules::parser`, with no feature gate, holds the entry routes; the syntax model is `pn_graphql_cbor::rules::ast`. `parse_borrowed` retains the caller's immutable byte loan, `parse_copied` delegates its accounted owned copy to the SDL source module, and `parse_owned` takes custody of the caller's buffer and returns its original complete bytes through `OwnedParseFailure` on failure. Their bindings freeze source, language and selected shared lane in that order (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`). Source identity is issued by the SDL source owner at intake, not supplied by the caller (`dec:sdlserde:source-identity`). The language and lexical failure spellings follow (`listing:sdlserde:guide-lexical-signatures`) and (`listing:sdlserde:guide-source-failure-signatures`); a lexical failure carries the shared code unchanged (`def:sdlserde:lexical-handoff`). An operational stop borrows the account's retained failure slot; an owned copy is a separate fallible observation (`sig:execution:account-error-interface`), (`arg:execution:account-stop-ownership`). Every public type implements `Debug` under (`rule:testing:lint-contract`) and (`dec:execution:account-public-traits`). No result admits validation, selection or execution by itself (`def:graphql:rules-states`).

**Listing (Parser entry)** · `listing:graphql:parser-entry`

```rust
// pn_graphql_cbor::rules::parser
pub fn parse_borrowed<'src, 'account>(
    source: &'src [u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::ParsedExecutable<'src, 'account>, FailedParse<'src, 'account>>;
pub fn parse_copied<'account>(
    source: &[u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::ParsedExecutable<'static, 'account>, FailedParse<'static, 'account>>;
pub struct FailedParse<'src, 'account> {
    pub cause: ParseFailure<'account>,
    pub incomplete: super::ast::IncompleteParse<'src, 'account>,
}
impl<'src, 'account> std::fmt::Debug for FailedParse<'src, 'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FailedParse").field("cause", &self.cause).finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum ParseFailure<'account> {
    Lexical { span: super::ast::SourceSpan, code: pn_sdl_serde::error::SyntaxCode },
    Grammar { span: super::ast::SourceSpan, expected: Expected },
    NonExecutableDefinition { span: super::ast::SourceSpan },
    UnsupportedCapability { capability: &'static str },
    Operational(pn_cbor_serde::account::Stop<'account>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    Definition, Name, TypeReference, Value, Selection,
    NonemptyArguments, NonemptyVariableDefinitions, Delimiter, End,
}
// Caller-owned custody intake under dec:graphql:rules-source-custody.
pub fn parse_owned<'account>(
    source: Vec<u8>,
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::ParsedExecutable<'static, 'account>, OwnedParseFailure<'account>>;
pub struct OwnedParseFailure<'account> {
    pub source: Vec<u8>,
    pub cause: ParseFailure<'account>,
    pub incomplete: super::ast::IncompleteParse<'static, 'account>,
}
impl<'account> std::fmt::Debug for OwnedParseFailure<'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedParseFailure").field("cause", &self.cause).finish_non_exhaustive()
    }
}
pub fn parse_borrowed_with_owner<'src, 'account>(
    source: &'src [u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::OwnedParsedExecutable<'src>, OwnedResultParseFailure<'src, 'account>>;
pub fn parse_copied_with_owner<'account>(
    source: &[u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::OwnedParsedExecutable<'static>, OwnedResultParseFailure<'static, 'account>>;
pub fn parse_owned_with_owner<'account>(
    source: Vec<u8>,
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::OwnedParsedExecutable<'static>, OwnedResultCustodyFailure<'account>>;
pub struct OwnedResultParseFailure<'src, 'account> {
    pub cause: ParseFailure<'account>,
    pub incomplete: Option<super::ast::OwnedIncompleteParse<'src>>,
}
pub struct OwnedResultCustodyFailure<'account> {
    pub source: Vec<u8>,
    pub cause: ParseFailure<'account>,
    pub incomplete: Option<super::ast::OwnedIncompleteParse<'static>>,
}
impl<'src, 'account> std::fmt::Debug for OwnedResultParseFailure<'src, 'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedResultParseFailure").field("cause", &self.cause).finish_non_exhaustive()
    }
}
impl<'account> std::fmt::Debug for OwnedResultCustodyFailure<'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedResultCustodyFailure").field("cause", &self.cause).finish_non_exhaustive()
    }
}
```

**Signature (Selected-lane and owned-close bindings)** · `sig:graphql:parser-capability-bindings` The `parse_borrowed`, `parse_copied` and `parse_owned` entries take source, language and selected shared `&Lane<'_>` in that order and return the corresponding parsed result or source-returning failure, including `IncompleteParse` when syntax or its close remains unfinished. A serial caller obtains a root lane before calling; a forked caller passes its selected child or continuation lane. The owned-result entries are `parse_borrowed_with_owner`, `parse_copied_with_owner` and `parse_owned_with_owner`, with source, language and the selected shared owned-backed `&Lane<'_>` in that order. Each returns an `OwnedParsedExecutable` carrying `OwnedClosingLease` from the same account, or the owned-result failure carrier in (`listing:graphql:parser-entry`). Their source, language, lane, result and failure types are frozen here; `OwnedParsedExecutable` has account-lifetime-free closing authority, while input-source lifetimes remain independent of the selected lane loan (`dec:execution:account-retained-binding`). On failure they return `OwnedResultParseFailure` or `OwnedResultCustodyFailure`: a preflight refusal has no incomplete parse, while a failure after retained acquisition carries `OwnedIncompleteParse` and its original `OwnedClosingLease`; the custody form moves the original complete input out of incomplete source storage before return, leaving that source field empty while retaining syntax and its close authority. `ParseFailure::UnsupportedCapability { capability: "owned-closing" }` preserves OwnerRequired without inventing syntax or an account-wide stop (`def:graphql:rules-errors`), (`dec:execution:account-owned-closing`). Unresolved: compile and runtime qualification of the retained return and failed-parse owner. Settles with (`open:execution:account-retained-owner-lifetime`). Promotion to `OwnedAccount` precedes productive borrowing and may fail, returning the original `Context`. At an owned-result entry, the first account call, before productive admission, is the selected lane's `hold_owned_close` for the result's owned closing hold: an existing account-wide stop takes precedence and returns as `OwnedCloseError::Stopped`, carried as `Operational`, and otherwise `OwnedCloseError::OwnerRequired` is carried as `UnsupportedCapability` (`listing:execution:account-capability-types`). OwnerRequired is an unsupported-capability refusal with no charge, acquisition or new account latch, and the input remains with the caller (`def:graphql:rules-errors`), (`dec:execution:account-owned-closing`). The owned result's close operation retains its resource and closing authority on failed settlement (`dec:execution:account-lane-capabilities`), (`dec:execution:account-owned-closing`), (`dec:graphql:rules-closing`). The selected fallible local provider uses `Rc::try_new(None)` followed by exclusive installation before sharing (`dec:execution:account-owned-provider`). Unresolved: toolchain admission and qualification of that selected provider. Settles with (`open:execution:account-owned-promotion`).

**Argument (Failure and authority)** · `arg:graphql:parser-failure` Syntax and lexical failures are located source failures. A bounded allowance is exhausted only when its next prescribed admission is refused; reaching its ceiling exactly is not exhaustion. That refusal stops new productive work under the refusing account in every lane and operation sharing it; other allowances are unaffected, while previously admitted closing and the exhaustion outcome remain (`dec:transport:allowance-refusal-amendment`), (`rule:execution:no-calls-after-exhaustion`). Every operational cause, including exhaustion, ActionEnded, returned host allocation or layout failure, source or storage failure, cancellation and adapter violation, retains its original class, never becoming `Grammar`; `Ambiguous` belongs to document selection (`def:transport:foundation-checked-outcomes`), (`dec:cbor:foundation-outcome-carriers`), (`def:execution:account-action-ending`). A failed borrowed parse leaves caller ownership intact. A failed copying parse settles its partial copy and syntax under reserved closing work before return; failed release retains the resource and its close obligation rather than claiming that nothing remains. A failed custody parse returns the original complete input and releases its unused input closing hold without settling it as a close; incomplete syntax closes separately. Admitted bookkeeping stays spent. `SourceSpan` carries a checked byte interval and source anchor, so optional formatted line, column and excerpt work cannot replace a proved syntax result with a later reporting stop (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`), (`dec:graphql:rules-closing`), (`dec:graphql:rules-diagnostics`). A failed or ended parse returns its typed cause with any retained incomplete syntax and original closing authority. Borrowed-result entries carry `IncompleteParse`; owned-result entries carry `OwnedIncompleteParse` after productive acquisition and have no partial syntax on preflight refusal. Their retention follows (`dec:execution:account-retained-binding`), (`def:graphql:rules-errors`). Unresolved: qualification of that retained failure owner. Settles with (`open:execution:account-retained-owner-lifetime`).

**Signature (Syntax ownership)** · `sig:graphql:parser-ast` The store is the design's flat `ExecutableDocument`, privately held with exact source bytes and closing authority inside `ParsedExecutable`; an owned-close result or incomplete owned-result failure holds the same store with an `OwnedClosingLease` (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-storage`), (`dec:execution:account-owned-closing`). `SourceSpan` and the four coordinate types deliberately omit `PartialEq` and `Eq`: their `AccountedCoordinateEq::same_coordinate` implementation charges `SourceId::same_owner` through the selected session, then the fixed kind and exact local-slot comparisons in that order, stopping at the first difference; span equality checks its owner then byte offsets. `SyntaxRow::same_syntax` compares its fields in record order with the same charged span and coordinate helpers (`dec:sdlserde:source-identity`), (`def:graphql:rules-lookup-operands`). Owner-checked coordinates and occurrence records have private fields, so validation cannot construct a success token or splice another source's coordinates. The record accessors of both result forms are crate-visible to the rules validator; the public surface is source bytes and the ordered definition census with spans. `SourceSpan` is this crate's checked half-open byte range, but its source identity is the SDL source module's opaque anchor, retained with the source and never derived from content, address width or global issuance history (`dec:graphql:rules-source`), (`dec:sdlserde:source-identity`). Offsets are checked `u64` aggregates and convert to `usize` only for actual resident indexing; their width is not an accounting operand. Token spans map to the same byte positions and retained anchor. Local closing authorities are neither `Send` nor `Sync`; a sendable route waits on (`open:execution:account-sendable-capability`). Explicit consuming close releases actual backing and settles at the declared checkpoint through `ClosingLease::try_close` or `OwnedClosingLease::close`, returning the resource and lease on failure (`dec:execution:account-retained-finish`). Each retained owner exposes any recorded closing cause through its nonallocating `close_failure` accessor; `None` means settlement is pending without a recorded cause, not that close succeeded (`sig:execution:account-retained-return-interface`). Ordinary drop of a result that was not closed walks the flat storage with explicit frames, uses the lease's prepaid release authority for actual release and records its outcome through the lease, leaving logical capacity and holds in place until the prescribed checkpoint; a failed release is recorded with the lease's `fail` and remains an outstanding obligation. The lease sits in an `Option` only so that `close` or `Drop` can consume it; it is `Some` from construction until one of them takes it. Dropping closing authority alone records an outstanding obligation, not successful release (`dec:execution:account-capability-limits`), (`dec:execution:account-closing-transitions`), (`dec:graphql:rules-closing`).

**Listing (Flat model)** · `listing:graphql:parser-ast`

```rust
// pn_graphql_cbor::rules::ast
#[derive(Clone, Debug)]
pub struct SourceSpan { pub source: SourceId, pub start: u64, pub end: u64 }
pub use pn_sdl_serde::source::SourceId;
#[derive(Clone, Debug)]
pub struct DefinitionId { owner: SourceId, slot: u64 }
#[derive(Clone, Debug)]
pub struct SelectionId { owner: SourceId, slot: u64 }
#[derive(Clone, Debug)]
pub struct ValueId { owner: SourceId, slot: u64 }
#[derive(Clone, Debug)]
pub struct TypeRefId { owner: SourceId, slot: u64 }
pub trait AccountedCoordinateEq {
    fn same_coordinate<R: pn_sdl_serde::resources::Resources>(
        &self, other: &Self, session: &pn_sdl_serde::resources::Session<R>,
    ) -> Result<bool, pn_sdl_serde::error::Error<R::Stop>>;
}
// SourceSpan and each coordinate type implement AccountedCoordinateEq.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationKind { Query, Mutation, Subscription }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionKind { Operation, Fragment }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionKind { Field, FragmentSpread, InlineFragment }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind { Variable, Int, Float, String, Boolean, Null, Enum, List, Object }
// Retains borrowed bytes, an SDL OwnedSource copy, or caller-custody bytes,
// together with the original anchor and the applicable close authority.
pub(crate) struct SourceStorage<'src> { /* route-specific retained source */ }
pub(crate) struct Segmented<T> { segments: Vec<Vec<T>>, len: u64 }
// Every record, occurrence, span, edge and index entry has one logical 256-byte slot.
// Every production frame has one logical 128-byte slot; inline record fields share their slot.
// Each separate sequence begins at zero, then has capacities 4, 8, 16, ... slots.
pub(crate) struct ExecutableDocument {
    definitions: Segmented<Definition>,
    selections: Segmented<Selection>,
    values: Segmented<Value>,
    type_refs: Segmented<TypeRef>,
}
// The syntax-owner header has one separate logical 256-byte reservation.
pub struct ParsedExecutable<'src, 'account> {
    source: SourceStorage<'src>,
    document: ExecutableDocument,
    close: Option<pn_cbor_serde::account::ClosingLease<'account>>,
}
pub struct OwnedParsedExecutable<'src> {
    source: SourceStorage<'src>,
    document: ExecutableDocument,
    close: Option<pn_cbor_serde::account::OwnedClosingLease>,
}
impl<'src, 'account> std::fmt::Debug for ParsedExecutable<'src, 'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedExecutable").finish_non_exhaustive()
    }
}
impl<'src> std::fmt::Debug for OwnedParsedExecutable<'src> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedParsedExecutable").finish_non_exhaustive()
    }
}
pub struct IncompleteParse<'src, 'account> {
    source: Option<SourceStorage<'src>>,
    document: ExecutableDocument,
    close: Option<pn_cbor_serde::account::ClosingLease<'account>>,
}
pub struct OwnedIncompleteParse<'src> {
    source: Option<SourceStorage<'src>>,
    document: ExecutableDocument,
    close: Option<pn_cbor_serde::account::OwnedClosingLease>,
}
impl<'src, 'account> std::fmt::Debug for IncompleteParse<'src, 'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IncompleteParse").finish_non_exhaustive()
    }
}
impl<'src> std::fmt::Debug for OwnedIncompleteParse<'src> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedIncompleteParse").finish_non_exhaustive()
    }
}
impl<'src, 'account> IncompleteParse<'src, 'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
}
impl<'src> OwnedIncompleteParse<'src> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
}
impl<'src, 'account> Drop for IncompleteParse<'src, 'account> { fn drop(&mut self); }
impl<'src> Drop for OwnedIncompleteParse<'src> { fn drop(&mut self); }
impl<'src, 'account> Drop for ParsedExecutable<'src, 'account> { fn drop(&mut self); }
impl<'src> Drop for OwnedParsedExecutable<'src> { fn drop(&mut self); }
impl<'src, 'account> ParsedExecutable<'src, 'account> {
    pub fn source(&self) -> &[u8];
    pub fn definitions(&self) -> DefinitionIter<'_>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
    pub(crate) fn definition(&self, id: DefinitionId) -> Option<&Definition>;
    pub(crate) fn selection(&self, id: SelectionId) -> Option<&Selection>;
    pub(crate) fn value(&self, id: ValueId) -> Option<&Value>;
    pub(crate) fn type_ref(&self, id: TypeRefId) -> Option<&TypeRef>;
}
impl<'src> OwnedParsedExecutable<'src> {
    pub fn source(&self) -> &[u8];
    pub fn definitions(&self) -> DefinitionIter<'_>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
    pub(crate) fn definition(&self, id: DefinitionId) -> Option<&Definition>;
    pub(crate) fn selection(&self, id: SelectionId) -> Option<&Selection>;
    pub(crate) fn value(&self, id: ValueId) -> Option<&Value>;
    pub(crate) fn type_ref(&self, id: TypeRefId) -> Option<&TypeRef>;
}
pub struct DefinitionIter<'a> { document: &'a ExecutableDocument, next: u64 }
impl<'a> std::fmt::Debug for DefinitionIter<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DefinitionIter").field("next", &self.next).finish_non_exhaustive()
    }
}
impl<'a> Iterator for DefinitionIter<'a> {
    type Item = (DefinitionId, DefinitionKind, SourceSpan);
    fn next(&mut self) -> Option<Self::Item>;
}
pub(crate) enum Definition {
    Operation { kind: OperationKind, name: Option<SourceSpan>,
        variables: Vec<VariableDefinition>, directives: Vec<Directive>,
        roots: Vec<SelectionId>, shorthand: bool, span: SourceSpan },
    Fragment { name: SourceSpan, type_condition: SourceSpan,
        directives: Vec<Directive>, roots: Vec<SelectionId>, span: SourceSpan },
}
pub(crate) struct VariableDefinition {
    name: SourceSpan, ty: TypeRefId, default: Option<ValueId>,
    directives: Vec<Directive>, span: SourceSpan,
}
pub(crate) struct Directive {
    name: SourceSpan, arguments: Vec<Argument>, span: SourceSpan,
}
pub(crate) struct Argument {
    name: SourceSpan, value: ValueId, span: SourceSpan,
}
pub(crate) enum Selection {
    Field { name: SourceSpan, alias: Option<SourceSpan>,
        arguments: Vec<Argument>, directives: Vec<Directive>,
        children: Option<Vec<SelectionId>>, span: SourceSpan },
    FragmentSpread { name: SourceSpan, directives: Vec<Directive>,
        span: SourceSpan },
    InlineFragment { type_condition: Option<SourceSpan>,
        directives: Vec<Directive>, children: Vec<SelectionId>,
        span: SourceSpan },
}
pub(crate) enum Value {
    Variable { name: SourceSpan, span: SourceSpan },
    Int { lexeme: SourceSpan }, Float { lexeme: SourceSpan },
    String { decoded: String, span: SourceSpan },
    Boolean { value: bool, span: SourceSpan }, Null { span: SourceSpan },
    Enum { name: SourceSpan }, List { items: Vec<ValueId>, span: SourceSpan },
    Object { fields: Vec<Argument>, span: SourceSpan },
}
pub(crate) enum TypeRef {
    Named { name: SourceSpan, non_null: bool, span: SourceSpan },
    List { item: TypeRefId, non_null: bool, span: SourceSpan },
}
```

`SourceStorage` is a partial freeze: its retained borrowed, SDL-owned-copy and caller-custody roles, anchor and closing responsibility are fixed. The copied route's field is a gap: `OwnedSource<R>` in (`listing:sdlserde:guide-lexical-signatures`) is generic over the session provider, whose rules-owned binding in (`listing:sdlserde:guide-account-receiver`) carries the lane-handle loan in its type, while a borrowed result outlives that loan; the field waits for an owned copied-source form whose type carries no lane-handle loan (`dec:execution:account-retained-binding`), (`dec:sdlserde:source-identity`).

The single `close` field of each result and incomplete owner is also a partial freeze. Each live header, sequence and decoded-text page reservation keeps its own original authority inside the result owner, as `RetainedReservation<'account>` on the borrowed form and `OwnedClosingLease` on the owned form; a closing lease carries the obligations of at most the one reservation converted into it, and `ExecutableDocument` has no account lifetime with which to hold borrowed authorities (`dec:execution:account-retained-binding`), (`listing:execution:account-retained-types`). The holder of those authorities is a gap in this listing, and its logical storage is not priced: the page authorities of a multi-page decoded string and the replaced reservations retained until the temporary close checkpoint occupy no slot of (`dec:graphql:rules-storage`).

**Caveat (Private representation)** · `cav:graphql:parser-private-shape` The crate-visible record declarations above and their 256-byte record-slot and 128-byte frame-slot roles are frozen as the storage this guide is given, and the rules validator consumes them through the crate-visible accessors. Each variant, including inline `Vec` headers and spans, must fit its one 256-logical-byte record slot; each `Vec`'s elements are a separately reserved child-list sequence. `Segmented<T>` is physical backing for the design's zero-to-four then doubling logical capacities, with the full replacement and occupied-slot move charged even if its physical layout differs (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-validation-delivery`). The shared readers `parse_type_reference` and `parse_constant` push ordered typed production events, decoded leaves and original spans into this parser's `ProductionTarget` implementation and return its `TypeOutput` or `ConstOutput`, which are `TypeRefId` and `ValueId`; `VariableDefinition::ty` and `default` hold those completed coordinates, never an intermediate SDL document (`dec:sdlserde:shared-reader-output`), (`listing:sdlserde:guide-production-target`), (`alg:graphql:rules-parse`). The existing `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs` implementation belong to the legacy API and upstream dependency migration (`dec:graphql:rules-lexical-migration`). The reader hand-off is no permission to add a second AST or a second constant grammar (`dec:graphql:rules-storage`).

**Definition (Known consumers)** · `def:graphql:parser-consumers` Whole-document validation in `pn-graphql-cbor` consumes definition, selection, value and type records with their spans; native exchange and faithful-answer checking consume the completed parsing result through later rules stages. Source coordinates also support located diagnostics. The parser supplies no direct resolver, response writer, checked-view or authorization interface (`sig:graphql:rules-operations`), (`dec:graphql:rules-recorded`), (`def:graphql:rules-errors`).

## Boundary and implementation · `sec:graphql:parser-recipe`

**Decision (Language boundary)** · `dec:graphql:parser-language` Parse operation shorthand, explicit query, mutation and subscription definitions, named fragments, spreads, inline fragments, aliases, arguments, directives, variable definitions, default constants, nested lists and objects. Keep subscription as syntax and leave its unsupported-capability result to preparation. Keep every definition and duplicate occurrence for validation, including unused fragments and statically skipped selections. No field or variable count becomes a hidden parser ceiling (`dec:graphql:rules-language`), (`def:graphql:rules-document`), (`dec:graphql:rules-whole-document`).

**Procedure (Lexer and production frames)** · `alg:graphql:parser-frames` In `packages/graphql-cbor/src/rules/parser.rs`, obtain `pn-sdl-serde`'s October 2021 lexer from the retained source and a session built through the rules-owned common-account binding in `packages/graphql-cbor/src/sdl_resources.rs`; that session borrows the caller's selected `&Lane<'_>` through `Session::new(AccountResources::new(lane))` (`listing:sdlserde:guide-account-receiver`). Unresolved: qualification of the common-account production binding and a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`). Drive a vector of explicit production frames, each holding production kind, next expected token, opening span, destination coordinate and next child cursor. The single token-demand gate spans root, nested productions and delegated readers: it calls `peek_token` once at first grammar demand for an unconsumed occurrence, holds that descriptor across dispatch, optional and delimiter tests and frame returns, and calls `next_token` once only when committing to consume a non-End token; it clears the descriptor then and does not prefetch. End is peeked once and held, a shared reader returns its following delimiter with the descriptor still held, and a failed grammar test makes no further token demand. Each consumed token has one recognition and one repeated-use boundary, with at most one recognized unconsumed occurrence (`dec:graphql:rules-logical-sequences`), (`dec:sdlserde:token-occurrences`). For a type reference or constant, pass a parser-owned target to the shared iterative reader; it records ordered events, decoded leaves and spans into flat `TypeRef` or `Value` records and yields a coordinate only after completion, leaving the following delimiter to this parser. Parse variable-definition directive arguments as constants, and variable-bearing values with local frames and the same lexical leaf primitives. Require a nonempty document, nonempty selection sets and nonempty parenthesized argument and variable-definition lists; check the held End after a complete definition sequence. A type-system prefix at document position yields `NonExecutableDefinition` without constructing an SDL definition (`dec:sdlserde:shared-reader-output`), (`alg:graphql:rules-parse`), (`dec:graphql:rules-lexer`), (`def:sdlserde:lexical-handoff`).

**Algorithm (Production target mapping)** · `alg:graphql:parser-production-target` The executable target belongs in `packages/graphql-cbor/src/rules/parser.rs` and implements `pn_sdl_serde::lexical::ProductionTarget<'src, R>` for the common-account binding `R` of (`alg:graphql:parser-frames`), with `TypeOutput = TypeRefId` and `ConstOutput = ValueId`. The parser passes it by mutable reference to `parse_type_reference` or `parse_constant`, whose parameters are the lexer cursor, the target and the shared session, in that order. It borrows only the current builder, which stays alive for the whole production, including any continuation, with no detached work; the reader lends the session to each target call. `begin` opens the root frame. `accept` admits record storage before recording each located event, accumulates child coordinates on explicit frames in event order and appends each completed record on its matching `End`. `finish_type` or `finish_constant` returns the root record's coordinate only after the whole production. Each event's original SDL span maps into a parser span over the same byte positions; exact numeric lexemes and decoded string leaves are retained, and no SDL document or intermediate constant tree is built. On a failure after `begin` the reader calls `abort` once, which releases private incomplete frames with prepaid authority and leaves the reader's first cause in place (`sig:sdlserde:guide-production-target`), (`listing:sdlserde:guide-production-target`), (`alg:sdlserde:guide-common-parser`), (`dec:sdlserde:shared-reader-output`), (`alg:graphql:rules-parse`).

**Table (Target records)** · `tab:graphql:parser-production-target` The target emits these parser records when the corresponding typed production completes (`alg:graphql:parser-production-target`).

|Shared production|Completed parser record|Preserved evidence|
|-----------------|-----------------------|------------------|
|Named or list type reference, with non-null wrapper|`TypeRef::Named` or `TypeRef::List`|Name and wrapper span; ordered child coordinate.|
|Integer, float, string, Boolean, null or enum constant|Corresponding leaf `Value`|Exact numeric lexeme or decoded string and original leaf span.|
|Constant list or object|`Value::List` or `Value::Object`|Ordered item or member occurrences, including duplicate member names and enclosing span.|

**Procedure (Store construction)** · `alg:graphql:parser-store` In `packages/graphql-cbor/src/rules/ast.rs`, append each occurrence without erasing an earlier record; validation later builds its definition indexes from those occurrences in source order (`dec:graphql:rules-logical-sequences`). Store edges as typed coordinates checked against the retained source owner and record kind. Retain exact Int and Float lexemes, decoded String meaning with its raw span, duplicate object-field occurrences, variable references and source order. `parse_borrowed` retains an immutable loan. `parse_copied` calls the SDL source module's `OwnedSource::copy_in` on this intake's source handle, using its one charged copy and its 1,024-octet resident page reservations with a full final short page; the parser adds no second source copy or source reservation (`dec:sdlserde:storage`), (`def:execution:account-primitive-blocks`). `parse_owned` uses the account's custody capability to admit bookkeeping, source content extent at one logical byte per octet and a prepaid input close before transfer, with zero allocation-request delta; it never resizes, reallocates or rewrites that buffer (`dec:graphql:rules-source-custody`), (`dec:execution:account-reservation-custody`). The borrowed and copied routes call `pn_sdl_serde::source::Source::borrowed` on caller bytes, and the copied route then calls `OwnedSource::copy_in` on that handle. The custody route calls `Source::borrowed` only after successful custody transfer over the retained buffer; no route issues a second anchor. The SDL source module issues one opaque anchor for the intake, charging its fixed structural action and 128-logical-byte reservation independently of process issuance history; the parser retains the same anchor in source storage, coordinates and spans. Reborrowing or copying within that intake preserves it; a distinct intake receives a distinct anchor (`dec:sdlserde:source-identity`). Convert each SDL span to a parser span over the same bytes with checked `u64` offset conversion; a host width failure is operational, not a language refusal or an accounting operand. Every stored record, separately stored occurrence, span, edge or index entry and the syntax-owner header uses a 256-logical-byte slot; each production frame uses a 128-logical-byte slot. Each separate record-kind table, child/occurrence list and frame stack starts at zero capacity, reserves four slots on first insertion and doubles before insertion beyond capacity. For high-water occupancy n, capacity is zero if n is zero and otherwise the least of 4, 8, 16, ... at least n; growth admits the full replacement and prepaid close, moves occupied slots in increasing position order and retains the replaced reservation until the temporary close checkpoint. Each decoded string uses one-byte octet slots in 1,024-octet resident pages from its origin, reserving a full final short page and never replacing earlier pages. Returned host allocation or layout failure remains operational, and a started logical request stays spent (`dec:graphql:rules-storage`), (`dec:execution:account-logical-quantities`). Check half-open spans against resident bytes and index only after checked `usize` conversion. Publish success only after End, with frames settled and closing authority transferred to the result (`dec:graphql:rules-storage`), (`dec:graphql:rules-lexer`), (`dec:execution:account-host-allocation`).

**Procedure (Flat disposal)** · `alg:graphql:parser-disposal` Store nodes and occurrence lists in segmented non-recursive buffers; each child edge is a coordinate rather than an owning `Box`. Clone, equality and debug walkers use explicit frames. Close visits each retained flat record and source reservation once, with exact-counter work bounded by admitted widths, and settles releases at the owning operation's prescribed checkpoint. A completed or failed parse closes its temporary frame-stack and replaced-sequence reservations after its final productive action and before return, in reverse acquisition occurrence order; a returned syntax owner closes after its productive joins, in reservation occurrence order. Physical drop timing selects no accounting transition (`dec:graphql:rules-closing`), (`dec:execution:account-closing-transitions`). Finite reserved settlement neither drains nor retries a source, and a failed release retains the resource, its logical capacity, obligation and separate cause; repeated closing cannot repeat an ended settlement. A panic cannot mint syntax success. The parser invokes no resolver and has no async scheduler; cancellation is observed at the next admitted transition (`dec:graphql:rules-storage`), (`def:execution:account-action-ending`), (`dec:execution:iterative-accounted-walks`).

## Accounting and failure order · `sec:graphql:parser-accounting`

**Definition (Parser name lookup)** · `def:graphql:parser-name-lookup` At a definition Name, test `query`, `mutation`, `subscription` in that order, then `fragment`; after those miss, test the SDL type-system prefixes in (`dec:sdlserde:syntax-recognition`)'s top-level candidate order to select `NonExecutableDefinition`. At a fragment type condition, test the single `on` candidate. Each candidate comparison checks exact UTF-8 byte length first, then octets from the start in common comparison blocks until mismatch or completion. Every candidate remains in the charged prefix even when an index or branch table locates it physically (`dec:graphql:rules-language`), (`alg:graphql:rules-parse`), (`dec:execution:account-logical-lookup`), (`def:execution:account-primitive-blocks`). The candidate sequence is fixed by (`dec:graphql:rules-logical-sequences`) and its length-first octet equality by (`def:graphql:rules-lookup-operands`).

**Algorithm (Primitive sequence)** · `alg:graphql:parser-charges` All parser work is serial in definition and child-occurrence order; a forked caller supplies its selected lane, but parsing declares no child fork (`dec:graphql:rules-logical-sequences`). The gate's one first peek recognizes each demanded occurrence, and its one `next_token` on commitment charges the repeated-use boundary for each consumed non-End token; the terminal End is recognized once and remains held. The shared lexer charges those transitions through the selected account and the parser charges neither trace again: the cursor anchor, language and starting offset are its key, checked in that order, with the singleton retained-occurrence lookup and finite cold reconstruction prescribed by (`dec:sdlserde:token-occurrences`). For each parser transition admit the contextual-name comparison before selecting a branch, a 128-logical-byte frame slot before changing depth, a 256-logical-byte record or entry slot before insertion and a 1,024-octet page before the first octet of that decoded-string page; retain the complete admitted comparison block when a mismatch occurs within it. This parse builds no definition index or duplicate-name search; validation builds and searches those indexes from retained occurrences in the order of (`dec:graphql:rules-logical-sequences`) and (`def:graphql:rules-lookup-operands`). Coordinate equality checks owner relation, kind and exact local slot in that order. Each retained edge insertion pays its checked table operation and its sequence's zero-to-four then doubling replacement capacity. Each parser-owned header, record sequence, child list, frame sequence, replacement and decoded-text page reserves resident logical capacity through the selected `Lane::reserve_resource(phase, ReservationKind::Resident, capacity, cost, close)`, starts the returned permit and records backing acquisition or returned failure before use; `capacity` is the schedule's logical quantity and `close` is its prepaid finite release quote (`listing:execution:account-capability-types`). On an owned-result entry each retained reservation then converts to its `OwnedClosingLease` with `RetainedReservation::into_owned` through the lane's owned backing, without another admission (`dec:execution:account-retained-binding`), (`sig:execution:account-retained-interface`). Replacement admits the full new reservation, moves occupied slots in increasing position order at their fixed logical span and keeps the old reservation until its temporary close checkpoint (`def:graphql:rules-lookup-operands`), (`dec:execution:account-logical-lookup`), (`def:execution:account-primitive-blocks`). Each admission uses `parse-executable.POINT`, where POINT is `comparison`, `frame-push`, `record-reserve`, `string-decode`, `source-copy`, `source-custody` or `close` (`listing:graphql:parser-support`). Custody charges its content extent as retained resident capacity and no allocation request for the caller's existing backing; source close covers one reserved finite release with quote growth based on that logical extent, independent of spare capacity (`dec:graphql:rules-source-custody`), (`dec:execution:account-cleanup-reservation`). Exact arithmetic widens lengths or counters before use. Optional newline scanning, excerpt construction and diagnostic formatting pay their prescribed reporting work. A syntax root is one logical level above the caller's semantic depth; each child syntax record adds one, while cursors and indexes add storage but no syntax depth; the delegated readers keep their published node-depth convention. A source-span action visits at most its checked octet extent; a coordinate comparison visits finite owner and kind fields and local-slot limbs; a table search visits at most its retained entry count and their finite equality traces; a frame transition reads one record and installs only its immediate children. These are per-action bounds, not document ceilings. Release depth guards on return and failure (`dec:graphql:rules-account`), (`def:graphql:rules-depth`), (`tab:execution:account-finite-families`), (`tab:execution:account-primitive-charges`).

**Argument (Closing before ownership)** · `arg:graphql:parser-closing` Admit close work before retaining an owned source, decoded string, frame or record; enlarge its quote at the prescribed checkpoint before growth. A refused prescribed admission under a bounded allowance starts no corresponding primitive and latches exhaustion in that account; no new productive work starts under that account, in any of its lanes or any operation sharing it, while previously admitted closing and the exhaustion outcome remain and other allowances are unaffected (`dec:transport:allowance-refusal-amendment`), (`rule:execution:no-calls-after-exhaustion`). Host allocation, layout failure and ActionEnded remain distinct from exhaustion and grammar refusal. A grammar failure is reported only when its reached token or production transition establishes it before an operational stop. Borrowing and copying leave the caller's input intact; custody returns the original bytes on failure, releases the unused input hold and closes incomplete syntax separately. The selected lane's `hold_close` establishes a borrowed hold carried by `ClosingLease`, and an owned-backed lane's `hold_owned_close` establishes an owned hold carried by `OwnedClosingLease`, and an actual release must precede successful `settle` and `close`. Temporary reverse-order checkpoints precede return; retained-result checkpoints follow productive joins in reservation order. An early physical release does not debit or release logical capacity before its checkpoint; a late release keeps that checkpoint pending. A failed close retains its owner and separate cause; neither lease drop nor an ended retry proves release (`dec:graphql:rules-source-custody`), (`listing:execution:account-capability-types`), (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-closing-transitions`), (`dec:graphql:rules-closing`).

**Definition (Custody accounting measure)** · `def:graphql:parser-custody-accounting` Successful custody records one logical retained resident byte per source octet, and refusal records no acquired retention. The custody request has no allocation-request delta for that buffer. Physical capacity, spare allocation and allocator history supply neither this measure nor the closing quote, so equal content with equal initial account state yields the same custody charge and observation (`dec:graphql:rules-source-custody`), (`dec:execution:account-logical-quantities`), (`def:execution:account-observations`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

## Controls and verification · `sec:graphql:parser-controls`

**Verification (Trace obligations)** · `verif:graphql:parser-trace` Connect each parser region to its grounds and an independently constructed neighbour. Compare equal source content with different caller buffer capacities, allocator histories, source-anchor issuance histories and physical token-cache states at equal initial account state: custody extent, token trace, charges, holds, first serial refusal and syntax agree, while distinct intakes retain distinct owners. Independently compute sequence capacity and 256-byte record or 128-byte frame reservations at occupancy 0, 1, 4 and 5, plus decoded-string page reservations at lengths 0, 1, 1,024 and 1,025; compare the charged replacement moves and delayed old-capacity release. Contrast copied SDL intake with caller-buffer custody without charging a second parser source copy. For a shorthand document, nested selection, shared constant and type reader, failed delimiter and terminal End, record the exact `peek_token` and `next_token` calls: one first peek per demanded occurrence, one next per consumed non-End token, no extra demand at frame return or shared-reader delimiter, and one held End peek with no consumption. On an owned-result entry, compare an existing account-wide stop with missing owned authority; the stop takes precedence, while OwnerRequired alone returns `UnsupportedCapability { capability: "owned-closing" }` with intact input, no charge, no acquisition and no new latch (`dec:graphql:rules-logical-sequences`), (`def:graphql:rules-errors`). Exercise the input-derived finite bounds for source spans, coordinate comparisons, searches and frame transitions, plus one final non-progress source attempt if the selected provider declares contention. Close a borrowed result before and an owned result after the productive borrow ends; verify actual release at the prescribed checkpoint, ActionEnded without a success token, retained failed-release ownership and no repeated settlement. A debug assertion needs a cited adopted invariant and a deliberate broken control; bounds checks on outside bytes and cross-owner coordinates are ordinary returned checks (`dec:graphql:rules-account`), (`dec:sdlserde:token-occurrences`), (`dec:sdlserde:source-identity`), (`dec:execution:account-closing-transitions`), (`rule:practice:assertion-labels`), (`verif:graphql:rules-control-scope`).

**Table (Region trace)** · `tab:graphql:parser-trace` These rows locate the controls and their failure neighbours (`verif:graphql:parser-trace`).

|Region|Grounds and valid neighbour|Deliberate failure and evidence|
|------|---------------------------|-------------------------------|
|Lexer handoff in `parser.rs`|One shared October 2021 token cursor; valid comments, commas and block string|Malformed token and UTF-8 prefix return located lexical failure; no second preflight.|
|Production frames in `parser.rs`|Shorthand, named operation, fragment, directive and defaults retain spans|Empty selection, empty arguments, missing delimiter and SDL prefix refuse; no partial token.|
|Owner store in `ast.rs`|Duplicate names and object fields remain ordered occurrences|Wrong-owner coordinate and out-of-range span are rejected before indexing.|
|Source and disposal in `ast.rs`|Borrowed, copied and custody routes agree on spans and decisions; deep input closes on a small call stack|One-short admission, ActionEnded and host allocation failure retain source and close reservations; custody records content extent across different spare capacities; failed release retains its owner and a second close cannot repeat an ended settlement.|

**Verification (Minimal path to case)** · `verif:graphql:parser-cases` Add `packages/graphql-cbor/tests/graphql_parser.rs` with literal expected syntax and spans rather than comparing the parser with itself. `pn_transport_test_fixtures::graphql::cases()` may hold reusable static vectors only after its accepted fixture contract supplies exact IDs and values. The package's owner-local `packages/graphql-cbor/src/test_support/graphql_parser.rs` under non-default `test-support` uses the support root's `Site`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` shapes (`listing:graphql:parser-support`). Because syntax records are crate-visible, an integration test compares literal selections, values and type references through `syntax_rows`, a pre-order walk with explicit frames that copies record kind, syntax depth and spans into owned rows with fallible reservation; it reads the store and never parses. `inspect` checks owner, span, edge and order properties through the charged owner comparison without repairing state. `SyntaxRow::same_syntax` replaces derived row equality and charges each compared field through the selected session. One-short stops use the codec's `AccountProbe` and `AllocationPlan` on the real selected lane's account, targeting `parse-executable.POINT` (`sig:execution:account-recorder-interface`), (`alg:graphql:parser-charges`). Custody controls compare identical bytes with different spare capacities and allocator histories at equal initial account state, then check equal retained content extent, closing quantities, admitted charges and first refusal. Refusal before transfer and grammar failure after transfer return the exact original bytes; separate ActionEnded and failed settlement controls retain incomplete state and close authority without repeated settlement. An owned syntax control closes after its productive borrow ends (`dec:graphql:rules-source-custody`), (`dec:graphql:rules-closing`), (`dec:execution:account-owned-closing`), (`def:testing:shared-events`), (`def:testing:shared-inspection`).

**Listing (Parser support)** · `listing:graphql:parser-support`

```rust
// pn_graphql_cbor::test_support::graphql_parser; feature test-support
use crate::rules::ast::{OperationKind, ParsedExecutable, SourceSpan, ValueKind};
pub const OWNER: &str = "pn-graphql-cbor";
pub const OPERATION: &str = "parse-executable";
pub const POINTS: [&str; 7] =
    ["comparison", "frame-push", "record-reserve", "string-decode", "source-copy", "source-custody", "close"];
pub fn site(point: &'static str) -> Result<super::Site, super::SetupFailure>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Operation { kind: OperationKind, shorthand: bool },
    Fragment, VariableDefinition, Directive, Argument,
    Field, FragmentSpread, InlineFragment, Value(ValueKind),
    NamedType { non_null: bool }, ListType { non_null: bool },
}
#[derive(Clone, Debug)]
pub struct SyntaxRow {
    pub depth: u64,
    pub kind: RowKind,
    pub span: SourceSpan,
    pub name: Option<SourceSpan>,
    pub alias: Option<SourceSpan>,
    pub decoded: Option<String>,
}
impl SyntaxRow {
    pub fn same_syntax<R: pn_sdl_serde::resources::Resources>(
        &self, other: &Self, session: &pn_sdl_serde::resources::Session<R>,
    ) -> Result<bool, pn_sdl_serde::error::Error<R::Stop>>;
}
pub fn syntax_rows(parsed: &ParsedExecutable<'_, '_>) -> Result<Vec<SyntaxRow>, super::SetupFailure>;
pub fn inspect(parsed: &ParsedExecutable<'_, '_>) -> super::Inspection;
```

**Definition (Support meaning)** · `def:graphql:parser-support` `site` returns the site for one of `POINTS` under `OWNER` and `OPERATION` and refuses any other point with a `SetupFailure` of kind `SetupFailureKind::InvalidPlan`. `syntax_rows` lists each definition, then its variable definitions, directives and selections, with every argument, value and type reference after the record that holds it, in source order; `depth` is the syntax depth of (`def:graphql:rules-depth`) counted from 1 at a definition, `name` is the record's name span, `alias` only a field's alias, and `decoded` only a String value's decoded text. A failed row reservation returns a `SetupFailure` of kind `SetupFailureKind::HostResourceFailure`, never a shortened list. `inspect` reports `Coverage::Complete` only after checking that every coordinate names this document's source identity and an existing record of its kind, every span lies within the retained bytes with start no greater than end, and definitions appear in source order; each finding names (`dec:graphql:rules-storage`) or (`dec:graphql:rules-source`) as the property it checks (`def:testing:shared-inspection`), (`rule:testing:guide-contract`).

**Table (Path to case)** · `tab:graphql:parser-cases` Each expected result is literal test data to be supplied by the test owner, not a claim that the fixture crate already contains it (`verif:graphql:parser-cases`).

|Case and path|Input and expected result|Fault and evidence boundary|
|-------------|-------------------------|---------------------------|
|`shorthand_and_fragments`, `tests/graphql_parser.rs`|Literal `{ a ...F } fragment F on T { b }`; a shorthand operation at `[0,10)` then a fragment at `[11,32)`, in source order, with independent name and selection spans|No fault; source and occurrence order.|
|`variable_defaults`, `tests/graphql_parser.rs`|Literal `query Q($v: [Int!] = [1, {a: "s"}] @c) { f(x: $v, y: {z: [$v]}) @d }`; one named operation, one variable with its list type, constant default and constant directive, and a field whose arguments retain both variable references and the object and list values|No fault; constant reader and local variable grammar share token stream.|
|`empty_and_bad`, `tests/graphql_parser.rs`|Literals `{}` (`Grammar` at `[1,2)`, `Selection`), `{ f() }` (`Grammar` at `[4,5)`, `NonemptyArguments`), `query Q() { a }` (`Grammar` at `[8,9)`, `NonemptyVariableDefinitions`), `type T { a: Int }` (`NonExecutableDefinition` at `[0,4)`) and `{ a(b: 1.) }` (`Lexical` with the shared lexer's invalid-number code and span); no document|Refusal after a completed prefix; close and source ownership; `parse_copied` leaves caller bytes unchanged, and failed release retains the private copy and its close obligation.|
|`deep_and_stopped`, `tests/graphql_parser.rs`|Generated deep literal with independent expected depth and span positions|One-short `frame-push` and `record-reserve`, plus returned allocation failure; no recursive drop.|
|`logical_storage`, `tests/graphql_parser.rs`|For one 256-byte record sequence, occupancy 0, 1, 4 and 5 retains respectively 0, 1,024, 1,024 and 2,048 logical bytes; for one 128-byte frame sequence it retains 0, 512, 512 and 1,024. Decoded text of 0, 1, 1,024 and 1,025 octets retains 0, 1,024, 1,024 and 2,048 logical bytes.|At the fifth slot, admit the full replacement and move four occupied slots in increasing order; keep the prior reservation until the temporary checkpoint. At the 1,025th decoded octet, acquire the second page without replacing the first (`dec:graphql:rules-storage`).|
|`held_token_gate`, `tests/graphql_parser.rs`|Literal `{x}` demands four occurrences: `{`, `x`, `}` and End. It peeks each once, consumes the three non-End tokens once each with `next_token`, and holds End without consuming it: four first recognitions and three repeated-use boundaries.|A failed delimiter and a shared-reader return add no peek of an already held descriptor; a physical token-cache change does not change this trace (`dec:graphql:rules-logical-sequences`).|
|`owned_result_preflight`, `tests/graphql_parser.rs`|Each owned-result entry returns `UnsupportedCapability { capability: "owned-closing" }` on a borrowed-only lane, with no partial owner and with caller input intact.|An existing account-wide stop takes precedence; missing owned authority alone adds no charge, acquisition or latch. After acquisition, force a syntax failure and a failed close and retain `OwnedIncompleteParse` with its original `OwnedClosingLease` (`def:graphql:rules-errors`), (`dec:execution:account-owned-closing`).|
|`custody_and_return`, `tests/graphql_parser.rs`|Caller-owned bytes with equal content and different spare capacities; successful syntax has identical spans, source content extent and charges at equal initial account state, and malformed syntax returns the exact original buffer|Refuse `source-custody` before transfer, then fail after admitted bookkeeping; verify unchanged length, capacity, bytes, original ownership, spent bookkeeping, released unused input hold and separately closed syntax (`dec:graphql:rules-source-custody`).|
|`ended_and_close`, `tests/graphql_parser.rs`|A source-provider final non-progress attempt yields ActionEnded with no completed syntax; an owned result survives its productive borrow and closes at its declared checkpoint|Retain incomplete source and its first cause; force failed release, inspect retained capacity and authority, and verify repeated close does not repeat settlement (`def:execution:account-action-ending`), (`dec:execution:account-owned-closing`), (`dec:execution:account-closing-transitions`).|
|`cancel_and_model_end`, `tests/graphql_parser.rs`|Cancel between two parser transitions; separately end a finite model reservation after its last permitted attempt|Return the distinct operational cause with incomplete syntax and original close authority, without a completed token or later productive advance (`dec:graphql:rules-closing`), (`def:execution:account-action-ending`).|

**Verification (Required commands)** · `verif:graphql:parser-commands` Once code and prerequisites exist, from the repository root select `cargo metadata --locked --offline --format-version=1`, `cargo metadata --manifest-path packages/graphql-cbor/Cargo.toml --no-default-features --locked --offline --format-version=1`, the same command with `--features engine`, and `python3 -B ci/discipline.py` in the current entry's isolated environment with its required resolution outputs. Select `cargo build --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features`, `cargo clippy --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --no-deps -- -D warnings`, the same Clippy selection with `--features test-support`, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --test graphql_parser --offline --locked --profile gate`, and the corresponding engine-feature build, Clippy and parser test with `--features engine,test-support` for the test; run `cargo +nightly fmt --all -- --check`, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --test graphql_parser --offline --locked --release`, the package-wide Rules/records selections of (`tab:testing:cargo-new`), whole-tree label check, changed-Markdown format check and diff whitespace check on the combined change. Gate and release selections must use the qualified toolchain and admitted feature graph; the accepted measured-entry and tools guides own later command replacement. A detached syntax-provider witness is required for the SDL owner, not established by this parser's account recorder. These are future implementation checks, and none of these code gates is claimed to have run (`rule:practice:documentation-verification`), (`verif:graphql:rules-resource-controls`), (`verif:sdlserde:resource-controls`).

## Integration requests · `sec:graphql:parser-integration`

**Requirement (Package integrator)** · `req:graphql:parser-package-integration` In `packages/graphql-cbor/src/lib.rs`, declare and export `pub mod rules` without an `engine` feature gate, and declare `pub mod ast; pub mod parser;` from its `rules` module root; add `packages/graphql-cbor/src/rules/mod.rs` only as the shared module root owned by the package integrator. In `packages/graphql-cbor/Cargo.toml`, add the `pn-sdl-serde` dependency and `pn-cbor-serde` with its `value` feature, which makes `pn_cbor_serde::account` available and is the feature its `test-support` already selects (`dec:execution:account-concrete-interface`), unless the SDL model and lexer change has already supplied those edges and the crate-visible `sdl_resources` module; keep the new parser independent of the legacy upstream parser and engine features. If no earlier accepted change has created it, add a non-default `test-support` feature forwarding `pn-cbor-serde/test-support`, declare `#[cfg(feature = "test-support")] pub mod test_support;` in `src/lib.rs`, and create `src/test_support/mod.rs` as the package's support root holding the shared shapes of (`def:testing:shared-events`) and (`def:testing:shared-inspection`); then declare `pub mod graphql_parser;` in that root. The existing `lexical`, `parse`, `select`, `graph`, `count` and `check_default` facade remains a separately owned migration concern: this parser edits none of `src/lexical.rs`, `src/graph.rs` or `src/expansion.rs` and re-exports no upstream AST types. The legacy API and upstream dependency migration owns replacement or retirement of the `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs` after the shared lexer and owned parser exist (`dec:graphql:rules-home`), (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-lexical-migration`).

**Requirement (Root integrator)** · `req:graphql:parser-root-integration` Add the accepted `pn-sdl-serde` and account feature edges needed by `pn-graphql-cbor` to root `Cargo.toml` and `Cargo.lock`, and join the GraphQL package's selected feature graphs to the operative verification entry. If the already accepted package introductions have supplied those exact edges, make no duplicate edit. While `ci/check.sh` remains the operative entry, append `docs/guides/graphql-parser.md` to the fixed operand roster of its `step markdown` command, and add the parser test and support Clippy selections of (`verif:graphql:parser-commands`) after its existing `pn-graphql-cbor` steps when the test exists. The root integrator owns lock regeneration and any `.linter/` owner or citation-permission edit required for new `rules` source; the parser guide introduces no new package or wire identifier (`dec:practice:code-home`), (`dec:graphql:rules-parser-delivery`).

**Requirement (Testing guide integrator)** · `req:graphql:parser-testing-integration` In the test-file index of `docs/testing.md`, add `packages/graphql-cbor/tests/graphql_parser.rs` with the cases in (`tab:graphql:parser-cases`) in the code commit that creates the test. The fixture maintainer adds rows to the existing `testing/fixtures/src/graphql.rs` home only if reusable literal vectors with fixed IDs are actually supplied; the package integrator wires the owner-local test support root. No empty fixture or support marker is required (`rule:testing:shared-file-owner`), (`alg:testing:shared-fixtures`), (`tab:graphql:parser-cases`).

**Requirement (Status and legacy owner)** · `req:graphql:parser-status-integration` The documentation integration owner records the accepted guide and later code separately in `docs/design/transport-design-status.md` under (`tab:transport:implementation-gaps`), with their respective commit IDs and evidence, and enters the deferred scenarios of (`cav:graphql:parser-backlog`) in that completion record or its linked backlog. The legacy API and upstream dependency migration owner, rather than this parser, retires old re-exports and adapts uses of the old facade (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-lexical-migration`).

## Open conditions and examination · `sec:graphql:parser-open`

**Open Question (Remaining joins)** · `open:graphql:parser-contract-joins` Custody intake retains source content extent (`dec:graphql:rules-source-custody`), source identity is issued by SDL Serde (`dec:sdlserde:source-identity`), and first recognition and repeated token use follow (`dec:sdlserde:token-occurrences`). Every productive port receives the selected shared `&Lane<'_>`; a serial caller obtains its root lane before calling and a forked caller passes its selected lane (`dec:execution:account-shared-borrow`), (`dec:execution:account-lane-capabilities`). Unresolved: qualification of the common-account production binding and a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`). The owned promotion provider is (`dec:execution:account-owned-provider`). Unresolved: admission and qualification of its fallible Rc allocation on the selected compiler. Settles with (`open:execution:account-owned-promotion`). The borrowed or owned retained return and close binding is (`dec:execution:account-retained-binding`). Unresolved: compile and runtime qualification of this parser's retained result and failed-parse carrier. Settles with (`open:execution:account-retained-owner-lifetime`). Unresolved: a sendable closing capability for a result that must cross threads. Settles with (`open:execution:account-sendable-capability`). Unresolved: the supplementary-scalar and surrogate interpretation of October 2021 source text. Settles with (`open:sdlserde:unicode-contract`). These joins supply no substitute parser, source adapter or account (`assum:sdlserde:resource-handoff`), (`dec:graphql:rules-parser-delivery`).

**Caveat (Qualification and compatibility)** · `cav:graphql:parser-open-evidence` Account adapter qualification remains with (`open:execution:account-adapter-evidence`) and concrete primitive evidence with (`open:execution:account-guide-evidence`); an affected route waits for that evidence. This parser does not resolve historical runtime-type evidence, which follows (`dec:evidence:records-runtime`) with the unavailable cases of (`cav:evidence:records-runtime-limit`). Its new no-feature-gate surface coexists with the existing facade until the legacy API migration owner assesses its retirement under (`dec:compatibility:migration-retirement`); the new API inherits neither `Limits` nor the legacy default-document policy (`obs:graphql:rules-existing-parser`), (`dec:graphql:rules-lexical-migration`).

**Caveat (Deferred tests)** · `cav:graphql:parser-backlog` Two scenarios of the `pn-graphql-cbor` parser change are deferred in the risk-backed form. First, generated executable documents with token-boundary mutations (comments, commas, block strings and spreads at every production edge), compared against an independent grammar oracle and the shared lexer's token stream: they could expose a frame transition that mis-parses only at an unnamed token adjacency, against (`alg:graphql:rules-parse`) and (`dec:graphql:rules-lexer`); the focused cases and shared lexer boundary vectors cover only named adjacencies. Second, a sweep of every one-short admission ordinal over a medium document instead of the named sites: it could expose a stop at an unnamed site that yields a partial document or loses a close reservation, against (`dec:graphql:rules-closing`) and (`inv:execution:exhaustion-cannot-masquerade-as-completion`); the focused cases select `frame-push`, `record-reserve`, ActionEnded, returned allocation failure and failed settlement. Both lie outside the focused floor because each production, refusal and stop path has a selected case. Their trigger is a parser defect found outside the named cases or a change to the frame machine or store growth, and their owner is the `pn-graphql-cbor` package owner. They replace no required case in (`tab:graphql:parser-cases`) (`def:testing:deferred-test`), (`rule:testing:focused-floor`).

**Verification (Separate examinations)** · `verif:graphql:parser-examination` Independent guide examination checks the design argument, labels, proposals and consumed-provider joins under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`); its accepted commit and label belong in the status entry. Code examination checks the implemented tree and actual commands, including source ownership, stops, close and deliberate invalid inputs. Guide acceptance alone establishes no code conformance (`crit:practice:finished-set`), (`dec:graphql:rules-parser-delivery`).
