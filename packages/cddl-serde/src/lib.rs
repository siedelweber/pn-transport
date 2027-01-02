//! CDDL syntax, parsing, printing, and reference resolution.
//!
//! This notation leaf owns draft syntax, its resolved view, checked schema
//! values, and their comment-preserving text pair. Assignment, evaluation,
//! and document construction belong to higher layers.
//! The grammar is checked in beside the parser at
//! `packages/cddl-serde/tests/corpus/rfc8610-abnf.txt` so it can be audited
//! against its specification without leaving the tree.
//!
//! The model exports `Cddl`, `GroupFragment`, `Type1`, `Type1Ref`, `TypeFragment`.
//! Its floating literal types are `Base`, `BinaryTarget`, `BinaryValue`, `ConversionFailure`, `ExactFloat`.
//! The `authored` module holds editable syntax and `operation` re-exports shared vocabulary.
//! All other root exports belong to the existing syntax and schema API.
//! In particular, `Comment` belongs to that API. The model uses `authored::Comment`.
//!
//! The parser and schema builder use the syntax tree exported as `syntax`.
//! The separate CDDL model pairs editable `authored` values with finished roots
//! (´[DESIGN-sig:cddl:finished-reading]´).
//! An author can edit every field of an authored model (´[DESIGN-dec:cddl:source-and-rendering]´).
//! A finished root lends its content until its owner gives up certification (´[DESIGN-dec:cddl:finished-model]´).
//!
//! The following examples exercise the distinction between an author and a holder (´[DESIGN-verif:cddl:native-syntax-qualification]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Cddl) {
//!     let mut model = value.into_authored();
//!     model.rules.clear();
//! }
//! ```
//!
//! ```compile_fail,E0596
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Cddl) {
//!     let mut model = value.content();
//!     model.rules.clear();
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) {
//!     let mut model = value.into_authored();
//!     model.comments.clear();
//! }
//! ```
//!
//! ```compile_fail,E0596
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) {
//!     let mut model = value.content();
//!     model.comments.clear();
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) {
//!     let mut model = value.into_authored();
//!     model.comments.clear();
//! }
//! ```
//!
//! ```compile_fail,E0596
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) {
//!     let mut model = value.content();
//!     model.comments.clear();
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Type1) {
//!     let mut model = value.into_authored();
//!     model.tail = None;
//! }
//! ```
//!
//! ```compile_fail,E0594
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Type1) {
//!     let mut model = value.content();
//!     model.tail = None;
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) {
//!     let mut model = value.into_authored();
//!     model.body.alternatives.get_mut().clear();
//! }
//! ```
//!
//! ```compile_fail,E0596
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) {
//!     let mut model = value.content();
//!     model.body.alternatives.get_mut().clear();
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) {
//!     let mut model = value.into_authored();
//!     let _ = model.body.alternatives.into_inner();
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) {
//!     let mut model = value.content();
//!     let _ = model.body.alternatives.into_inner();
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) {
//!     let mut model = value.into_authored();
//!     model.body.choices.get_mut().clear();
//! }
//! ```
//!
//! ```compile_fail,E0596
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) {
//!     let mut model = value.content();
//!     model.body.choices.get_mut().clear();
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) {
//!     let mut model = value.into_authored();
//!     let _ = model.body.choices.into_inner();
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) {
//!     let mut model = value.content();
//!     let _ = model.body.choices.into_inner();
//! }
//! ```
//!
//! An owner can give up a certified root. Its fields stay private (´[DESIGN-sig:cddl:finished-reading]´).
//! An owned copy can fail for size (´[DESIGN-sig:cddl:plain-model-outputs]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::Cddl) -> a::Cddl {
//!     let content = value.into_authored();
//!     content
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::Cddl) -> c::Cddl {
//!     let content = value.into_authored();
//!     c::Cddl { content }
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::Cddl) -> Result<c::Cddl, c::operation::SizeRefusal> {
//!     value.try_copy()
//! }
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::Cddl) -> Result<c::Cddl, c::operation::SizeRefusal> {
//!     Ok(c::Cddl::clone(value))
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::TypeFragment) -> a::TypeFragment {
//!     let content = value.into_authored();
//!     content
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::TypeFragment) -> c::TypeFragment {
//!     let content = value.into_authored();
//!     c::TypeFragment { content }
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::TypeFragment) -> Result<c::TypeFragment, c::operation::SizeRefusal> {
//!     value.try_copy()
//! }
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::TypeFragment) -> Result<c::TypeFragment, c::operation::SizeRefusal> {
//!     Ok(c::TypeFragment::clone(value))
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::GroupFragment) -> a::GroupFragment {
//!     let content = value.into_authored();
//!     content
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::GroupFragment) -> c::GroupFragment {
//!     let content = value.into_authored();
//!     c::GroupFragment { content }
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::GroupFragment) -> Result<c::GroupFragment, c::operation::SizeRefusal> {
//!     value.try_copy()
//! }
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::GroupFragment) -> Result<c::GroupFragment, c::operation::SizeRefusal> {
//!     Ok(c::GroupFragment::clone(value))
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::Type1) -> a::Type1 {
//!     let content = value.into_authored();
//!     content
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use pn_cddl_serde::{self as c, authored as a};
//! fn own(value: c::Type1) -> c::Type1 {
//!     let content = value.into_authored();
//!     c::Type1 { content }
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::Type1) -> Result<c::Type1, c::operation::SizeRefusal> {
//!     value.try_copy()
//! }
//! ```
//!
//! ```compile_fail,E0277
//! use pn_cddl_serde as c;
//! fn duplicate(value: &c::Type1) -> Result<c::Type1, c::operation::SizeRefusal> {
//!     Ok(c::Type1::clone(value))
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde as c;
//! fn sole(fragment: &c::TypeFragment) -> Option<c::Type1Ref<'_>> {
//!     let loan = fragment.sole_type1()?;
//!     let content = loan.content();
//!     Some(loan)
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use pn_cddl_serde as c;
//! fn sole(fragment: &c::TypeFragment) -> Option<c::Type1Ref<'_>> {
//!     let loan = fragment.sole_type1()?;
//!     let content = loan.content();
//!     Some(c::Type1Ref { content })
//! }
//! ```
//!
//! The content stays on loan from the fragment after the view goes away (´[DESIGN-sig:cddl:finished-reading]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn alternative(fragment: &c::TypeFragment) -> Option<&a::Type1> {
//!     let loan = fragment.sole_type1()?;
//!     Some(loan.content())
//! }
//! ```
//!
//! Only the owner can give up a finished root (´[DESIGN-dec:cddl:source-and-rendering]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Cddl) -> a::Cddl {
//!     value.into_authored()
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: a::Cddl) -> a::Cddl {
//!     c::Cddl::into_authored(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Cddl) -> a::Cddl {
//!     c::Cddl::into_authored(value.content())
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: &c::Cddl) -> a::Cddl {
//!     value.into_authored()
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) -> a::TypeFragment {
//!     value.into_authored()
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: a::TypeFragment) -> a::TypeFragment {
//!     c::TypeFragment::into_authored(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::TypeFragment) -> a::TypeFragment {
//!     c::TypeFragment::into_authored(value.content())
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: &c::TypeFragment) -> a::TypeFragment {
//!     value.into_authored()
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) -> a::GroupFragment {
//!     value.into_authored()
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: a::GroupFragment) -> a::GroupFragment {
//!     c::GroupFragment::into_authored(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::GroupFragment) -> a::GroupFragment {
//!     c::GroupFragment::into_authored(value.content())
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: &c::GroupFragment) -> a::GroupFragment {
//!     value.into_authored()
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Type1) -> a::Type1 {
//!     value.into_authored()
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: a::Type1) -> a::Type1 {
//!     c::Type1::into_authored(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: c::Type1) -> a::Type1 {
//!     c::Type1::into_authored(value.content())
//! }
//! ```
//!
//! ```compile_fail,E0507
//! use pn_cddl_serde::{self as c, authored as a};
//! fn edit(value: &c::Type1) -> a::Type1 {
//!     value.into_authored()
//! }
//! ```
//!
//! Plain printing takes a finished root (´[DESIGN-dec:cddl:plain-held-model-operations]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::Cddl) -> Result<String, c::operation::SizeRefusal> {
//!     c::Cddl::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &a::Cddl) -> Result<String, c::operation::SizeRefusal> {
//!     c::Cddl::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::Cddl) -> Result<String, c::operation::SizeRefusal> {
//!     c::Cddl::print_compact(value.content())
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::TypeFragment) -> Result<String, c::operation::SizeRefusal> {
//!     c::TypeFragment::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &a::TypeFragment) -> Result<String, c::operation::SizeRefusal> {
//!     c::TypeFragment::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::TypeFragment) -> Result<String, c::operation::SizeRefusal> {
//!     c::TypeFragment::print_compact(value.content())
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::GroupFragment) -> Result<String, c::operation::SizeRefusal> {
//!     c::GroupFragment::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &a::GroupFragment) -> Result<String, c::operation::SizeRefusal> {
//!     c::GroupFragment::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::GroupFragment) -> Result<String, c::operation::SizeRefusal> {
//!     c::GroupFragment::print_compact(value.content())
//! }
//! ```
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::Type1) -> Result<String, c::operation::SizeRefusal> {
//!     c::Type1::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &a::Type1) -> Result<String, c::operation::SizeRefusal> {
//!     c::Type1::print_compact(value)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use pn_cddl_serde::{self as c, authored as a};
//! fn print(value: &c::Type1) -> Result<String, c::operation::SizeRefusal> {
//!     c::Type1::print_compact(value.content())
//! }
//! ```
//!
//! A finished type fragment lends its sole Type1 for comparison (´[DESIGN-dec:cddl:finished-model]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn compare(fragment: &c::TypeFragment, argument: &c::Type1) {
//!     if let Some(sole) = fragment.sole_type1() {
//!         let same = sole == argument;
//!         let _content = sole.content();
//!     }
//! }
//! ```
//!
//! ```compile_fail,E0599
//! use pn_cddl_serde::{self as c, authored as a};
//! fn compare(fragment: &c::TypeFragment, argument: &c::Type1) {
//!     if let Some(sole) = fragment.sole_type1() {
//!         let same = sole == argument;
//!         let _content = sole.into_authored();
//!     }
//! }
//! ```
//!
//! A fragment owner must wait for a live loan to end (´[DESIGN-dec:cddl:source-and-rendering]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, authored as a};
//! fn take(fragment: c::TypeFragment) {
//!     let loan = fragment.sole_type1();
//!     drop(loan);
//!     let _draft = fragment.into_authored();
//! }
//! ```
//!
//! ```compile_fail,E0505
//! use pn_cddl_serde::{self as c, authored as a};
//! fn take(fragment: c::TypeFragment) {
//!     let loan = fragment.sole_type1();
//!     let _draft = fragment.into_authored();
//!     drop(loan);
//! }
//! ```
//!
//! Extracting either nested list requires a call (´[DESIGN-sig:cddl:authored-nesting]´).
//!
//! ```
//! use pn_cddl_serde::{self as c, authored as a};
//! fn take(list: a::Type1List) -> Vec<a::Type1> {
//!     list.into_inner()
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use pn_cddl_serde::{self as c, authored as a};
//! fn take(list: a::Type1List) -> Vec<a::Type1> {
//!     list.0
//! }
//! ```
//!
//! ```
//! use pn_cddl_serde::{self as c, authored as a};
//! fn take(list: a::GroupChoices) -> Vec<a::Choice> {
//!     list.into_inner()
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use pn_cddl_serde::{self as c, authored as a};
//! fn take(list: a::GroupChoices) -> Vec<a::Choice> {
//!     list.0
//! }
//! ```
//!
//! A holder can compare, copy and print on loan (´[DESIGN-sig:cddl:plain-model-outputs]´).
//!
//! ```no_run
//! use pn_cddl_serde::{self as c, operation::SizeRefusal};
//! fn calls<E>(left: &c::Cddl, right: &c::Cddl, sink: &mut impl FnMut(&str) -> Result<(), E>) {
//!     let _: bool = left == right;
//!     let _: Result<c::Cddl, SizeRefusal> = left.try_copy();
//!     let _: Result<String, SizeRefusal> = left.print_compact();
//!     let _: Result<(), E> = left.print_compact_to(sink);
//!     let _rules = &left.content().rules;
//! }
//! fn compare(fragment: &c::TypeFragment, actual: &c::Type1) {
//!     if let Some(loan) = fragment.sole_type1() {
//!         let _: bool = actual == loan;
//!         let _: bool = loan == actual;
//!         let _: Result<c::Type1, SizeRefusal> = loan.try_copy();
//!         let _: Result<String, SizeRefusal> = loan.print_compact();
//!         let _: Result<(), ()> = loan.print_compact_to(&mut |_| Ok(()));
//!     }
//! }
//! ```
//!

#[doc(hidden)]
pub mod ast;
mod comments;
#[doc(hidden)]
pub mod lex;
#[doc(hidden)]
pub mod parse;
#[doc(hidden)]
#[path = "print.rs"]
pub mod printer;
mod publication;
#[doc(hidden)]
pub mod resolve;
mod schema;

/// Shared vocabulary for accounted operations (´[DESIGN-def:compatibility:public-homes-pn-operation-account]´).
pub mod operation {
    pub use pn_operation_account::{
        AdapterCall, AdapterKind, Allowance, Amounts, Attempt, AttemptError, AttemptPart, Blocker, CloseAuthority, CommonFinding,
        Completion, CostFormula, CoverageDesignation, CoveragePlace, CoverageRequest, CoverageStatus, CoverageUnit, Curtailment,
        CurtailmentCause, Dimension, Disposition, Ending, EntryRole, Established, EventPlace, ExhaustionProjection,
        HasAcceptance, HasContent, HasExecution, HasValue, HostWorkEntry, InclusionIdentity, InitialSpent, InvalidDescription,
        ItemPlace, Judgment, Limit, Natural, Obligation, Observations, Occurrence, Outcome, Outstanding, PathStep, PhasePosition,
        ProjectedDimension, Projection, Question, QuestionOrder, QuestionScope, Raise, Refusal, RefusalIdentity, Refused,
        RequestOrigin, RequestPlace, RootLevel, ScheduleIdentity, ScopeStep, SettledPlace, Settlement, SettlementExtract,
        SizeRefusal, StopCause, SubjectRoot, SupplierPublication, Usage,
    };
}

pub mod authored;
mod finished;
mod floating;

pub use finished::{Cddl, GroupFragment, Type1, Type1Ref, TypeFragment};
pub use floating::{Base, BinaryTarget, BinaryValue, ConversionFailure, ExactFloat};

// Justified: Only unwritten bodies call this function, including exact conversion.
#[expect(clippy::unimplemented, reason = "Model and conversion bodies are pending")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

pub use ast as syntax;
pub use comments::{Comment, CommentPosition, CommentValue};
pub use lex::{Span, SyntaxError};
pub use publication::{SchemaWriteError, write_schema, write_schema_draft};
pub use resolve::{ResolutionError, ResolvedSyntax, RuleTable};
pub use schema::{Schema, SchemaBuildError, SchemaBuilder, SchemaDraft, SchemaLimits, SchemaResource, Shape, parse_schema};
