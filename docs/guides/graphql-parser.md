# Executable GraphQL parser · `guide:graphql:parser`

**Abstract (Executable syntax)** · `abst:graphql:parser-guide` This guide specifies the `pn-graphql-cbor` flat, source-retaining parser for October 2021 executable documents. Parsing does not validate a document against a schema, choose an operation or execute a field. The upstream-parser facade is a separate migration input. Implementation status is recorded by code commit in (`tab:transport:implementation-gaps`) under (`dec:graphql:rules-parser-delivery`) and (`def:practice:document-stages`).

## Interface contract · `sec:graphql:parser-interface`

**Decision (Contract status)** · `dec:graphql:parser-provider-status` The Rules design fixes the plain `ParsedExecutable` success token, source routes, selected `&Lane<'_>` receiver, October 2021 grammar, and failure classes (`sig:graphql:rules-operations`), (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`), (`def:graphql:rules-errors`). This guide freezes the delegated Rust representation and action order. The selected lane records charges; it does not change their amount (`dec:execution:account-shared-borrow`), (`dec:graphql:rules-account`). The SDL source module issues identity and owns copied intake (`dec:sdlserde:source-identity`), (`dec:sdlserde:storage`). `Session::new(AccountResources::new(lane), requirements)` supplies the common lexical session; its `ResultRequirements` select `Plain` for all three roles, because this resident binding retains no closing obligation (`def:sdlserde:session`). Unresolved: qualification of the common-account production binding and a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`). Coordinate equality uses the charged owner and ordered kind and slot checks (`def:graphql:rules-lookup-operands`).

**Signature (Public surface)** · `sig:graphql:parser-public` `pn_graphql_cbor::rules::parser` provides `parse_borrowed`, `parse_copied` and `parse_owned` without a feature gate; `pn_graphql_cbor::rules::ast` holds their syntax model (`dec:graphql:rules-parser-delivery`). Each entry takes source, language and selected shared lane in that order. Borrowed intake retains the caller's byte loan, copied intake uses the SDL source module's accounted copy, and custody returns the original complete buffer in `OwnedParseFailure` on failure (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`). Source identity is issued at intake (`dec:sdlserde:source-identity`). Lexical failure keeps the shared code and span (`def:sdlserde:lexical-handoff`). An operational stop borrows the account's retained failure slot; observing it does not request an owned copy (`sig:execution:account-error-interface`). Public types implement `Debug` (`rule:testing:lint-contract`). Parsing alone does not validate, select or execute (`def:graphql:rules-states`).

**Listing (Parser entry)** · `listing:graphql:parser-entry`

```rust
// pn_graphql_cbor::rules::parser
pub fn parse_borrowed<'src, 'account>(
    source: &'src [u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::ParsedExecutable<'src>, ParseFailure<'account>>;
pub fn parse_copied<'account>(
    source: &[u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<super::ast::ParsedExecutable<'static>, ParseFailure<'account>>;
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
) -> Result<super::ast::ParsedExecutable<'static>, OwnedParseFailure<'account>>;
pub struct OwnedParseFailure<'account> {
    pub source: Vec<u8>,
    pub cause: ParseFailure<'account>,
}
impl<'account> std::fmt::Debug for OwnedParseFailure<'account> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedParseFailure").field("cause", &self.cause).finish_non_exhaustive()
    }
}
```

**Signature (Selected-lane bindings)** · `sig:graphql:parser-capability-bindings` The three entry signatures in (`listing:graphql:parser-entry`) freeze source, language, lane, result and failure roles. A serial caller obtains a root from `LaneAccount::root` or `OwnedAccount::root_lane`; nested and forked callers pass their selected lane (`dec:execution:account-shared-borrow`). Plain parsed syntax and copied source have no retained account loan solely for disposal, and their result type has no account lifetime (`dec:graphql:rules-closing`), (`dec:sdlserde:resource-binding`). A route that actually retains an external or semantic close obligation preflights its closing capability in the order of (`dec:execution:account-capability-identity`); missing owned authority is `UnsupportedCapability { capability: "owned-closing" }` (`def:graphql:rules-errors`). None of the three entries acquires such an obligation, so none returns that variant or builds a holder. The selected owned provider uses `Rc::new` (`dec:execution:account-owned-provider`). Unresolved: implementation qualification of owned promotion. Settles with (`open:execution:account-owned-promotion`).

**Argument (Failure and authority)** · `arg:graphql:parser-failure` Syntax and lexical failures are located source failures. Exhaustion occurs when the next prescribed admission is refused by a bounded allowance; reaching the ceiling exactly is not exhaustion. The refusing account admits no new productive work in any lane or sharing operation, while other allowances are unaffected; admitted closing and the exhaustion outcome remain (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`). Operational causes retain their own classes, including ActionEnded, deterministic RequestLayout or IncompatibleBacking, cancellation, an admitted adapter's failure and a supplier's violation of its admitted work contract; they do not become `Grammar` (`def:graphql:rules-errors`), (`dec:execution:account-host-allocation`). A shared reader's `Syntax` failure becomes `Grammar` at its primary span, with `TypeReference` or `Value` where that production was expected to start, `Name` where a name was expected, and `Delimiter` otherwise. `Stopped` becomes `Operational`. `HostResource` is recorded through `Lane::fail` and becomes `Operational`. `UnsupportedCapability` keeps its identifier (`def:sdlserde:errors`), (`dec:graphql:rules-parser-account-conversion`). The fixed October 2021 route runs no Serde or model operation and no source or sink adapter, so `UnsupportedEdition`, `UnsupportedSerdeShape`, `ModelShape`, `Source` and `Sink` have no parser outcome, and none of them is relabelled as another class. Unresolved: a shared-reader failure carrier without these five, or the reachable cause and typed propagation of each one it keeps. Settles with (`open:graphql:rules-shared-reader-errors`). A grammar failure is reported only when the reached token or transition establishes it before an operational stop (`dec:sdlserde:error-order`), (`dec:graphql:rules-diagnostics`). Host failure to supply memory supplies no library outcome, diagnostic or recovery (`inv:execution:deployment-remains-supplied-by-the-consumer`). A failed borrowed or copied parse leaves caller bytes intact; failed custody returns the original complete buffer. Plain incomplete syntax is disposed within its creating actions and has no closing lease (`dec:graphql:rules-closing`), (`dec:graphql:rules-source-custody`). `SourceSpan` retains a checked byte interval and anchor, so optional formatted diagnostics cannot alter an established syntax result (`dec:graphql:rules-diagnostics`).

**Signature (Syntax ownership)** · `sig:graphql:parser-ast` `ParsedExecutable` privately holds the flat `ExecutableDocument` and exact source bytes, without an account lifetime or closing lease for plain syntax (`dec:graphql:rules-storage`), (`dec:graphql:rules-closing`). `SourceSpan` and the four coordinate types omit derived `PartialEq` and `Eq`; `AccountedCoordinateEq::same_coordinate` uses the selected session to check source owner, coordinate kind and local slot in that order, stopping at the first difference (`dec:sdlserde:source-identity`), (`def:graphql:rules-lookup-operands`). Span equality compares source owner first, then checked start and end offsets at the data-natural costs of (`def:graphql:rules-lookup-operands`). `SyntaxRow::same_syntax` compares fields in record order, using those helpers and text-key equality for decoded text. Private fields prevent constructing a success token or splicing foreign coordinates. Crate-visible accessors serve validation; public access exposes source bytes and ordered definitions (`dec:graphql:rules-parser-delivery`). Spans are checked half-open byte ranges over the retained source anchor; offsets are checked `u64` aggregates and only convert for resident indexing (`dec:graphql:rules-source`). Plain `Drop` walks flat storage iteratively, with its ordinary disposal included in the creating action's charge (`dec:execution:account-cleanup-reservation`), (`dec:graphql:rules-closing`). `ParsedExecutable` holds an `Rc` anchor, so it is neither `Send` nor `Sync` (`dec:sdlserde:source-identity`).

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
pub(crate) enum SourceStorage<'src> {
    Borrowed { bytes: &'src [u8], anchor: SourceId },
    Copied { source: crate::sdl_resources::ParserCopiedSource },
    Custody { bytes: Vec<u8>, anchor: SourceId },
}
pub(crate) struct Segmented<T> { segments: Vec<Vec<T>>, len: u64 }
// Every record, occurrence, span and edge has one logical 256-byte slot.
// Every production frame has one logical 128-byte slot; inline record fields share their slot.
// Each separate sequence begins at zero, then has capacities 4, 8, 16, ... slots.
pub(crate) struct ExecutableDocument {
    definitions: Segmented<Definition>,
    selections: Segmented<Selection>,
    values: Segmented<Value>,
    type_refs: Segmented<TypeRef>,
}
// The syntax-owner header has one separate logical 256-byte reservation.
pub struct ParsedExecutable<'src> {
    source: SourceStorage<'src>,
    document: ExecutableDocument,
}
impl<'src> std::fmt::Debug for ParsedExecutable<'src> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedExecutable").finish_non_exhaustive()
    }
}
impl<'src> Drop for ParsedExecutable<'src> { fn drop(&mut self); }
impl<'src> ParsedExecutable<'src> {
    pub fn source(&self) -> &[u8];
    pub fn definitions(&self) -> DefinitionIter<'_>;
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

**Definition (Obligation holder)** · `def:graphql:parser-obligation-holder` A holder exists only for an acquired external or semantic close obligation. It stores one 128-logical-byte slot per obligation, grows from empty to `max(length + 1, 2 * capacity)`, and charges each whole replacement plus one move over occupied slots. It reserves both possible record scans before acquisition; a temporary holder scans once in reverse acquisition order after the last productive action, and a successful returned holder also scans once in forward order after its productive joins, returning unused second-scan credit on failure (`dec:graphql:rules-closing-holder`), (`dec:execution:account-retained-holder`).

**Caveat (Private representation)** · `cav:graphql:parser-private-shape` The crate-visible records and their 256-logical-byte slots, 128-logical-byte production-frame slots and separate child sequences are the logical storage roles supplied by (`dec:graphql:rules-storage`); a slot does not constrain a Rust variant's physical size. The copied source uses the SDL source module's `ParserCopiedSource` binding, which carries no lane-handle loan solely for plain source disposal (`dec:sdlserde:resource-binding`), (`dec:sdlserde:source-identity`). `Segmented<T>` supplies physical backing for capacities zero, four, eight and subsequent doubling. At growth, charge the full new logical capacity and one logical copy run over occupied slots, independent of physical layout (`dec:graphql:rules-storage`). The shared iterative readers emit typed production events, decoded leaves and source spans into this parser's target and return completed `TypeRefId` or `ValueId`; they do not build a second syntax tree (`dec:sdlserde:shared-reader-output`), (`alg:graphql:rules-parse`).

**Definition (Known consumers)** · `def:graphql:parser-consumers` Whole-document validation in `pn-graphql-cbor` consumes definition, selection, value and type records with their spans; native exchange and faithful-answer checking consume the completed parsing result through later rules stages. Source coordinates also support located diagnostics. The parser supplies no direct resolver, response writer, checked-view or authorization interface (`sig:graphql:rules-operations`), (`dec:graphql:rules-recorded`), (`def:graphql:rules-errors`).

## Boundary and implementation · `sec:graphql:parser-recipe`

**Decision (Language boundary)** · `dec:graphql:parser-language` Parse operation shorthand, explicit query, mutation and subscription definitions, named fragments, spreads, inline fragments, aliases, arguments, directives, variable definitions, default constants, nested lists and objects. Keep subscription as syntax and leave its unsupported-capability result to preparation. Keep every definition and duplicate occurrence for validation, including unused fragments and statically skipped selections. No field or variable count becomes a hidden parser ceiling (`dec:graphql:rules-language`), (`def:graphql:rules-document`), (`dec:graphql:rules-whole-document`).

**Procedure (Lexer and production frames)** · `alg:graphql:parser-frames` In `packages/graphql-cbor/src/rules/parser.rs`, obtain `pn-sdl-serde`'s October 2021 lexer from the retained source and a session built through the rules-owned common-account binding in `packages/graphql-cbor/src/sdl_resources.rs`; that session borrows the caller's selected `&Lane<'_>` through `Session::new(AccountResources::new(lane), requirements)` with every role `Plain` (`def:sdlserde:session`), (`listing:sdlserde:guide-account-receiver`). Unresolved: qualification of the common-account production binding and a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`). Drive a vector of explicit production frames, each holding production kind, next expected token, opening span, destination coordinate and next child cursor, through the ordered steps of (`tab:graphql:rules-grammar-steps`); the same vector holds the frames of delegated productions (`def:graphql:rules-grammar-transitions`). The single token-demand gate spans root, nested productions and delegated readers: it calls `peek_token` once at first grammar demand for an unconsumed occurrence, holds that descriptor across dispatch, optional and delimiter tests and frame returns, and calls `next_token` once only when committing to consume a non-End token; it clears the descriptor then and does not prefetch. End is peeked once and held, a shared reader returns its following delimiter with the descriptor still held, and a failed grammar test makes no further token demand. Each consumed token has one recognition and one repeated-use boundary, with at most one recognized unconsumed occurrence (`dec:graphql:rules-logical-sequences`), (`dec:sdlserde:token-occurrences`). For a type reference or constant, take one child-opening transition, which installs the delegated root's frame, then pass a parser-owned target to the shared iterative reader; it records ordered events, decoded leaves and spans into flat `TypeRef` or `Value` records and yields a coordinate only after completion, leaving the following delimiter to this parser. Parse variable-definition directive arguments as constants, and variable-bearing values with local frames and the same lexical leaf primitives. Require a nonempty document, nonempty selection sets and nonempty parenthesized argument and variable-definition lists; check the held End after a complete definition sequence. A type-system prefix at document position yields `NonExecutableDefinition` without constructing an SDL definition (`dec:sdlserde:shared-reader-output`), (`alg:graphql:rules-parse`), (`dec:graphql:rules-lexer`), (`def:sdlserde:lexical-handoff`).

**Algorithm (Production target mapping)** · `alg:graphql:parser-production-target` In `packages/graphql-cbor/src/rules/parser.rs`, implement `pn_sdl_serde::lexical::ProductionTarget<'src, R>` for the common-account binding `R`, with `TypeOutput = TypeRefId` and `ConstOutput = ValueId`. Pass the current target to `parse_type_reference` or `parse_constant` with cursor and shared session in the declared order. The parser's child-opening transition has already installed the delegated root's frame on the parser's frame stack, so `begin` opens the root production in that frame. For each nested type-reference, value or object-field record that the reader opens, `accept` admits frame growth and then installs one further frame there. At a decoded leaf it admits each page before copying into it. The matching `End` admits the growth of the record's table or containing list and appends the completed record, then admits the growth of a coordinate list that receives it and appends its coordinate in event order, and pops the frame. `finish_type` or `finish_constant` returns the root coordinate only when the production completes. These insertions add no node action, and the reader's completion adds no grammar transition (`def:graphql:rules-grammar-transitions`). Preserve source spans, numeric lexemes and decoded string leaves without an intermediate SDL tree. On failure after `begin`, the reader calls `abort` once, disposes plain incomplete frames as included work and retains the first cause (`sig:sdlserde:guide-production-target`), (`dec:sdlserde:shared-reader-output`), (`dec:execution:account-cleanup-reservation`).

**Table (Target records)** · `tab:graphql:parser-production-target` The target emits these parser records when the corresponding typed production completes (`alg:graphql:parser-production-target`).

|Shared production|Completed parser record|Preserved evidence|
|-----------------|-----------------------|------------------|
|Named or list type reference, with non-null wrapper|`TypeRef::Named` or `TypeRef::List`|Name and wrapper span; ordered child coordinate.|
|Integer, float, string, Boolean, null or enum constant|Corresponding leaf `Value`|Exact numeric lexeme or decoded string and original leaf span.|
|Constant list or object|`Value::List` or `Value::Object`|Ordered item or member occurrences, including duplicate member names and enclosing span.|

**Procedure (Store construction)** · `alg:graphql:parser-store` In `packages/graphql-cbor/src/rules/ast.rs`, append every occurrence in source order; preserve duplicate names and object fields, exact numeric lexemes, decoded String meaning and typed coordinate edges (`dec:graphql:rules-storage`). Borrowed intake keeps an immutable byte loan. Copied intake calls SDL `OwnedSource::copy_in` once; its copy and 1,024-octet source pages belong to SDL, with no second parser copy (`dec:sdlserde:storage`). Custody admits one structural node, 20 W, through `Lane::admit_custody` before transfer, preserves content extent as evidence, requests no allocation for the caller's buffer and returns that complete buffer on failure (`dec:graphql:rules-source-custody`), (`dec:execution:account-reservation-custody`), (`tab:execution:account-primitive-charges`). SDL issues one source anchor at intake, charging a 20 W node and 20 W for its 128-logical-byte capacity. The borrowed and copied routes call `Source::borrowed` on the caller's bytes first, and the copied route then calls `copy_in` on that handle; the custody route calls `Source::borrowed` over the retained buffer only after its custody admission. Reborrowing or copying within an intake preserves identity, so no route issues a second anchor (`dec:sdlserde:source-identity`), (`listing:sdlserde:guide-lexical-signatures`). Store a 256-logical-byte header and each record or entry in a 256-logical-byte slot; frames occupy 128-logical-byte slots. Each separate list or table starts empty, admits four slots before first insertion and doubles before insertion beyond capacity. Its growth admits 20 W per logical 1,024-octet block of new capacity, then one 20 W per-block move over the occupied slots; cumulative request quantities keep both generations without refund, and old physical backing uses included disposal with no release debit (`dec:graphql:rules-storage`), (`dec:execution:account-logical-quantities`), (`dec:execution:account-cleanup-reservation`). Every nonempty decoded String leaf, including one whose text the shared decoder lends unchanged from the source, is copied into parser-owned 1,024-octet pages while the decoder's storage is still alive; an empty string has no page and no copy (`dec:graphql:rules-storage`). Checked spans and offsets precede indexing. Success is published only after End and completed frames (`dec:graphql:rules-lexer`). A deterministic RequestLayout or IncompatibleBacking refusal remains operational before physical allocation; host memory supply has no returned failure contract (`dec:execution:account-host-allocation`).

**Procedure (Flat disposal)** · `alg:graphql:parser-disposal` Store child edges as coordinates in flat buffers and use explicit frames for walkers, including `Drop` (`dec:graphql:rules-storage`). Plain syntax, source anchors, decoded text and their replaced reservations are disposed without a separately charged closing action; their ordinary disposal was included in creation (`dec:execution:account-cleanup-reservation`), (`dec:graphql:rules-closing`). If a route actually acquires an external or semantic obligation, reserve its real closing trace before acquisition. The temporary holder scans once in reverse acquisition order after the last productive action; a successful returned holder also scans once in forward order after its productive joins, with a record scan costing 20 W. A failure returns the unused second-scan credit; a failed real close retains its obligation and separate cause (`dec:graphql:rules-closing-holder`), (`dec:execution:account-closing-transitions`). Cancellation is checked at the next prescribed admitted transition; no resolver is called (`def:execution:account-action-ending`), (`sig:graphql:rules-operations`).

## Accounting and failure order · `sec:graphql:parser-accounting`

**Definition (Parser name lookup)** · `def:graphql:parser-name-lookup` At a definition Name, search `query`, `mutation`, `subscription` and `fragment` in that order; only after all four miss, make a second search of the SDL type-system prefixes in their prescribed top-level order. At a fragment type condition, search the single candidate `on`. At a fragment definition's name, search the same candidate and refuse a match. After a spread token followed by a Name, search it once to tell an inline type condition from a fragment spread, with no second search for the selected branch. At a Name in a variable-bearing value, search `true`, `false` and `null` in that order before accepting an enum value; a shared constant reader keeps its own keyword search. A search ends at its first match; a search that misses every candidate admits one further 20 W terminal candidate check before the next search or grammar alternative, so the first search's terminal check at a definition precedes the second search. Each candidate costs 20 W, then a length comparison costs 20 W per block of the larger normalized octet magnitude of the two UTF-8 lengths; unequal lengths stop there. Equal zero lengths need no byte run; otherwise compare text from the key origin at 20 W per 1,024-octet block through mismatch or completion. The charged prefix is independent of a physical branch table or cache (`dec:graphql:rules-logical-sequences`), (`def:graphql:rules-lookup-operands`), (`dec:execution:account-logical-lookup`).

**Algorithm (Primitive sequence)** · `alg:graphql:parser-charges` Published W amounts are exact account charges, not measurements or promises of physical work (`prin:execution:make-accounting-fair-and-predictable`). Parsing is serial in definition and child-occurrence order; it declares no fork. The caller supplies its selected lane, which records charges without changing the prescribed sequence (`dec:graphql:rules-logical-sequences`), (`dec:execution:account-shared-borrow`). At first demand the gate peeks one token occurrence; each consumed non-End occurrence has one repeated-use boundary, while End is held after its one peek. SDL charges a first recognition in this order: 20 W for its node, 10 W per block of a nonempty ignored prefix, 40 W per block to validate the complete raw span of a token other than End, and 20 W for the descriptor capacity. End has no validation run, so its recognition without an ignored prefix costs 40 W. Each repeated use with a small starting offset costs 100 W, and the parser adds no second charge (`dec:sdlserde:token-occurrences`). An explicitly requested empty data run uses one block and an absent run none (`def:execution:account-primitive-blocks`). Every grammar transition is one step of (`tab:graphql:rules-grammar-steps`) and admits one 20 W structural node before that step's token demand or test, so a step whose test fails keeps its charge; an absent optional element takes one transition, and the initial document frame opens without one (`def:graphql:rules-grammar-transitions`). A separately requested source scan costs 10 W per 1,024-octet block, comparison and copy 20 W per block, and validation or encoding 40 W per block (`dec:graphql:rules-account`), (`tab:execution:account-primitive-charges`). A parser-owned header costs 20 W for its 256-logical-byte capacity, admitted after source intake and before the initial document frame's capacity and the first transition. Each sequence first insertion admits its four-slot capacity: 20 W for a 256-byte record or entry sequence and 20 W for a 128-byte frame sequence. Growth from four to eight records admits 40 W for the 2,048-byte replacement and 20 W for one 1,024-byte copy run over four occupied records, totalling 60 W; growth from four to eight frames admits 20 W for the 1,024-byte replacement and 20 W for one 512-byte occupied run, totalling 40 W (`dec:graphql:rules-storage`). Each decoded-text page is 1,024 octets and costs 20 W, and the copy into it costs 20 W per 1,024-octet block from the decoded origin; SDL charges the decoding itself separately. Cumulative request quantities keep both generations without refund, while old physical backing uses included disposal without a release charge (`dec:graphql:rules-storage`), (`dec:execution:account-logical-quantities`), (`dec:execution:account-cleanup-reservation`). Within one grammar transition, after its node and any token demand, admit the contextual-name search before selecting its branch, frame capacity before installing the frame and changing depth, record or entry capacity before insertion, and each decoded page before its copy block. A completion admits its record's growth and appends the record, then admits the growth of a coordinate list that receives it and appends the coordinate, then pops the frame; these insertions add no node action (`alg:execution:account-before-action`), (`def:graphql:rules-grammar-transitions`), (`dec:graphql:rules-storage`). Each header, sequence and page capacity is one `Lane::reserve_resource` action of kind `ReservationKind::Resident`, with its full logical capacity in the allocation-request dimension and a zero closing quote; its permit starts before acquisition, and the pending reservation records the acquired backing or a returned deterministic refusal (`dec:execution:account-reservation-custody`), (`listing:execution:account-capability-types`). A coordinate equality trace checks owner at 20 W, kind at 20 W, then local slot at 20 W per block of the larger normalized slot magnitude, stopping at first difference; name candidates follow (`def:graphql:parser-name-lookup`) and (`def:graphql:rules-lookup-operands`). A real closing holder, when an obligation exists, charges its 128-byte slot capacity, one whole occupied-run move at growth, and two reserved 20 W scans per record, returning unused credit on failure (`dec:graphql:rules-closing-holder`). Each complete action charge commits at admission; a refused admission debits zero. Arithmetic and bookkeeping are included, and plain disposal has no separate debit (`dec:execution:account-admission-spend`), (`dec:execution:account-cleanup-reservation`). Admissions use `parse-executable.POINT` under the support contract (`listing:graphql:parser-support`). Syntax depth follows (`def:graphql:rules-depth`), with each child adding one level and cursors adding none; a depth guard taken on entry is released on every exit, including failure. Each action has the finite bound of (`dec:graphql:rules-account`): its checked source extent, the fields of one coordinate, the retained entries of one table, or one record with its immediate children (`tab:execution:account-finite-families`).

**Argument (Closing before ownership)** · `arg:graphql:parser-closing` Plain source, syntax, frame, text and replaced-reservation disposal is included in the action that creates each object; it requires no closing lease, release quote or separate debit (`dec:execution:account-cleanup-reservation`), (`dec:graphql:rules-closing`). A route that actually acquires an external or semantic obligation reserves its real closing trace before acquisition, and a failed real close retains the obligation and its distinct cause (`dec:graphql:rules-closing-holder`), (`dec:execution:account-closing-transitions`). A refused admission under a bounded allowance starts no corresponding productive action and latches exhaustion in that account; other allowances are unaffected, while already admitted closing and the exhaustion outcome remain (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`). Deterministic RequestLayout, IncompatibleBacking and ActionEnded remain distinct from exhaustion and grammar refusal (`dec:execution:account-host-allocation`), (`def:execution:account-action-ending`). Borrowing and copying leave caller bytes intact; failed custody returns the complete original input (`dec:graphql:rules-source-custody`).

**Definition (Custody accounting measure)** · `def:graphql:parser-custody-accounting` Custody admits one 20 W structural node before transfer and requests zero allocation capacity for the caller's existing buffer. Its logical content extent is source evidence, not a retained resident-capacity debit or a closing quote. A refused admission acquires nothing. Equal content and equal initial account state have the same custody charge and syntax regardless of spare buffer capacity or allocator history (`dec:graphql:rules-source-custody`), (`tab:execution:account-primitive-charges`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

## Controls and verification · `sec:graphql:parser-controls`

**Verification (Trace obligations)** · `verif:graphql:parser-trace` Compare equal source content with different caller capacities, allocation histories, source-anchor histories and physical token-cache states at equal initial account state: token trace, charges, first refusal and syntax agree, while separate intakes have distinct owners (`inv:execution:action-accounting-depends-only-on-the-accounted-question`), (`dec:sdlserde:source-identity`). Compute capacities and charges at occupancy zero, one, four and five for record and frame sequences, and at decoded-text lengths zero, one, 1,024 and 1,025; at the fifth insertion verify the single occupied-slot copy run, 60 W for records and 40 W for frames, with both generations retained in cumulative request quantities (`dec:graphql:rules-storage`). Contrast one SDL copied intake with custody without a second parser source copy (`dec:sdlserde:storage`). For shorthand, nested selection, shared readers, failed delimiter and End, record one first peek per demanded occurrence and one repeated-use boundary per consumed non-End occurrence; a failed test adds no demand of a held descriptor (`dec:graphql:rules-logical-sequences`), (`dec:sdlserde:token-occurrences`). Check finite bounds, a final non-progress source attempt if declared by the provider, ordinary iterative disposal and ActionEnded without a success token (`dec:graphql:rules-account`). A debug assertion needs a cited adopted invariant and broken control; outside-byte and cross-owner checks are ordinary returned checks (`rule:practice:assertion-labels`), (`dec:sdlserde:source-identity`).

**Table (Region trace)** · `tab:graphql:parser-trace` These rows locate the controls and their failure neighbours (`verif:graphql:parser-trace`).

|Region|Grounds and valid neighbour|Deliberate failure and evidence|
|------|---------------------------|-------------------------------|
|Lexer handoff in `parser.rs`|One shared October 2021 token cursor; valid comments, commas and block string|Malformed token and UTF-8 prefix return located lexical failure; no second preflight.|
|Production frames in `parser.rs`|Shorthand, named operation, fragment, directive and defaults retain spans|Empty selection, empty arguments, missing delimiter and SDL prefix refuse; no partial token.|
|Owner store in `ast.rs`|Duplicate names and object fields remain ordered occurrences|Wrong-owner coordinate and out-of-range span are rejected before indexing.|
|Source and disposal in `ast.rs`|Borrowed, copied and custody routes agree on spans and decisions; deep input disposes with explicit frames|One-short admission and ActionEnded retain the typed cause; custody records content extent across different spare capacities.|

**Verification (Minimal path to case)** · `verif:graphql:parser-cases` Add `packages/graphql-cbor/tests/graphql_parser.rs` with literal expected syntax and spans, independent of the parser under test. `pn_transport_test_fixtures::graphql::cases()` may hold reusable static vectors only after its accepted fixture contract supplies exact IDs and values. Owner-local `packages/graphql-cbor/src/test_support/graphql_parser.rs` under `test-support` supplies `Site`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` (`listing:graphql:parser-support`). `syntax_rows` walks crate-visible records with explicit frames, copying kind, depth and spans into owned rows; `inspect` checks owner, span, edge and order without repairing state. `SyntaxRow::same_syntax` uses charged owner and coordinate comparison through the selected session (`def:graphql:rules-lookup-operands`). One-short stops set a ceiling one unit below the requirement of the selected `parse-executable.POINT` admission and observe its refusal through `AccountProbe` on the selected account; the account seam supplies no allocation-fault plan (`sig:execution:account-recorder-interface`), (`dec:execution:account-external-sites`). Custody controls compare equal bytes with different spare capacities, then check equal charges and first refusal; both pre-transfer refusal and later grammar failure return the complete original buffer. Deterministic RequestLayout and IncompatibleBacking are distinct from an admitted adapter failure (`dec:execution:account-host-allocation`), (`def:testing:shared-events`); a control that forces either refusal through a whole parse waits for (`open:graphql:rules-request-refusal-control`).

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
pub fn syntax_rows(parsed: &ParsedExecutable<'_>) -> Vec<SyntaxRow>;
pub fn inspect(parsed: &ParsedExecutable<'_>) -> super::Inspection;
```

**Definition (Support meaning)** · `def:graphql:parser-support` `site` returns the site for one of `POINTS` under `OWNER` and `OPERATION` and refuses another point as `SetupFailureKind::InvalidPlan`. `syntax_rows` lists definitions, variable definitions, directives and selections with each argument, value and type reference after its holder, in source order; `depth` follows (`def:graphql:rules-depth`) from one at a definition, and name, alias and decoded text appear only where their record supplies them. The walk uses explicit frames; host memory supply has no returned setup class (`inv:execution:deployment-remains-supplied-by-the-consumer`). `inspect` reports complete coverage after checking coordinate source and kind, span bounds and definition order; findings cite (`dec:graphql:rules-storage`) or (`dec:graphql:rules-source`) (`def:testing:shared-inspection`).

**Table (Path to case)** · `tab:graphql:parser-cases` Each expected result is literal test data to be supplied by the test owner, not a claim that the fixture crate already contains it (`verif:graphql:parser-cases`).

|Case and path|Input and expected result|Fault and evidence boundary|
|-------------|-------------------------|---------------------------|
|`shorthand_and_fragments`, `tests/graphql_parser.rs`|Literal `{ a ...F } fragment F on T { b }`; a shorthand operation at `[0,10)` then a fragment at `[11,32)`, in source order, with independent name and selection spans|No fault; source and occurrence order.|
|`variable_defaults`, `tests/graphql_parser.rs`|Literal `query Q($v: [Int!] = [1, {a: "s"}] @c) { f(x: $v, y: {z: [$v]}) @d }`; one named operation, one variable with its list type, constant default and constant directive, and a field whose arguments retain both variable references and the object and list values|No fault; constant reader and local variable grammar share token stream.|
|`empty_and_bad`, `tests/graphql_parser.rs`|Literals `{}` (`Grammar` at `[1,2)`, `Selection`), `{ f() }` (`Grammar` at `[4,5)`, `NonemptyArguments`), `query Q() { a }` (`Grammar` at `[8,9)`, `NonemptyVariableDefinitions`), `type T { a: Int }` (`NonExecutableDefinition` at `[0,4)`) and `{ a(b: 1.) }` (`Lexical` with the shared lexer's invalid-number code and span); no document|Refusal after a completed prefix; `parse_copied` leaves caller bytes unchanged, and incomplete plain syntax disposes iteratively (`dec:graphql:rules-closing`).|
|`deep_and_stopped`, `tests/graphql_parser.rs`|Generated deep literal with independent expected depth and span positions|One-short `frame-push` and `record-reserve`; no recursive drop. A forced RequestLayout or IncompatibleBacking refusal joins this case only with the input of (`open:graphql:rules-request-refusal-control`).|
|`logical_storage`, `tests/graphql_parser.rs`|For one 256-byte record sequence, occupancy 0, 1, 4 and 5 has capacities 0, 1,024, 1,024 and 2,048 logical bytes, with incremental growth charges 0, 20, 0 and 60 W at those occupancies; for one 128-byte frame sequence, capacities are 0, 512, 512 and 1,024 with incremental growth charges 0, 20, 0 and 40 W. Decoded text of 0, 1, 1,024 and 1,025 octets has capacities 0, 1,024, 1,024 and 2,048, with incremental page charges 0, 20, 0 and 20 W at the new page; copying the whole text of each extent into its pages costs 0, 20, 20 and 40 W.|At fifth insertion, the replacement charge and one occupied-run move are admitted before insertion; both generations remain in cumulative request quantities, without an ordinary release debit. The second decoded page is acquired before its copy block (`dec:graphql:rules-storage`).|
|`held_token_gate`, `tests/graphql_parser.rs`|Literal `{x}` demands four occurrences: `{`, `x`, `}` and End. It peeks each once, consumes the three non-End tokens once each with `next_token`, and holds End without consuming it: four first recognition nodes and descriptor acquisitions at 40 W per occurrence, plus three repeated-use boundaries at 100 W each: 460 W for those actions. With the 40 W source anchor and three raw-span validations at 40 W each, SDL's actions cost 620 W. Fourteen grammar transitions cost 280 W, the header 20 W, the four-frame capacity 20 W, and the first capacities of the definition table, the selection table and the operation's selection list 60 W, so the parser's own actions cost 380 W and `parse_borrowed` charges 1,000 W in total (`ex:graphql:rules-shorthand-transitions`).|A failed delimiter and a shared-reader return add no peek of an already held descriptor; a physical token-cache change does not change this trace (`dec:graphql:rules-logical-sequences`).|
|`definition_name_search`, `tests/graphql_parser.rs`|At a definition, the search actions for the Name `query` cost 60 W, for `fragment` 200 W, for `type` 320 W and for the unknown name `foo` 560 W, apart from token actions and grammar transitions.|`query` and `fragment` match in the first search. `type` matches in the second, and `foo` misses both; each missed search includes its 20 W terminal candidate check (`def:graphql:parser-name-lookup`).|
|`plain_result`, `tests/graphql_parser.rs`|A plain parsed result needs no owned-closing capability.|No fault; a lane from `LaneAccount::root` returns the completed syntax (`dec:graphql:rules-closing`).|
|`custody_and_return`, `tests/graphql_parser.rs`|Caller-owned bytes with equal content and different spare capacities; successful syntax has identical spans, source content extent and charges at equal initial account state, and malformed syntax returns the exact original buffer|Refuse `source-custody` before transfer, then fail after admitted bookkeeping; verify unchanged length, capacity, bytes, original ownership and spent admitted work, with ordinary disposal included (`dec:graphql:rules-source-custody`).|
|`ended_action`, `tests/graphql_parser.rs`|A declared finite action's final non-progress attempt yields ActionEnded with no completed syntax|Verify the first cause. Plain syntax needs no close lease (`def:execution:account-action-ending`), (`dec:graphql:rules-closing`).|
|`cancel_and_model_end`, `tests/graphql_parser.rs`|Use a lane that is stopped before the parse: once by cancellation recorded through `Lane::fail`, and separately by a finite action that has ended|Return the distinct operational cause without a completed token or later productive action under the stopped account (`dec:execution:account-started-failure`), (`def:execution:account-action-ending`).|

**Verification (Required commands)** · `verif:graphql:parser-commands` Once code and prerequisites exist, from the repository root select `cargo metadata --locked --offline --format-version=1`, `cargo metadata --manifest-path packages/graphql-cbor/Cargo.toml --no-default-features --locked --offline --format-version=1`, the same command with `--features engine`, and `python3 -B ci/discipline.py` in the current entry's isolated environment with its required resolution outputs. Select `cargo build --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features`, `cargo clippy --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --no-deps -- -D warnings`, the same Clippy selection with `--features test-support`, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --test graphql_parser --offline --locked --profile gate`, and the corresponding engine-feature build, Clippy and parser test with `--features engine,test-support` for the test; run `cargo +nightly fmt --all -- --check`, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --test graphql_parser --offline --locked --release`, the package-wide Rules/records selections of (`tab:testing:cargo-new`), whole-tree label check, changed-Markdown format check and diff whitespace check on the combined change. Gate and release selections must use the qualified toolchain and admitted feature graph; the accepted measured-entry and tools guides own later command replacement. A detached syntax-provider witness is required for the SDL owner, not established by this parser's account recorder. These are future implementation checks, and none of these code gates is claimed to have run (`rule:practice:documentation-verification`), (`verif:graphql:rules-resource-controls`), (`verif:sdlserde:resource-controls`).

## Integration requests · `sec:graphql:parser-integration`

**Requirement (Package integrator)** · `req:graphql:parser-package-integration` In `packages/graphql-cbor/src/lib.rs`, declare and export `pub mod rules` without an `engine` feature gate, and declare `pub mod ast; pub mod parser;` from its `rules` module root; add `packages/graphql-cbor/src/rules/mod.rs` only as the shared module root owned by the package integrator. In `packages/graphql-cbor/Cargo.toml`, add the `pn-sdl-serde` dependency and `pn-cbor-serde` with `default-features = false` and its `serde` feature, which exposes `pn_cbor_serde::account` for the common binding (`dec:execution:account-concrete-interface`), unless the SDL model and lexer change has already supplied those edges and the crate-visible `sdl_resources` module; keep the new parser independent of the legacy upstream parser and engine features. If no earlier accepted change has created it, add a non-default `test-support` feature forwarding `pn-cbor-serde/test-support`, declare `#[cfg(feature = "test-support")] pub mod test_support;` in `src/lib.rs`, and create `src/test_support/mod.rs` as the package's support root holding the shared shapes of (`def:testing:shared-events`) and (`def:testing:shared-inspection`); then declare `pub mod graphql_parser;` in that root. The existing `lexical`, `parse`, `select`, `graph`, `count` and `check_default` facade remains a separately owned migration concern: this parser edits none of `src/lexical.rs`, `src/graph.rs` or `src/expansion.rs` and re-exports no upstream AST types. The legacy API and upstream dependency migration owns replacement or retirement of the `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs` after the shared lexer and owned parser exist (`dec:graphql:rules-home`), (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-lexical-migration`).

**Requirement (Root integrator)** · `req:graphql:parser-root-integration` Add the accepted `pn-sdl-serde` and account feature edges needed by `pn-graphql-cbor` to root `Cargo.toml` and `Cargo.lock`, and join the GraphQL package's selected feature graphs to the operative verification entry. If the already accepted package introductions have supplied those exact edges, make no duplicate edit. While `ci/check.sh` remains the operative entry, append `docs/guides/graphql-parser.md` to the fixed operand roster of its `step markdown` command, and add the parser test and support Clippy selections of (`verif:graphql:parser-commands`) after its existing `pn-graphql-cbor` steps when the test exists. The root integrator owns lock regeneration and any `.linter/` owner or citation-permission edit required for new `rules` source; the parser guide introduces no new package or wire identifier (`dec:practice:code-home`), (`dec:graphql:rules-parser-delivery`).

**Requirement (Testing guide integrator)** · `req:graphql:parser-testing-integration` In the test-file index of `docs/testing.md`, add `packages/graphql-cbor/tests/graphql_parser.rs` with the cases in (`tab:graphql:parser-cases`) in the code commit that creates the test. The fixture maintainer adds rows to the existing `testing/fixtures/src/graphql.rs` home only if reusable literal vectors with fixed IDs are actually supplied; the package integrator wires the owner-local test support root. No empty fixture or support marker is required (`rule:testing:shared-file-owner`), (`alg:testing:shared-fixtures`), (`tab:graphql:parser-cases`).

**Requirement (Status and legacy owner)** · `req:graphql:parser-status-integration` The documentation integration owner records guide and code implementation separately in `docs/design/transport-design-status.md` under (`tab:transport:implementation-gaps`), with each commit's evidence, and records the deferred scenarios of (`cav:graphql:parser-backlog`) in that completion entry. The legacy API migration owner retires old re-exports and adapts uses of the old facade (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-lexical-migration`).

## Open conditions and verification · `sec:graphql:parser-open`

**Open Question (Remaining joins)** · `open:graphql:parser-contract-joins` Custody retains source content extent as evidence, source identity is issued by SDL Serde, and token occurrence charges follow its first-recognition and repeated-use trace (`dec:graphql:rules-source-custody`), (`dec:sdlserde:source-identity`), (`dec:sdlserde:token-occurrences`). Every productive port takes the selected `&Lane<'_>` (`dec:execution:account-shared-borrow`). Unresolved: qualification of the common-account production binding and a standalone provider. Settles with (`open:sdlserde:resource-reconciliation`). Unresolved: implementation qualification of owned promotion. Settles with (`open:execution:account-owned-promotion`). Unresolved: the admitted-action handle that alone issues an ActionEnded identity, which the ActionEnded controls of (`tab:graphql:parser-cases`) need. Settles with (`open:execution:account-speculative-capability`). Unresolved: an input to one of the three entries that reaches a deterministic request refusal, or the established fact that none exists, which the request-refusal control of (`verif:graphql:parser-cases`) needs. Settles with (`open:graphql:rules-request-refusal-control`). Unresolved: the five shared-reader failures that (`arg:graphql:parser-failure`) leaves without a parser outcome. Settles with (`open:graphql:rules-shared-reader-errors`). Unresolved: the supplementary-scalar and surrogate interpretation of October 2021 source text. Settles with (`open:sdlserde:unicode-contract`). Plain parsed syntax, copied source and custody of an ordinary buffer need no owned closing lease solely for memory disposal (`dec:graphql:rules-closing`), (`dec:sdlserde:resource-binding`).

**Caveat (Qualification and compatibility)** · `cav:graphql:parser-open-evidence` Account adapter qualification remains with (`open:execution:account-adapter-evidence`) and concrete primitive evidence with (`open:execution:account-guide-evidence`); an affected route waits for that evidence. This parser does not resolve historical runtime-type evidence, which follows (`dec:evidence:records-runtime`) with the unavailable cases of (`cav:evidence:records-runtime-limit`). Its no-feature-gate surface coexists with the existing facade until the legacy API migration owner assesses its retirement under (`dec:compatibility:migration-retirement`); the parser API inherits neither `Limits` nor the legacy default-document policy (`obs:graphql:rules-existing-parser`), (`dec:graphql:rules-lexical-migration`).

**Caveat (Deferred tests)** · `cav:graphql:parser-backlog` Generated executable documents with token-boundary mutations at production edges, checked against an independent grammar oracle and the shared token stream, could expose an unnamed adjacency error in (`alg:graphql:rules-parse`) and (`dec:graphql:rules-lexer`); focused syntax cases cover named adjacencies. A sweep of one-short admission ordinals through a medium document could expose an unnamed refusal that publishes partial syntax, contrary to (`dec:graphql:rules-closing`) and (`inv:execution:exhaustion-cannot-masquerade-as-completion`); focused controls cover frame, record and ActionEnded, and the control of a deterministic request refusal waits for (`open:graphql:rules-request-refusal-control`). The package owner takes either deferred scenario when a parser defect appears outside the named cases or the frame or storage schedule changes. Neither replaces a required case (`def:testing:deferred-test`), (`rule:testing:focused-floor`).

**Verification (Guide and code)** · `verif:graphql:parser-examination` Guide conformance checks the design argument, labels and consumed-provider joins under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`); its accepted commit and label belong in the status entry. Code conformance checks the implemented tree and actual commands, including source ownership, stops and deliberate invalid inputs. Guide acceptance establishes no code conformance (`crit:practice:finished-set`), (`dec:graphql:rules-parser-delivery`).
