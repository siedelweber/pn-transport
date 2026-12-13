# Executable GraphQL parser · `guide:graphql:parser`

**Abstract (Owned executable syntax)** · `abst:graphql:parser-guide` This guide specifies the `pn-graphql-cbor` executable parser change at input commit `eb441d267b2d21c3c3714518b5a44a129341c499`. The change delivers a flat, source-retaining syntax model and a parser for October 2021 executable documents; it does not validate a document against a schema, choose an operation or execute a field. The source tree at that commit still has the legacy upstream-parser facade, so the declarations below are requirements for a later implementation, not claims that they already compile. Implementation status belongs in (`tab:transport:implementation-gaps`), by code commit (`dec:graphql:rules-parser-delivery`), (`def:practice:document-stages`).

## Interface contract · `sec:graphql:parser-interface`

**Decision (Contract status)** · `dec:graphql:parser-provider-status` The Rules design fixes the `ParsedExecutable` success token with private constructors (`def:graphql:rules-states`), the `parse(source, language, context)` operation (`sig:graphql:rules-operations`), immutable-borrow, accounted-copy and caller-owned custody intake (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`), the `LanguageEdition::October2021` selection (`dec:graphql:rules-language`), the operation, fragment, selection and value inventories (`def:graphql:rules-document`), (`def:graphql:rules-nodes`) and the failure categories (`def:graphql:rules-errors`). It leaves the Rust storage and primitive sequences to this guide (`dec:graphql:rules-parser-delivery`). The declarations in this section render those contracts and are frozen with this guide; a signature with an unresolved parameter type is frozen in its name, parameter roles and order, and result class. The Accounting design fixes `pn_cbor_serde::account::{Context, ClosingLease, Stop, OperationFailure, FailureClass, Count}` and a shared `&Context` productive receiver, which this guide consumes without redeclaration (`dec:execution:account-concrete-interface`), (`dec:execution:account-shared-borrow`), (`listing:execution:account-capability-types`), (`listing:execution:account-error-types`). [Shared testing support](../testing.md) and [tools](testing-tools.md) supply observation vocabulary without becoming production resource providers. The accepted [SDL model and lexer guide](sdl-model-lexer.md) supplies the `pn-sdl-serde` lexical and failure spellings and the shared readers with their production-target protocol; its resource port still requires its own join (`listing:sdlserde:guide-lexical-signatures`), (`listing:sdlserde:guide-source-failure-signatures`), (`sig:sdlserde:guide-production-target`), (`listing:sdlserde:guide-production-target`), (`open:sdlserde:resource-reconciliation`).

**Signature (Public surface)** · `sig:graphql:parser-public` The module `pn_graphql_cbor::rules::parser`, with no feature gate, holds the entry routes; the syntax model is `pn_graphql_cbor::rules::ast`. `parse_borrowed` retains the caller's immutable byte loan. `parse_copied` makes an accounted owned copy before that loan ends. `parse_owned` takes custody of the caller's buffer and `OwnedParseFailure` returns that original complete buffer on failure. All three are frozen as listed, with parameters source, language and shared account in that order (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`); if the caller is to assign the parser's own source identity, each gains that parameter, under the join in (`alg:graphql:parser-store`). The language and lexical failure spellings follow the SDL guide's (`listing:sdlserde:guide-lexical-signatures`) and (`listing:sdlserde:guide-source-failure-signatures`), while the parser maps SDL spans to its own source span. An operational stop returns the account's borrowed `Stop`, because immediate account calls return that loan and an owned copy is a separate fallible observation (`sig:execution:account-error-interface`), (`arg:execution:account-stop-ownership`). A lexical failure carries the shared lexer's code unchanged, because both GraphQL parsers expose identical lexical errors for identical scanned prefixes (`def:sdlserde:lexical-handoff`). Every public type implements `Debug`, which the workspace's denied warnings and the crate's missing-Debug warning require and the account's public types provide (`rule:testing:lint-contract`), (`dec:execution:account-public-traits`). No result admits validation, selection or execution by itself (`def:graphql:rules-states`), (`dec:graphql:rules-closing`).

**Listing (Parser entry)** · `listing:graphql:parser-entry`

```rust
// pn_graphql_cbor::rules::parser
pub fn parse_borrowed<'src, 'account>(
    source: &'src [u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    account: &'account pn_cbor_serde::account::Context,
) -> Result<super::ast::ParsedExecutable<'src, 'account>, ParseFailure<'account>>;
pub fn parse_copied<'account>(
    source: &[u8],
    language: pn_sdl_serde::lexical::LanguageEdition,
    account: &'account pn_cbor_serde::account::Context,
) -> Result<super::ast::ParsedExecutable<'static, 'account>, ParseFailure<'account>>;
#[derive(Debug)]
pub enum ParseFailure<'account> {
    Lexical { span: super::ast::SourceSpan, code: pn_sdl_serde::error::SyntaxCode },
    Grammar { span: super::ast::SourceSpan, expected: Expected },
    NonExecutableDefinition { span: super::ast::SourceSpan },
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
    account: &'account pn_cbor_serde::account::Context,
) -> Result<super::ast::ParsedExecutable<'static, 'account>, OwnedParseFailure<'account>>;
#[derive(Debug)]
pub struct OwnedParseFailure<'account> {
    pub source: Vec<u8>,
    pub cause: ParseFailure<'account>,
}
```

**Argument (Failure and authority)** · `arg:graphql:parser-failure` Syntax and lexical failures are located source failures. Every operational cause, including exhaustion, host allocation and layout refusal, source or storage failure, cancellation and adapter violation, returns as the account's `Stop` with its original class, never as `Grammar`; `Ambiguous` belongs to document selection and does not arise in parsing (`def:transport:foundation-checked-outcomes`), (`dec:cbor:foundation-outcome-carriers`), (`sig:execution:account-error-interface`). A failed borrowed parse leaves caller ownership intact; a failed copying parse closes its partial copy and syntax store before return and retains nothing. A failed custody parse returns the original complete input, releases its unused input closing hold without settling it as a close, and closes incomplete syntax under its own reservation. Admitted bookkeeping remains spent. `SourceSpan` carries only a checked byte interval and source identity, so optional formatted line, column and excerpt work cannot replace a proved syntax result with a later reporting stop (`dec:graphql:rules-source`), (`dec:graphql:rules-source-custody`), (`def:graphql:rules-errors`), (`dec:graphql:rules-diagnostics`).

**Signature (Syntax ownership)** · `sig:graphql:parser-ast` The store is the design's `ExecutableDocument`, held privately inside `ParsedExecutable` with its source and closing lease, in the flat layout this guide is given (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-storage`). It uses owner-checked coordinates and occurrence records, and its fields are private so later validation cannot construct a success token or splice coordinates from another document. The record accessors are crate-visible to the rules validator; the public surface is the source bytes and the ordered definition census with spans, and each record carries its own spans inline. `SourceSpan` and `SourceId` are `pn-graphql-cbor`'s own span and source identity: a span is a checked half-open byte range into the retained bytes, and a source identity distinguishes buffers without naming content (`dec:graphql:rules-source`). Offsets are `u64`, wide enough for any resident source on a supported target, and convert to `usize` only where a resident slice is indexed. Each token's `pn-sdl-serde` span converts to a `SourceSpan` of the same bytes, as (`alg:graphql:parser-store`) specifies. `ParsedExecutable` is neither `Send` nor `Sync`, because the account's closing lease is neither (`dec:execution:account-capability-limits`); a sendable route waits on (`open:execution:account-sendable-capability`). The lease sits in an `Option` only so that `Drop` can move it into `ClosingLease::close`; it is `Some` from construction until drop. `Drop` walks flat storage, settles the prepaid release through the lease and closes it, without productive admission; a failed close is already retained in the account's closing slot (`def:graphql:rules-document`), (`def:graphql:rules-nodes`), (`dec:execution:account-cleanup-reservation`).

**Listing (Flat model)** · `listing:graphql:parser-ast`

```rust
// pn_graphql_cbor::rules::ast
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceSpan { pub source: SourceId, pub start: u64, pub end: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceId { private: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionId { owner: SourceId, slot: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionId { owner: SourceId, slot: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueId { owner: SourceId, slot: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRefId { owner: SourceId, slot: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationKind { Query, Mutation, Subscription }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionKind { Operation, Fragment }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionKind { Field, FragmentSpread, InlineFragment }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind { Variable, Int, Float, String, Boolean, Null, Enum, List, Object }
enum SourceStorage<'src> { Borrowed(&'src [u8]), Owned(Vec<u8>) }
pub(crate) struct Segmented<T> { segments: Vec<Vec<T>>, len: u64 }
pub(crate) struct ExecutableDocument {
    definitions: Segmented<Definition>,
    selections: Segmented<Selection>,
    values: Segmented<Value>,
    type_refs: Segmented<TypeRef>,
}
pub struct ParsedExecutable<'src, 'account> {
    source: SourceStorage<'src>,
    document: ExecutableDocument,
    close: Option<pn_cbor_serde::account::ClosingLease<'account>>,
}
impl<'src, 'account> ParsedExecutable<'src, 'account> {
    pub fn source(&self) -> &[u8];
    pub fn definitions(&self) -> DefinitionIter<'_>;
    pub(crate) fn definition(&self, id: DefinitionId) -> Option<&Definition>;
    pub(crate) fn selection(&self, id: SelectionId) -> Option<&Selection>;
    pub(crate) fn value(&self, id: ValueId) -> Option<&Value>;
    pub(crate) fn type_ref(&self, id: TypeRefId) -> Option<&TypeRef>;
}
pub struct DefinitionIter<'a> { document: &'a ExecutableDocument, next: u64 }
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

**Caveat (Private representation)** · `cav:graphql:parser-private-shape` The crate-visible record declarations above are frozen as the storage this guide is given, and the rules validator consumes them through the crate-visible accessors (`dec:graphql:rules-parser-delivery`), (`dec:graphql:rules-validation-delivery`). The shared readers `parse_type_reference` and `parse_constant` push ordered typed production events, decoded leaves and original spans into this parser's `ProductionTarget` implementation and return its `TypeOutput` or `ConstOutput`, which are `TypeRefId` and `ValueId`; `VariableDefinition::ty` and `default` hold those completed coordinates, never an intermediate SDL document (`dec:sdlserde:shared-reader-output`), (`listing:sdlserde:guide-production-target`), (`alg:graphql:rules-parse`). The existing `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs` implementation belong to the legacy API and upstream dependency migration (`dec:graphql:rules-lexical-migration`). The reader hand-off is no permission to add a second AST or a second constant grammar (`dec:graphql:rules-storage`).

**Definition (Known consumers)** · `def:graphql:parser-consumers` Whole-document validation in `pn-graphql-cbor` consumes definition, selection, value and type records with their spans; native exchange and faithful-answer checking consume the completed parsing result through later rules stages. Source coordinates also support located diagnostics. The parser supplies no direct resolver, response writer, checked-view or authorization interface (`sig:graphql:rules-operations`), (`dec:graphql:rules-recorded`), (`def:graphql:rules-errors`).

## Boundary and implementation · `sec:graphql:parser-recipe`

**Decision (Language boundary)** · `dec:graphql:parser-language` Parse operation shorthand, explicit query, mutation and subscription definitions, named fragments, spreads, inline fragments, aliases, arguments, directives, variable definitions, default constants, nested lists and objects. Keep subscription as syntax and leave its unsupported-capability result to preparation. Keep every definition and duplicate occurrence for validation, including unused fragments and statically skipped selections. No field or variable count becomes a hidden parser ceiling (`dec:graphql:rules-language`), (`def:graphql:rules-document`), (`dec:graphql:rules-whole-document`).

**Procedure (Lexer and production frames)** · `alg:graphql:parser-frames` In `packages/graphql-cbor/src/rules/parser.rs`, obtain `pn-sdl-serde`'s October 2021 lexer from the caller's source and a session built through the rules-owned common-account binding in `packages/graphql-cbor/src/sdl_resources.rs`, which the SDL model and lexer change delivers, so lexing forwards into the caller's `Context`. Unresolved: the common-account binding's session constructor and resource-port items. Settles with (`open:sdlserde:resource-reconciliation`). Then drive a vector of explicit production frames. Each frame stores production kind, next expected token, opening span, destination coordinate and next child cursor. Peek once and consume once: a cached token is not rescanned or recharged. For a type reference or constant, pass a parser-owned target to the shared iterative reader; the target consumes its ordered typed events, decoded leaves and source spans into flat `TypeRef` or `Value` records and yields a coordinate only after the whole production finishes. The reader leaves the following delimiter to this parser. Parse variable-definition directive arguments as constants too, so a variable reference in a default or in those arguments is a grammar failure. Parse variable-bearing values with local frames and the same lexical leaf primitives. Require a nonempty document, nonempty selection sets and nonempty parenthesized argument and variable-definition lists; consume End after a complete definition sequence. At document position, a type-system prefix yields `NonExecutableDefinition` without constructing an SDL definition (`dec:sdlserde:shared-reader-output`), (`alg:graphql:rules-parse`), (`dec:graphql:rules-lexer`), (`def:sdlserde:lexical-handoff`).

**Algorithm (Production target mapping)** · `alg:graphql:parser-production-target` The executable target belongs in `packages/graphql-cbor/src/rules/parser.rs` and implements `pn_sdl_serde::lexical::ProductionTarget<'src, R>` for the common-account binding `R` of (`alg:graphql:parser-frames`), with `TypeOutput = TypeRefId` and `ConstOutput = ValueId`. The parser passes it by mutable reference to `parse_type_reference` or `parse_constant`, whose parameters are the lexer cursor, the target and the shared session, in that order. It borrows only the current builder, which stays alive for the whole production, including any continuation, with no detached work; the reader lends the session to each target call. `begin` opens the root frame. `accept` admits record storage before recording each located event, accumulates child coordinates on explicit frames in event order and appends each completed record on its matching `End`. `finish_type` or `finish_constant` returns the root record's coordinate only after the whole production. Each event's original SDL span maps into a parser span over the same byte positions; exact numeric lexemes and decoded string leaves are retained, and no SDL document or intermediate constant tree is built. On a failure after `begin` the reader calls `abort` once, which releases private incomplete frames with prepaid authority and leaves the reader's first cause in place (`sig:sdlserde:guide-production-target`), (`listing:sdlserde:guide-production-target`), (`alg:sdlserde:guide-common-parser`), (`dec:sdlserde:shared-reader-output`), (`alg:graphql:rules-parse`).

**Table (Target records)** · `tab:graphql:parser-production-target` The target emits these parser records when the corresponding typed production completes (`alg:graphql:parser-production-target`).

|Shared production|Completed parser record|Preserved evidence|
|-----------------|-----------------------|------------------|
|Named or list type reference, with non-null wrapper|`TypeRef::Named` or `TypeRef::List`|Name and wrapper span; ordered child coordinate.|
|Integer, float, string, Boolean, null or enum constant|Corresponding leaf `Value`|Exact numeric lexeme or decoded string and original leaf span.|
|Constant list or object|`Value::List` or `Value::Object`|Ordered item or member occurrences, including duplicate member names and enclosing span.|

**Procedure (Store construction)** · `alg:graphql:parser-store` In `packages/graphql-cbor/src/rules/ast.rs`, append an occurrence before updating indexes; index insertion must never erase the earlier record. Store edges as typed coordinates checked against the current owner and record kind. Retain exact Int and Float lexemes, decoded String meaning with the raw span, duplicate object-field occurrences, variable references and source order. `parse_borrowed` retains the caller's immutable loan. `parse_copied` acquires the closing hold and admits storage reservation and copying before copying into a fallibly reserved buffer, then lexes that copy. `parse_owned` admits bookkeeping and a prepaid input closing hold before custody transfer, makes no fictitious allocation charge for the existing buffer, and never resizes, reallocates or rewrites it; the caller chooses this route explicitly. The retained bytes and every span refer to the same buffer for that intake (`dec:graphql:rules-source-custody`), (`dec:graphql:rules-source`). Give each parse result one `SourceId` that distinguishes its buffer and carry it in every coordinate and span. Unresolved: who assigns the parser's own `SourceId` and whether callers must supply it. Settles with (`dec:graphql:rules-source`). Convert each token's SDL span to a `SourceSpan` over the same bytes with `u64::try_from` on its offsets, whose failure on a target wider than 64 bits is a host resource failure latched through `Context::fail`, not a language refusal; the converted span carries this parse's `SourceId`, and the SDL source identity stays inside the lexer handoff (`dec:sdlserde:source-identity`). Grow every segment, edge list and decoded string with fallible reservation (`try_reserve`), so a host allocation or layout refusal becomes `OperationFailure::HostResourceFailure` latched through `Context::fail` instead of aborting. Check every half-open span against the resident source slice, but retain offsets as `u64` until a slice is actually indexed. Publish a success token only after End, with all frames settled and the closing lease moved into it (`dec:graphql:rules-storage`), (`dec:graphql:rules-lexer`).

**Procedure (Flat disposal)** · `alg:graphql:parser-disposal` Store nodes and occurrence lists in segmented non-recursive buffers, and make every child edge a coordinate rather than an owning `Box`. Explicit clone, equality and debug walkers use frames; ordinary drop walks flat buffers, then returns the closing reservation. On failed construction, unwind the completed prefix through the same close path. A panic during a host callback does not mint success and must leave the retained source and prepaid close path droppable. The parser invokes no resolver and has no async poll or cancellation scheduler; it observes cancellation at the next admitted transition (`dec:graphql:rules-storage`), (`dec:graphql:rules-closing`), (`dec:execution:iterative-accounted-walks`).

## Accounting and failure order · `sec:graphql:parser-accounting`

**Algorithm (Primitive sequence)** · `alg:graphql:parser-charges` The shared lexer admits source-byte inspection, UTF-8 validation and token scanning through its session, which forwards into the same account, so the parser never charges those again; a cached token is not recharged. For each parser transition, admit the comparison before choosing a production branch, the frame push before changing depth, and the storage reservation before growing a segment or decoded string. For each retained edge or index, admit the table operation and its backing growth before insertion. Each admission passes the static phase `parse-executable.POINT`, where POINT is `comparison`, `frame-push`, `record-reserve`, `string-decode`, `source-copy`, `source-custody` or `close`, so a phase names one site of the support module in (`listing:graphql:parser-support`). Custody admits bookkeeping and its input closing hold before transfer, but makes no allocation request for the already owned buffer; that hold is the closing quote for one host release of the buffer, a deallocation request with its metering charge, whatever the buffer's length, spare capacity or allocation history (`dec:graphql:rules-source-custody`), (`dec:execution:account-cleanup-reservation`). Admit exact arithmetic that widens lengths or counters before using the widened result. Optional newline indexing, excerpt generation and diagnostic formatting each request new reporting work. A syntax root is one logical level above the caller's semantic depth; each child syntax record adds one, while list cursors and indexes add storage but no extra syntax depth. The delegated type-reference and constant readers keep their published node-depth convention. Release depth guards on every return and failure (`dec:graphql:rules-account`), (`def:graphql:rules-depth`), (`tab:execution:account-primitive-charges`).

**Argument (Closing before ownership)** · `arg:graphql:parser-closing` Acquire the close reservation before an owned source, decoded string, frame or record is retained. A refused admission runs no corresponding primitive and leaves the first operational cause latched; already retained allocations close from prepaid work. A host allocation or layout failure remains distinct from exhaustion. Grammar failure is reported only when a token or production transition actually establishes it before an operational stop. Borrowing and copying callers still own their input; custody returns the original bytes on failure and releases the unused input hold while incomplete syntax closes separately. The closing hold is `Context::hold_close`, raised by `ClosingLease::enlarge` before growth and settled by `settle` and `close`, and admissions are `Context::admit` with the parser's phases, as the Accounting design fixes them (`dec:graphql:rules-source-custody`), (`listing:execution:account-capability-types`), (`dec:execution:account-cleanup-reservation`), (`dec:graphql:rules-closing`), (`rule:execution:distinct-exhaustion-error`).

**Caveat (Custody accounting measure)** · `cav:graphql:parser-custody-accounting` The custody decision requires a retained-capacity observation without a fictitious allocation charge. Neither it nor the observation definition gives a logical capacity to a buffer the library did not allocate, and that buffer's physical capacity reflects the caller's growth history and the allocator's rounding. Unresolved: the logical retained-capacity observation for caller-owned input. Settles with (`dec:graphql:rules-source-custody`) and (`def:execution:account-observations`). Observations are not refusal thresholds, so this join changes no admission or outcome, and the closing hold of (`alg:graphql:parser-charges`) does not depend on it (`def:execution:account-permit-state`), (`tab:execution:account-primitive-charges`).

## Controls and verification · `sec:graphql:parser-controls`

**Verification (Trace obligations)** · `verif:graphql:parser-trace` The implementation must connect each parser region to its grounds and an independently constructed neighbour. No debug assertion is prescribed here without a cited adopted invariant; bounds checks on outside bytes and cross-owner coordinates are ordinary returned checks. A future assertion must cite the adopted property it tests and have a deliberate broken control (`rule:practice:assertion-labels`), (`verif:graphql:rules-control-scope`).

**Table (Region trace)** · `tab:graphql:parser-trace` These rows locate the controls and their failure neighbours (`verif:graphql:parser-trace`).

|Region|Grounds and valid neighbour|Deliberate failure and evidence|
|------|---------------------------|-------------------------------|
|Lexer handoff in `parser.rs`|One shared October 2021 token cursor; valid comments, commas and block string|Malformed token and UTF-8 prefix return located lexical failure; no second preflight.|
|Production frames in `parser.rs`|Shorthand, named operation, fragment, directive and defaults retain spans|Empty selection, empty arguments, missing delimiter and SDL prefix refuse; no partial token.|
|Owner store in `ast.rs`|Duplicate names and object fields remain ordered occurrences|Wrong-owner coordinate and out-of-range span are rejected before indexing.|
|Source and disposal in `ast.rs`|Borrowed, copied and custody routes agree on spans and decisions; deep input drops on a small call stack|One-short admission and host allocation failure retain source and close reservations; one-short custody bookkeeping returns the original buffer; successful custody keeps its bytes immutable and closes from its prepaid hold.|

**Verification (Minimal path to case)** · `verif:graphql:parser-cases` Add `packages/graphql-cbor/tests/graphql_parser.rs` with literal expected syntax and spans, rather than comparing the parser with itself. `pn_transport_test_fixtures::graphql::cases()` may hold reusable static vectors only after its accepted fixture contract supplies the exact IDs and values. This change writes the package's owner-local `packages/graphql-cbor/src/test_support/graphql_parser.rs` under the non-default `test-support` feature, using the `Site`, `SetupFailure`, `Finding`, `Coverage` and `Inspection` shapes of the package's support root (`listing:graphql:parser-support`). Because the syntax records are crate-visible, an integration test compares literal selections, values and type references through `syntax_rows`, a pre-order walk with explicit frames that copies each record's kind, syntax depth and spans into owned rows with fallible reservation; it reads the store and never parses. `inspect` checks the store's owner, span, edge and order properties and reports them as findings, without repairing state. One-short stops use the codec's `AccountProbe` and `AllocationPlan` on the real account (`sig:execution:account-recorder-interface`), targeting an admission by its `parse-executable.POINT` phase (`alg:graphql:parser-charges`); the recorder observes that account rather than supplying a second meter. Custody controls compare input length and spare capacity variants, test a refusal before transfer and a grammar failure after transfer, and verify exact original bytes, input ownership, bookkeeping and closing state at each return (`dec:graphql:rules-source-custody`), (`def:testing:shared-events`), (`def:testing:shared-inspection`), (`cav:practice:mock-evidence`).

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxRow {
    pub depth: u64,
    pub kind: RowKind,
    pub span: SourceSpan,
    pub name: Option<SourceSpan>,
    pub alias: Option<SourceSpan>,
    pub decoded: Option<String>,
}
pub fn syntax_rows(parsed: &ParsedExecutable<'_, '_>) -> Result<Vec<SyntaxRow>, super::SetupFailure>;
pub fn inspect(parsed: &ParsedExecutable<'_, '_>) -> super::Inspection;
```

**Definition (Support meaning)** · `def:graphql:parser-support` `site` returns the site for one of `POINTS` under `OWNER` and `OPERATION` and refuses any other point as `SetupFailure::InvalidPlan`. `syntax_rows` lists each definition, then its variable definitions, directives and selections, with every argument, value and type reference after the record that holds it, in source order; `depth` is the syntax depth of (`def:graphql:rules-depth`) counted from 1 at a definition, `name` is the record's name span, `alias` only a field's alias, and `decoded` only a String value's decoded text. A failed row reservation returns `SetupFailure::HostResourceFailure`, never a shortened list. `inspect` reports `Coverage::Complete` only after checking that every coordinate names this document's source identity and an existing record of its kind, every span lies within the retained bytes with start no greater than end, and definitions appear in source order; each finding names (`dec:graphql:rules-storage`) or (`dec:graphql:rules-source`) as the property it checks (`def:testing:shared-inspection`), (`rule:testing:guide-contract`).

**Table (Path to case)** · `tab:graphql:parser-cases` Each expected result is literal test data to be supplied by the test owner, not a claim that the fixture crate already contains it (`verif:graphql:parser-cases`).

|Case and path|Input and expected result|Fault and evidence boundary|
|-------------|-------------------------|---------------------------|
|`shorthand_and_fragments`, `tests/graphql_parser.rs`|Literal `{ a ...F } fragment F on T { b }`; a shorthand operation at `[0,10)` then a fragment at `[11,32)`, in source order, with independent name and selection spans|No fault; source and occurrence order.|
|`variable_defaults`, `tests/graphql_parser.rs`|Literal `query Q($v: [Int!] = [1, {a: "s"}] @c) { f(x: $v, y: {z: [$v]}) @d }`; one named operation, one variable with its list type, constant default and constant directive, and a field whose arguments retain both variable references and the object and list values|No fault; constant reader and local variable grammar share token stream.|
|`empty_and_bad`, `tests/graphql_parser.rs`|Literals `{}` (`Grammar` at `[1,2)`, `Selection`), `{ f() }` (`Grammar` at `[4,5)`, `NonemptyArguments`), `query Q() { a }` (`Grammar` at `[8,9)`, `NonemptyVariableDefinitions`), `type T { a: Int }` (`NonExecutableDefinition` at `[0,4)`) and `{ a(b: 1.) }` (`Lexical` with the shared lexer's invalid-number code and span); no document|Refusal after a completed prefix; close and source ownership; through `parse_copied` nothing is retained and the caller's bytes are unchanged.|
|`deep_and_stopped`, `tests/graphql_parser.rs`|Generated deep literal with independent expected depth and span positions|One-short `frame-push` and `record-reserve`, plus returned allocation failure; no recursive drop.|
|`custody_and_return`, `tests/graphql_parser.rs`|Caller-owned bytes with equal content but different spare capacities; successful syntax has identical spans, and malformed syntax returns the exact original buffer|Refuse `source-custody` before transfer, then fail after admitted bookkeeping; verify unchanged length, capacity, bytes, original ownership, spent bookkeeping, released unused input hold and separately closed syntax (`dec:graphql:rules-source-custody`).|

**Verification (Required commands)** · `verif:graphql:parser-commands` Once code and prerequisites exist, from the repository root select `cargo metadata --locked --offline --format-version=1`, `cargo metadata --manifest-path packages/graphql-cbor/Cargo.toml --no-default-features --locked --offline --format-version=1`, the same command with `--features engine`, and `python3 -B ci/discipline.py` in the current entry's isolated environment with its required resolution outputs. Select `cargo build --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features`, `cargo clippy --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --no-deps -- -D warnings`, the same Clippy selection with `--features test-support`, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --test graphql_parser --offline --locked --profile gate`, and the corresponding engine-feature build, Clippy and parser test with `--features engine,test-support` for the test; run `cargo +nightly fmt --all -- --check`, `cargo +nightly test -p pn-graphql-cbor --no-default-features --features test-support --test graphql_parser --offline --locked --release`, the package-wide Rules/records selections of (`tab:testing:cargo-new`), whole-tree label check, changed-Markdown format check and diff whitespace check on the combined change. Gate and release selections must use the qualified toolchain and admitted feature graph; the accepted measured-entry and tools guides own later command replacement. A detached syntax-provider witness is required for the SDL owner, not established by this parser's account recorder. These are future implementation checks, and none of these code gates is claimed to have run (`rule:practice:documentation-verification`), (`verif:graphql:rules-resource-controls`), (`verif:sdlserde:resource-controls`).

## Integration requests · `sec:graphql:parser-integration`

**Requirement (Package integrator)** · `req:graphql:parser-package-integration` In `packages/graphql-cbor/src/lib.rs`, declare and export `pub mod rules` without an `engine` feature gate, and declare `pub mod ast; pub mod parser;` from its `rules` module root; add `packages/graphql-cbor/src/rules/mod.rs` only as the shared module root owned by the package integrator. In `packages/graphql-cbor/Cargo.toml`, add the `pn-sdl-serde` dependency and `pn-cbor-serde` with its `value` feature, which makes `pn_cbor_serde::account` available and is the feature its `test-support` already selects (`dec:execution:account-concrete-interface`), unless the SDL model and lexer change, which requests the same edges and the crate-visible `sdl_resources` module for its common-account binding, has already supplied them; keep the new parser independent of the legacy upstream parser and engine features. If no earlier accepted change has created it, add a non-default `test-support` feature forwarding `pn-cbor-serde/test-support`, declare `#[cfg(feature = "test-support")] pub mod test_support;` in `src/lib.rs`, and create `src/test_support/mod.rs` as the package's support root holding the shared shapes of (`def:testing:shared-events`) and (`def:testing:shared-inspection`); then declare `pub mod graphql_parser;` in that root. The existing `lexical`, `parse`, `select`, `graph`, `count` and `check_default` facade remains a separately owned migration concern: this change edits none of `src/lexical.rs`, `src/graph.rs` or `src/expansion.rs` and makes no new rules API re-export upstream AST types (`dec:graphql:rules-home`), (`dec:graphql:rules-parser-delivery`). The legacy API and upstream dependency migration replaces or retires the `src/lib.rs` call to `lexical::walk` and the old `src/lexical.rs` after the shared lexer and owned parser exist, with its consumer adaptation and notices (`dec:graphql:rules-lexical-migration`), (`dec:compatibility:migration-engine`), (`rule:practice:consumer-notice`).

**Requirement (Root integrator)** · `req:graphql:parser-root-integration` Add the accepted `pn-sdl-serde` and account feature edges needed by `pn-graphql-cbor` to root `Cargo.toml` and `Cargo.lock`, and join the GraphQL package's selected feature graphs to the operative verification entry. If the already accepted package introductions have supplied those exact edges, make no duplicate edit. While `ci/check.sh` remains the operative entry, append `docs/guides/graphql-parser.md` to the fixed operand roster of its `step markdown` command, and add the parser test and support Clippy selections of (`verif:graphql:parser-commands`) after its existing `pn-graphql-cbor` steps when the test exists. The root integrator owns lock regeneration and any `.linter/` owner or citation-permission edit required for new `rules` source; the parser guide introduces no new package or wire identifier (`dec:practice:code-home`), (`dec:graphql:rules-parser-delivery`).

**Requirement (Testing guide integrator)** · `req:graphql:parser-testing-integration` In the test-file index of `docs/testing.md`, add `packages/graphql-cbor/tests/graphql_parser.rs` with the cases in (`tab:graphql:parser-cases`) in the code commit that creates the test. The fixture maintainer adds rows to the existing `testing/fixtures/src/graphql.rs` home only if reusable literal vectors with fixed IDs are actually supplied; the package integrator wires the owner-local test support root. No empty fixture or support marker is required (`rule:testing:shared-file-owner`), (`alg:testing:shared-fixtures`), (`tab:graphql:parser-cases`).

**Requirement (Status and legacy owner)** · `req:graphql:parser-status-integration` The documentation integration owner records the accepted guide and later code separately in `docs/design/transport-design-status.md` under (`tab:transport:implementation-gaps`), with their respective commit IDs and evidence, and enters the deferred scenarios of (`cav:graphql:parser-backlog`) in that completion record or its linked backlog. The legacy API and upstream dependency migration owner, rather than this parser change, retires old re-exports and issues notices comparing names, refusals, bounds and charges against consumers pinned to the published legacy tree (`dec:graphql:rules-parser-delivery`), (`rule:practice:consumer-notice`).

## Open conditions and examination · `sec:graphql:parser-open`

**Open Question (Remaining joins)** · `open:graphql:parser-contract-joins` Custody intake is admitted as the third source route (`dec:graphql:rules-source-custody`), the account receiver is shared (`dec:execution:account-shared-borrow`), source, storage and cancellation use the account's failure classes while ambiguity stays with document selection (`dec:cbor:foundation-outcome-carriers`), and the shared readers push into this parser's production target (`sig:sdlserde:guide-production-target`). Unresolved: who assigns the parser's own `SourceId` and whether callers must supply it. Settles with (`dec:graphql:rules-source`). Unresolved: the common-account binding's session constructor and resource-port items. Settles with (`open:sdlserde:resource-reconciliation`). Unresolved: the logical retained-capacity observation for caller-owned input. Settles with (`dec:graphql:rules-source-custody`) and (`def:execution:account-observations`). Complete October 2021 lexical readiness and its affected vectors wait on (`open:sdlserde:unicode-contract`). None of these joins authorizes a substitute parser, source adapter or account (`assum:sdlserde:resource-handoff`), (`dec:graphql:rules-parser-delivery`).

**Caveat (Qualification and compatibility)** · `cav:graphql:parser-open-evidence` Account adapter qualification remains with (`open:execution:account-adapter-evidence`) and concrete primitive evidence with (`open:execution:account-guide-evidence`); the corresponding execution design owner decides when those routes can be advertised. This parser does not resolve historical runtime-type evidence in (`open:evidence:wire-runtime-checking-evidence`), whose checking design owner controls dependent answer findings. The parser's new no-feature-gate surface coexists with the existing facade until the legacy API migration owner completes consumer notice and adaptation; no new API silently inherits `Limits` or its default-document policy (`obs:graphql:rules-existing-parser`), (`rule:practice:consumer-notice`).

**Caveat (Deferred tests)** · `cav:graphql:parser-backlog` Two scenarios of the `pn-graphql-cbor` parser change are deferred in the risk-backed form. First, generated executable documents with token-boundary mutations (comments, commas, block strings and spreads at every production edge), compared against an independent grammar oracle and the shared lexer's token stream: they could reveal a frame transition that mis-parses only at an unnamed token adjacency, against (`alg:graphql:rules-parse`) and (`dec:graphql:rules-lexer`); present evidence is the four focused cases and the shared lexer's boundary vectors, which cover only named adjacencies. Second, a sweep of every one-short admission ordinal over a medium document instead of the two named sites: it could reveal a stop at an unnamed site that exposes a partial document or loses a close reservation, against (`dec:graphql:rules-closing`) and (`inv:execution:exhaustion-cannot-masquerade-as-completion`); present evidence is the named `frame-push` and `record-reserve` stops and the returned allocation failure. Both lie outside the focused floor because each production, refusal and stop path already has one selected case. Their trigger is a parser defect found outside the named cases or a change to the frame machine or store growth, and their owner is the `pn-graphql-cbor` package owner. They replace no required case in (`tab:graphql:parser-cases`) (`def:testing:deferred-test`), (`rule:testing:focused-floor`).

**Verification (Separate examinations)** · `verif:graphql:parser-examination` Independent guide examination checks the design argument, labels, proposals and consumed-provider joins under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`); its accepted commit and label belong in the status entry. Code examination later checks the implemented tree and actual commands, including source ownership, stops, close and deliberate invalid inputs. A guide acceptance is not code conformance or a consumer readiness notice (`crit:practice:finished-set`), (`dec:graphql:rules-parser-delivery`).
