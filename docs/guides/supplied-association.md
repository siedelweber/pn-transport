# Exact supplied-set association · `guide:composition:supplied-association`

**Explanation (Specified change)** · `expl:composition:supplied-association-boundary` This guide requires `pn-document` to compare a referring complete subject's declared roles with only complete subjects explicitly supplied for this call. It specifies source and evidence before that source exists. The operation does not retrieve, follow, authenticate or impose exact-set policy on a general bundle (`def:composition:foundation-association-judgment`), (`cav:composition:foundation-association-limits`), (`rule:practice:development-order`).

## Behavior and argument · `sec:composition:supplied-association-behavior`

**Argument (Whole subject and typed reference)** · `arg:composition:supplied-association-subject` A supplied binding retains the complete checked instance, selected contract and acquisition origin; a projected preimage or digest is insufficient to identify its subject. Resolve the name type of a reference position, including procedure, kind, profile and uniqueness flag, before comparing its digest. An identity-bearing role refuses a known false flag. A false-flag declared match relation keeps every completed matching occurrence as a set; an explicitly acquired subject may be checked under that flag without converting the check into identity. Unnamed roles follow their declared acquisition relation. The complete semantic name type plus digest forms the comparison key, and a local CDDL rule reference remains syntax within its contract (`sig:composition:foundation-binding-interface`), (`def:composition:foundation-complete-names`), (`rule:composition:name-only-reference`), (`rule:composition:honour-the-uniqueness-flag`).

**Algorithm (Exact relation)** · `alg:composition:supplied-association-order` Check the referrer's retained contract and each reached requirement's exact requirements identity, selected type, role, multiplicity, admissible complete-subject contracts and sharing rule. Resolve the name type at its authoritative reference position before reading the expected digest. Visit requirements in contract declaration order and search supplied bindings in their explicitly supplied sequence order. A sum role uses the selected-root plan's unambiguous alternative in declaration order. Record a supplied index only after the occurrence's checks complete; then detect duplicate and extra subjects in supplied sequence order. The first terminal refusal stops this serial trace. A physical index may realize the same admissions and first refusal. Shared subjects satisfy two roles only when the contract permits sharing; distinct occurrences remain distinct even when bytes agree. A completed mismatch yields a located missing, wrong, duplicate or extra finding. Unsupported or unavailable evidence yields no completed association. No lookup leaves the supplied set (`dec:execution:foundation-logical-order`), (`sig:composition:foundation-association-interface`), (`rule:composition:exact-supplied-subject-association`).

**Argument (Collision and completion)** · `arg:composition:supplied-association-uniqueness` If two encountered different complete byte strings satisfy one true-flag name, call the names guide's encounter gate and let its always-on panic stand in debug and release; neither `Wrong` nor `Duplicate` absorbs it. Identical bytes under that name do not violate the claim. A false flag retains set-shaped matches and cannot deduplicate by name. A failed or stopped call returns no `Association`; diagnostics name only checks that completed, and no association failure is one of the four standard reference outcomes (`sig:composition:declared-names-encounter`), (`rule:composition:release-enabled-uniqueness-assertion`), (`cav:composition:foundation-association-limits`).

## Interface contract · `sec:composition:supplied-association-interface`

**Table (Consumed declarations)** · `tab:composition:supplied-association-imports` These are provider declarations, not redeclarations. Items that no guide in the tree declares are unresolved joins under their owning design.

|Provider|Consumed item and status|
|--------|------------------------|
|`docs/guides/allowance-extents.md`, (`sec:execution:allowance-guide-interface`), and the Accounting design|`pn_cbor_serde::account::{Count, Lane, Stop, RetainedReservation, ClosingLease, OwnedClosingLease}`; each productive call takes the selected `&Lane<'_>` under (`dec:execution:account-shared-borrow`), and retained authority follows (`dec:execution:account-retained-binding`).|
|`docs/guides/selected-root-checking.md`, (`sig:cbor:selected-root-guide-root`), (`sig:cbor:selected-root-guide-check`)|`crate::evaluation::{PreparedContract, CheckedView, ContractIdentity, ContractPath}`, the public re-exports of the private `root` module, which code outside `evaluation` cannot name; callers reach them as `pn_document::evaluation`.|
|`docs/guides/structural-selection.md`, (`sig:cbor:structural-guide-selection`)|`crate::evaluation::alternatives::{SelectedAlternative, SelectionFailure, select_alternative}`; its branch handle is meaningful with its retained plan.|
|`docs/guides/declared-names.md`, (`sig:composition:declared-names-carriers`), (`sig:composition:declared-names-reading`), (`sig:composition:declared-names-encounter`)|`crate::name::{ResolvedNameType, TypedReference, NameCheck, CheckedSubject, SubjectOrigin, compare_encounter}`; `SubjectOrigin` alone is ungated and re-exported as `pn_document::SubjectOrigin`. The other items require `naming`.|
|`docs/guides/native-values.md`, (`sig:cbor:native-guide-handles`)|The sole `ValuePath` is `pn_cbor_serde::value::native::ValuePath`; a descriptor path is a selector rather than a second finding position.|
|`docs/guides/descriptor-constraints.md`, (`sig:constraints:guide-prepared-interface`)|`crate::evaluation::constraints::{PreparedDescriptor, ConstraintOutcome, check_constraints}` under (`sig:constraints:descriptor-preparation-interface`). This guide supplies its association evidence parameter and the type of its association-detail field, the borrowed `&'subjects AssociationFinding<'subjects, 'subjects>`, under (`dec:constraints:descriptor-association-findings`).|
|`docs/guides/external-correspondence.md`, (`sig:composition:foundation-binding-interface`)|Unresolved: the provider's `CompleteInstance<'input, 'contract>`, `BoundSubject`, `Selection` and `bind_subject` spellings at their declared parameter types. Settles with (`sig:composition:foundation-binding-interface`). The external-correspondence guide declares them in `crate::binding::subject` and re-exports them at the `pn_document` root.|
|`docs/guides/complete-document-binding.md`, (`sig:composition:foundation-binding-interface`)|Unresolved: the typed stable-document route into the same `CompleteInstance` and `BoundSubject`. Settles with (`sig:composition:foundation-binding-interface`). The complete-document-binding guide adds this route without another binding family.|

**Signature (Roles and findings)** · `sig:composition:supplied-association-roles` The following `crate::binding::association` declarations render (`sig:composition:foundation-association-interface`). The checked requirements reader alone constructs `CheckedRequirements` and its `RoleRequirement` records. It retains the exact requirements contract, selected type, contract-local role and declaration locations, including a declared role admitting zero occurrences; no caller fabricates a requirement from digest width or subject count (`dec:constraints:descriptor-association-reading`). A single role carries its declared relation; a sum role carries one relation per alternative. `NameRelation` records identity, explicit acquisition, match set and unnamed cases without inventing a flag. A named relation records the authoritative referrer position and obtains its name type through the prepared-contract provider of (`dec:composition:foundation-reference-type-provider`). An alternative retains its own declared relation rather than borrowing another branch's meaning. `AssociationFinding` keeps the original missing, wrong, duplicate or extra class with requirements and subject coordinates, separate from selection, account and reference outcomes. An ambiguous sum selection travels as an unflattened `SelectionFailure`, and a broken true-flag uniqueness claim panics under (`dec:cbor:foundation-outcome-carriers`) and (`rule:composition:release-enabled-uniqueness-assertion`). The failure owner retains any copied diagnostic storage with its original reservations; public carriers implement `Debug` (`dec:execution:account-retained-binding`), (`dec:execution:account-public-traits`).

**Listing (Role and finding declarations)** · `listing:composition:supplied-association-roles`

```rust
// crate::binding::association; public items are re-exported by pn_document.
use pn_cbor_serde::account::Count;
use pn_cbor_serde::value::native::ValuePath;
use crate::name::SubjectOrigin;
#[cfg(feature = "naming")]
use pn_cbor_serde::account::{ClosingLease, RetainedReservation, Stop};
#[cfg(feature = "naming")]
use crate::evaluation::alternatives::SelectionFailure;
use crate::evaluation::{ContractIdentity, ContractPath};
#[cfg(feature = "naming")]
use crate::evaluation::PreparedContract;

#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct CheckedRequirements<'contract> {
    contract: &'contract PreparedContract<'contract>,
    selected_type: &'contract ContractPath,
    role: &'contract str,
    declaration: &'contract ContractPath,
    requirements: &'contract [RoleRequirement<'contract>],
}
#[cfg(feature = "naming")]
impl<'contract> CheckedRequirements<'contract> {
    pub fn contract(&self) -> &'contract PreparedContract<'contract>;
    pub fn selected_type(&self) -> &ContractPath;
    pub fn role(&self) -> &str;
    pub fn declaration(&self) -> &ContractPath;
    pub fn requirements(&self) -> &[RoleRequirement<'contract>];
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct RoleRequirement<'contract> {
    role: &'contract str,
    declaration: &'contract ContractPath,
    minimum: &'contract Count,
    maximum: Option<&'contract Count>,
    admissible: &'contract [ContractIdentity<'contract>],
    alternatives: &'contract [SumAlternative<'contract>],
    relation: Option<&'contract NameRelation<'contract>>,
    correspondence: Option<&'contract str>,
    shared_subject: bool,
}
#[cfg(feature = "naming")]
impl<'contract> RoleRequirement<'contract> {
    pub fn role(&self) -> &str;
    pub fn declaration(&self) -> &ContractPath;
    pub fn multiplicity(&self) -> (&Count, Option<&Count>);
    pub fn admissible(&self) -> &[ContractIdentity<'contract>];
    pub fn alternatives(&self) -> &[SumAlternative<'contract>];
    pub fn relation(&self) -> Option<&NameRelation<'contract>>;
    pub fn correspondence(&self) -> Option<&str>;
    pub fn shared_subject(&self) -> bool;
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct SumAlternative<'contract> {
    contract: &'contract ContractIdentity<'contract>,
    declaration: &'contract ContractPath,
    relation: &'contract NameRelation<'contract>,
    correspondence: Option<&'contract str>,
}
#[cfg(feature = "naming")]
impl<'contract> SumAlternative<'contract> {
    pub fn contract(&self) -> &ContractIdentity<'contract>;
    pub fn declaration(&self) -> &ContractPath;
    pub fn relation(&self) -> &NameRelation<'contract>;
    pub fn correspondence(&self) -> Option<&str>;
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub enum NameRelation<'contract> {
    Identity { reference_position: &'contract ContractPath },
    ExplicitAcquisition,
    MatchSet { reference_position: &'contract ContractPath },
    Unnamed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrongRelation { Role, Contract, NameType, Digest, Alternative, Correspondence, Flag }
#[derive(Debug)]
pub enum AssociationFinding<'contract, 'subjects> {
    Missing { requirements: &'contract ContractIdentity<'contract>, selected_type: &'contract ContractPath, role: &'contract str, declaration: &'contract ContractPath, ordinal: Count, reference: ValuePath },
    Wrong { requirements: &'contract ContractIdentity<'contract>, selected_type: &'contract ContractPath, role: &'contract str, declaration: &'contract ContractPath, ordinal: Count, subject: SubjectOrigin<'subjects>, reason: WrongRelation },
    Duplicate { requirements: &'contract ContractIdentity<'contract>, selected_type: &'contract ContractPath, role: &'contract str, declaration: &'contract ContractPath, first: SubjectOrigin<'subjects>, next: SubjectOrigin<'subjects> },
    Extra { requirements: &'contract ContractIdentity<'contract>, selected_type: &'contract ContractPath, role: &'contract str, declaration: &'contract ContractPath, subject: SubjectOrigin<'subjects> },
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct AssociationPartial<'account> {
    reservations: Vec<RetainedReservation<'account>>,
    close: Option<ClosingLease<'account>>,
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct AssociationFailure<'contract, 'subjects, 'account> {
    requirements: &'contract ContractIdentity<'contract>,
    selected_type: &'contract ContractPath,
    role: &'contract str,
    declaration: &'contract ContractPath,
    kind: AssociationFailureKind<'contract, 'subjects, 'account>,
    partial: AssociationPartial<'account>,
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub enum AssociationFailureKind<'contract, 'subjects, 'account> {
    Finding(AssociationFinding<'contract, 'subjects>),
    Selection(SelectionFailure<'contract, 'subjects, 'account>),
    Unsupported { reference: ValuePath },
    EvidenceUnavailable { reference: ValuePath },
    Unfinished(Stop<'account>),
}
#[cfg(feature = "naming")]
impl<'contract, 'subjects, 'account> AssociationFailure<'contract, 'subjects, 'account> {
    pub fn kind(&self) -> &AssociationFailureKind<'contract, 'subjects, 'account>;
    pub fn finding(&self) -> Option<&AssociationFinding<'contract, 'subjects>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Argument (Requirements join)** · `arg:composition:supplied-association-role-joins` The reader belongs to descriptor preparation and produces the checked carrier above, using the exact retained contract and syntax resolver (`dec:constraints:descriptor-association-reading`). Unresolved: the CDDL declaration form and extraction mapping that construct `CheckedRequirements` and its role records. Settles with (`open:constraints:descriptor-requirements-form`). Until then no bytes, field spelling or bare digest can construct a checked requirements carrier. The prepared-contract `declared_name_type` lookup is already fixed by (`dec:composition:foundation-reference-type-provider`) and rendered in `docs/guides/selected-root-checking.md` at (`sig:cbor:selected-root-guide-root`).

**Signature (Association and descriptor handoff)** · `sig:composition:supplied-association-result` `associate_exact` takes the checked requirements reader result and the caller's selected lane; its successful borrowed result retains its original reservations for the enclosing account lifetime without retaining the short lane handle. The referrer and each selected subject are borrowed independently of the temporary supplied slice. The `Association` close returns the actual owner on pending or failed settlement, and its nonallocating accessor exposes the retained cause. `AssociationFailure` owns any partial diagnostic resources, including a finding's copied path, and its close has the same owner-return rule. Ordinary drop may perform only prepaid finite disposal and cannot assert a completed release (`sig:composition:foundation-association-interface`), (`sig:execution:account-retained-return-interface`), (`dec:execution:account-retained-finish`). `SuppliedAssociations` is ungated so that the descriptor takes its empty value in every build; with `naming` it is a borrowed roster of entries, and each entry retains a binding ID, exact requirements identity, selected type, contract-local role and either one completed association's occurrence slice or its retained refusal. A present entry with zero occurrences differs from no entry; several entries can serve one descriptor call. The roster borrows owners, so its construction adds no retained allocation and its callers keep those owners alive through descriptor evaluation (`dec:constraints:descriptor-association-findings`), (`def:constraints:descriptor-subject-operands`).

**Listing (Result declarations and partial signatures)** · `listing:composition:supplied-association-result`

```rust
// crate::binding::association, continued: the imports of the listing above serve these items.
// BoundSubject is written without its lifetime parameters, which are the unresolved binding join;
// every borrow of it here gains them when that join settles.
#[cfg(feature = "naming")]
use pn_cbor_serde::account::Lane;

#[derive(Debug)]
pub struct SuppliedAssociations<'evidence> {
    #[cfg(feature = "naming")]
    entries: &'evidence [SuppliedAssociationEntry<'evidence>],
    #[cfg(not(feature = "naming"))]
    marker: std::marker::PhantomData<&'evidence ()>,
}
impl<'evidence> SuppliedAssociations<'evidence> {
    pub fn empty() -> Self;
    #[cfg(feature = "naming")]
    pub fn from_entries(entries: &'evidence [SuppliedAssociationEntry<'evidence>]) -> Self;
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct SuppliedAssociationEntry<'evidence> {
    pub(crate) binding_id: &'evidence str,
    pub(crate) evidence: SuppliedAssociationEvidence<'evidence>,
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub(crate) enum SuppliedAssociationEvidence<'evidence> {
    // Both variants borrow their actual owner; no entry for a binding means absent.
    Complete { requirements: &'evidence ContractIdentity<'evidence>, selected_type: &'evidence ContractPath, role: &'evidence str, declaration: &'evidence ContractPath, subjects: &'evidence [&'evidence crate::binding::subject::BoundSubject], occurrences: &'evidence [OccurrenceIndex] },
    Refused { requirements: &'evidence ContractIdentity<'evidence>, selected_type: &'evidence ContractPath, role: &'evidence str, declaration: &'evidence ContractPath, owner: &'evidence AssociationFailure<'evidence, 'evidence, 'evidence> },
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct Association<'referrer, 'subjects, 'contract, 'account> {
    referrer: &'referrer crate::binding::subject::BoundSubject,
    subjects: Vec<&'subjects crate::binding::subject::BoundSubject>,
    occurrences: Vec<OccurrenceIndex>,
    requirements: &'contract ContractIdentity<'contract>,
    selected_type: &'contract ContractPath,
    role: &'contract str,
    declaration: &'contract ContractPath,
    reservations: Vec<RetainedReservation<'account>>,
}
#[cfg(feature = "naming")]
#[derive(Debug)]
pub(crate) struct OccurrenceIndex { pub(crate) ordinal: Count, pub(crate) supplied_index: Count }
#[cfg(feature = "naming")]
pub fn associate_exact<'referrer, 'subjects, 'contract, 'account>(
    referrer: &'referrer crate::binding::subject::BoundSubject,
    requirements: &CheckedRequirements<'contract>,
    supplied: &[&'subjects crate::binding::subject::BoundSubject],
    lane: &Lane<'account>,
) -> Result<Association<'referrer, 'subjects, 'contract, 'account>, AssociationFailure<'contract, 'subjects, 'account>>;
#[cfg(feature = "naming")]
impl<'referrer, 'subjects, 'contract, 'account> Association<'referrer, 'subjects, 'contract, 'account> {
    pub fn supplied<'evidence>(&'evidence self, binding_id: &'evidence str) -> SuppliedAssociationEntry<'evidence>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
#[cfg(feature = "naming")]
impl<'contract, 'subjects, 'account> AssociationFailure<'contract, 'subjects, 'account> {
    pub fn supplied<'evidence>(&'evidence self, binding_id: &'evidence str) -> SuppliedAssociationEntry<'evidence>;
}
```

**Argument (Retained owner)** · `arg:composition:supplied-association-lease` The borrowed `Association` and partial failure carry `'account` from `&Lane<'account>` and retain original `RetainedReservation<'account>` or `ClosingLease<'account>` authorities, never a borrow of the lane handle. Their close uses each reservation's prescribed checkpoint and returns `Self` while a physical release or logical settlement remains pending. `close_failure` borrows the retained cause; absence may mean pending settlement. Ordinary drop performs only prepaid finite disposal and records its actual release outcome; it neither invents completion nor silently discards an outstanding obligation (`dec:execution:account-retained-binding`), (`sig:execution:account-retained-return-interface`), (`dec:execution:account-retained-finish`), (`dec:execution:account-release-signals`). An owned result without `'account` is a distinct return form using `OwnedClosingLease`; its provider waits on (`open:execution:account-owned-promotion`).

**Signature (Operand access)** · `sig:composition:supplied-association-operands` The private `crate::evaluation::association_operands` module, compiled only with `naming`, selects a binding by its local ID and checks its requirements identity, selected type and role before lending occurrences. `subjects` walks the completed role's occurrence order; a present zero-occurrence role yields an empty cursor, while no entry yields `EvidenceUnavailable`. `subject` selects an exact ordinal. A missing ordinal is evidence unavailable. The descriptor applies its existing typed path plan to the lent checked subject, so the seam has no second path walker. A retained association finding passes by reference to the descriptor's own diagnosis field; it is never reconstructed as a Boolean false. Every cursor advance and lookup takes the selected lane (`def:constraints:descriptor-subject-operands`), (`dec:constraints:descriptor-association-findings`), (`dec:execution:account-shared-borrow`).

**Listing (Private operand seam)** · `listing:composition:supplied-association-operands`

```rust
// crate::evaluation::association_operands; crate-private, compiled only with `naming`.
// The private binding modules are named through their crate-root re-exports.
use pn_cbor_serde::account::{Count, Lane, Stop};
use crate::{AssociationFailure, BoundSubject, SubjectOrigin, SuppliedAssociations};
use crate::evaluation::{ContractIdentity, ContractPath};

#[derive(Debug)]
pub(crate) struct AssociationOperand<'a> {
    pub(crate) origin: &'a SubjectOrigin<'a>,
    pub(crate) subject: &'a BoundSubject,
}
#[derive(Debug)]
pub(crate) struct AssociationOperands<'a> {
    source: &'a SuppliedAssociations<'a>,
    entry: usize,
    next: usize,
}
impl<'a> AssociationOperands<'a> {
    pub(crate) fn next<'account>(&mut self, lane: &Lane<'account>)
        -> Result<Option<AssociationOperand<'a>>, AssociationOperandFailure<'a, 'account>>;
}
#[derive(Debug)]
pub(crate) enum AssociationOperandFailure<'subjects, 'account> {
    EvidenceUnavailable,
    Refused(&'subjects AssociationFailure<'subjects, 'subjects, 'subjects>),
    Unfinished(Stop<'account>),
}
pub(crate) fn subjects<'a, 'account>(
    supplied: &'a SuppliedAssociations<'a>, binding_id: &str,
    requirements: &ContractIdentity<'_>, selected_type: &ContractPath, role: &str,
    lane: &Lane<'account>,
) -> Result<AssociationOperands<'a>, AssociationOperandFailure<'a, 'account>>;
pub(crate) fn subject<'a, 'account>(
    supplied: &'a SuppliedAssociations<'a>, binding_id: &str,
    requirements: &ContractIdentity<'_>, selected_type: &ContractPath, role: &str,
    ordinal: &Count, lane: &Lane<'account>,
) -> Result<AssociationOperand<'a>, AssociationOperandFailure<'a, 'account>>;
```

**Argument (Operand ownership)** · `arg:composition:supplied-association-operand-status` An entry is made only by borrowing a completed `Association` or retained `AssociationFailure`; the borrowed roster and its entries have no constructor that claims checked subjects. The exact binding and role comparison is performed when reached, preserving the descriptor's binding order. A refused entry lends the original failure owner and its kind, including any association finding. The descriptor retains that same owner or borrows it through its diagnosis. `subjects` yields no subjects after any association refusal. The cursor's native indices address an already retained slice; the logical occurrence ordinal and charge come from its checked records, never those native indices. Unresolved: the binding accessor that lends the complete subject's checked view and origin to the descriptor's existing path cursor. Settles with (`sig:composition:foundation-binding-interface`). The binding provider supplies them; the operand module does not invent a checked view (`dec:constraints:descriptor-association-findings`), (`impl:constraints:descriptor-reuse`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Table (Declaration status)** · `tab:composition:supplied-association-declaration-status` A frozen declaration renders a settled design contract. One departure from a design's written signature is proposed in its row with its question; no declaration proposes a new meaning or responsibility, and the unresolved joins return to their named designs (`dec:transport:component-guide-boundary`), (`def:practice:document-stages`).

|Declaration|Status|
|-----------|------|
|`CheckedRequirements`, `RoleRequirement`, `SumAlternative`, `NameRelation` and accessors|Partial freeze: carrier roles and reader ownership follow (`dec:constraints:descriptor-association-reading`); the extraction and exact source coordinates await (`open:constraints:descriptor-requirements-form`), and the all-roles sharing scope is a Foundation gap.|
|`WrongRelation`|Frozen as the reached wrong-relation classification under (`sig:composition:foundation-association-interface`).|
|`AssociationFinding`|Partial freeze: four original finding classes and requirements coordinates are fixed by (`sig:composition:foundation-association-interface`), (`dec:constraints:descriptor-association-findings`); the exact copied positions await the requirements reader. The descriptor's association-detail field takes the borrow `&'subjects AssociationFinding<'subjects, 'subjects>`, the retained-owner borrow of (`dec:constraints:descriptor-association-findings`).|
|`AssociationFailure`, `AssociationFailureKind`, `AssociationPartial` and failure accessors|Partial freeze: original cause, partial owner and consuming close follow (`sig:execution:account-retained-return-interface`); selection diagnosis close waits on the provider's retained owner rendering under (`dec:cbor:foundation-outcome-carriers`).|
|`Association`, `OccurrenceIndex`, `associate_exact`, `Association::close` and `close_failure`|Partial freeze: successful owner, independent subject borrows, selected lane and close interface follow (`sig:composition:foundation-association-interface`), (`dec:execution:account-retained-binding`); the `BoundSubject` parameterization awaits (`sig:composition:foundation-binding-interface`). Proposed: the fourth lifetime `'account` and the `Result` return depart from the three-lifetime return written in (`sig:composition:foundation-association-interface`) to render the borrowed binding of (`sig:execution:account-retained-return-interface`). The question for the Foundation design is whether its public association adopts this borrowed form or the owned three-lifetime form, which waits on (`open:execution:account-owned-promotion`).|
|`SuppliedAssociations::empty`|Frozen ungated empty descriptor input under (`sig:constraints:descriptor-preparation-interface`).|
|`SuppliedAssociations`, `SuppliedAssociationEntry`, private `SuppliedAssociationEvidence`, `from_entries`, `Association::supplied`, `AssociationFailure::supplied`|Partial freeze: the borrowed roster, exact binding coordinates, present empty role and retained finding follow (`dec:constraints:descriptor-association-findings`), (`def:constraints:descriptor-subject-operands`). Every item but `SuppliedAssociations` and `empty` exists only with `naming`. The single-lifetime refusal borrow needs `AssociationFailure` covariant in all three lifetimes, which waits on the variance of the account, selection and binding providers' types; duplicate-entry disposition is a Foundation gap.|
|Private `AssociationOperand`, `AssociationOperands`, `AssociationOperandFailure`, `subjects`, `subject`, `next`|Partial freeze: the operation names, lane receiver, outcomes, absence distinctions and the `Unsupported` report without `naming` follow (`def:constraints:descriptor-subject-operands`), (`dec:constraints:descriptor-association-findings`); the checked-view accessor awaits (`sig:composition:foundation-binding-interface`).|
|Account-lifetime-free owned association return|Unresolved: a fallible owned-backed provider for `OwnedClosingLease` and its result route. Settles with (`open:execution:account-owned-promotion`).|

## Source work and integration requests · `sec:composition:supplied-association-files`

**Procedure (Exclusive leaves)** · `alg:composition:supplied-association-files` Add `packages/document/src/binding/association.rs` for the public checked carrier, association, evidence roster, findings and retained owners. Add `packages/document/src/evaluation/association_operands.rs` for the descriptor-facing lookup and occurrence access. Implement iterative continuations beside these leaves and focused cases in `packages/document/tests/supplied_association.rs` when source lands; no second descriptor parser, path walker or reference-result enum is introduced (`impl:composition:foundation-association-reuse`), (`impl:constraints:descriptor-reuse`), (`dec:execution:iterative-accounted-walks`).

**Requirement (Package integration)** · `req:composition:supplied-association-integration` The `pn-document` integration owner adds `mod association;` under the private `binding` module in `packages/document/src/binding.rs`, and `#[cfg(feature = "naming")] mod association_operands;` as a private child of the public `evaluation` module in `packages/document/src/evaluation/mod.rs`. In `packages/document/src/lib.rs` it adds ungated `pub use binding::association::{AssociationFinding, SuppliedAssociations, WrongRelation};` and, behind `naming`, `pub use binding::association::{associate_exact, Association, AssociationFailure, AssociationFailureKind, AssociationPartial, CheckedRequirements, NameRelation, RoleRequirement, SumAlternative, SuppliedAssociationEntry};`. The `pn-document` test integration owner adds `packages/document/tests/supplied_association.rs`, declares it under the `naming,test-support` selection, adds `packages/document/src/test_support/supplied_association.rs` to the support root, and makes only actual test feature or development-dependency edits to `packages/document/Cargo.toml` (`rule:testing:shared-file-owner`), (`sig:constraints:descriptor-preparation-interface`).

**Requirement (Descriptor dispatch)** · `req:composition:supplied-association-descriptor-hook` The document integration owner changes only the `subjects` and `subject` dispatch in `packages/document/src/evaluation/constraints.rs` after its extension-resolution edit. Without `naming` the association facility is absent, so both operands report `Unsupported` and read no roster (`def:constraints:descriptor-subject-operands`). With it, the descriptor's prepared binding supplies the ID, exact requirements identity, selected type and role. Absent evidence and absent ordinal map to `EvidenceUnavailable` without a fabricated subject; the association's missing finding maps to `EvidenceUnavailable` with association detail; wrong, duplicate and extra findings map to terminal `OperandFailure` with that detail. Unsupported and unfinished retain their own classes, and a selection failure keeps its selection cause. That detail is the borrow `&'subjects AssociationFinding<'subjects, 'subjects>` lent through `SuppliedAssociations<'subjects>` by the original failure owner, which the caller keeps alive; the descriptor's association-detail field, whose type joins the association owner, takes this type, because an owned copy would need an account-admitted `ValuePath` copy that the Native values provider does not supply. A present subject is lent to the descriptor's existing typed path cursor. The hook keeps structural-first, binding-order and obligation-order execution (`dec:constraints:descriptor-association-findings`), (`alg:constraints:descriptor-structural-order`), (`def:constraints:descriptor-subject-operands`).

**Requirement (Shared records)** · `req:composition:supplied-association-records` With the test source, the testing documentation owner adds `packages/document/tests/supplied_association.rs` and its gate and release selections from (`alg:composition:supplied-association-verification`) to the case index in `docs/testing.md`. The status owner records the guide and later implementation facts separately in `docs/design/transport-design-status.md`; the repository documentation owner adds `docs/guides/supplied-association.md` to navigation. Any actual root manifest or lock edit goes to the root integration owner (`rule:testing:test-file-index`), (`rule:practice:development-order`).

## Implementation and accounting · `sec:composition:supplied-association-implementation`

**Procedure (Association walk)** · `alg:composition:supplied-association-walk` The explicit continuation first verifies the referrer and checked requirements coordinates, then visits requirements in contract declaration order and candidate subjects in explicitly supplied order. For a reached named role it obtains the prepared position's declared name type, resolves its naming support, reads the expected digest at the referrer's checked position, and compares complete semantic type keys before digest blocks. Sum alternatives use the selected-root plan's declared order and preserve its original refusal. A completed occurrence appends its ordinal and supplied index. Duplicate and extra detection visits supplied indices in supplied order and stops at the first terminal finding. Only completed success constructs an `Association`; a failed or stopped prefix constructs no checked token. An index may realize the prescribed trace after its admissions; it does not select order or charge (`dec:execution:foundation-logical-order`), (`dec:composition:foundation-reference-type-provider`), (`sig:composition:foundation-association-interface`), (`dec:execution:account-algorithm-agreement`).

**Argument (Selected account and custody)** · `arg:composition:supplied-association-account` Every productive entry, nested name or selection operation, checked access, roster lookup and cursor advance receives the caller-selected `&Lane<'_>`; a serial root obtains it from `LaneAccount::root` or `OwnedAccount::root_lane`. The receiver selects the account and lane where each prescribed action is charged, not the action's price. An allowance refusal latches `Exhausted` only for that account, starts no later productive work or resolver call in any of its lanes, and does not stop another account. Reaching a ceiling exactly succeeds if no next admission is needed. A host allocation failure retains its host cause and acquired resource custody. Every resource acquisition reserves finite closing work before backing; closing uses the original reservation and prescribed checkpoint. A nested operation charges its own trace once, with no wrapper surcharge for the same work. Every primitive covers finite library work; variable-length comparisons repeat bounded logical block admissions, and no fixed charge buys an unbounded walk. Cache state, leftover capacity, host layout and process history select no logical charge (`dec:execution:account-shared-borrow`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`), (`dec:execution:account-retained-binding`), (`dec:execution:account-operation-traces`), (`rule:execution:bounded-logical-work-units`), (`rule:execution:finite-repetition-per-action`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Table (Ownership and terminal behavior)** · `tab:composition:supplied-association-ownership` No failure consumes the caller's checked inputs.

|State|Owner and close|
|-----|---------------|
|Entry|The caller owns referrer, checked requirements, supplied bindings and account; the supplied slice is borrowed for this call.|
|Success|`Association` borrows the referrer and each selected subject, owns occurrence indices and original retained reservations, and lends entries to `SuppliedAssociations`. Its `close` returns `Self` on pending or failed settlement.|
|Finding or operational refusal|`AssociationFailure` owns the original finding or cause and all acquired partial resources; an entry borrows that owner. The caller retains every input. Its `close` returns `Self` on pending or failed settlement.|
|Descriptor use|`SuppliedAssociations` borrows the caller's entry slice and the owners behind it; the descriptor diagnosis moves or borrows the original association finding with its owner.|
|Drop|Only prepaid finite disposal and release recording are permitted; an unsettled reservation remains outstanding, and final account extraction waits for its checkpoint (`dec:execution:account-retained-finish`).|

## Trace and focused evidence · `sec:composition:supplied-association-evidence`

**Table (Prescribed trace)** · `tab:composition:supplied-association-trace` The edition-zero schedule includes a supported operation only with its design prescription and guide rendering; the serial order and delegated traces here follow (`def:execution:account-schedule-identity`), (`dec:execution:foundation-logical-order`), (`dec:execution:account-operation-traces`). The common primitive prices are (`tab:execution:account-primitive-charges`); one ordinary one-limb structural admission costs 4 W plus 512 W administration, or 516 W, before any growth or retained hold (`alg:execution:account-administrative-charge`). This example is not an association total.

|Region|Logical actions and admission boundary|Control|
|------|--------------------------------------|-------|
|Requirements and reference|Enter a reached requirement; compare exact contract and role coordinates; obtain declared type at its authoritative prepared position before digest reading. Each natural comparison and compared octet block is admitted before access.|Equal digest bytes under different procedures or profiles fail the role check.|
|Candidates|For each requirement occurrence, visit supplied entries in explicitly supplied order. Contract matching uses plan compatibility's content and selector comparison; complete name-key equality uses the component and octet-block trace of (`dec:composition:naming-key-equality`). Delegate name checking and alternative selection to their owners.|Swap supplied order and compare each resulting serial trace with its prescribed order.|
|Occurrence and exact set|Append a completed ordinal/index only after checking it; scan supplied entries for duplicate and extra in supplied order; stop at the first terminal finding.|One valid roster and each of missing, wrong, duplicate and extra keep separate outcomes.|
|Retained resources|Reserve each logical capacity and prepaid release before backing; copy occupied slots in prescribed order on replacement, then release the old reservation at its checkpoint. Findings own copied path and diagnosis resources.|Exact ceiling, one-short ceiling, injected backing failure, pending close and failed release preserve custody.|
|Descriptor operands|Search binding IDs in descriptor binding order, compare retained requirements coordinates, then lend occurrence and origin; delegate the path to the descriptor.|Absent association differs from present empty role; absent ordinal differs from absent path.|

**Table (Focused cases)** · `tab:composition:supplied-association-cases` These are required controls when implementation source exists; no test result is claimed here (`verif:composition:foundation-association-controls`), (`verif:testing:design-account-controls`).

|Case|Assertion|
|----|---------|
|One sum role, either admitted alternative|One completed association retains the selected contract and occurrence index; two matching alternatives preserve selection ambiguity.|
|Missing, wrong, duplicate, extra|Each case returns the original located class and no completed association.|
|Different complete bytes under a true-flag name|The names encounter gate panics in debug and release; identical bytes do not demonstrate that conflict.|
|False-flag identity and match set|Identity use refuses; a set keeps all completed matches.|
|Absent binding, present zero role, missing ordinal, missing path|Only the present zero role yields an empty cursor; missing path follows the descriptor's ordinary operand rule. No resolver is called.|
|Separate referrer and subject backing; borrowed close|The result retains independent borrows and its original account authority after the productive lane handle is no longer borrowed.|
|Physical cache and capacity variants|For one logical question and supplied order, trace and refusal prefix agree despite different physical realization.|

**Procedure (Verification selections)** · `alg:composition:supplied-association-verification` With implementation and shared test support present, use the document commands of (`tab:testing:cargo-new`): `cargo +nightly test -p pn-document --features derive,naming,test-support --offline --locked --profile gate` and `cargo +nightly test -p pn-document --features derive,naming,test-support --offline --locked --release`, from the repository root. Also select the default-feature document compilation entry to exercise the ungated empty roster and the descriptor's `Unsupported` association operands. Apply shared restriction expectations only to named sites under one stated invariant, never to an entire crate (`rule:testing:lint-contract`), (`verif:testing:design-account-controls`).

## Dependencies and open conditions · `sec:composition:supplied-association-integration`

**Argument (Consumers and form)** · `arg:composition:supplied-association-dependencies` The descriptor consumes `SuppliedAssociations`; composition candidates, publication and generated adapters consume a completed association. They cannot substitute a digest-only token. The descriptor's edition-zero requirements reference is the fixed 32-byte digest under its declared library type; consumer reference positions retain their own procedure and kind. This facility adds no implicit acquisition, store policy, graph walk or public registration (`dec:transport:stable-identities`), (`def:constraints:descriptor-association-requirements`), (`rule:composition:exact-supplied-subject-association`).

**Open Question (Provider joins)** · `open:composition:supplied-association-joins` Unresolved: the requirements declaration form and extraction mapping for `CheckedRequirements`. Settles with (`open:constraints:descriptor-requirements-form`). Unresolved: the exact `BoundSubject` parameterization, variance and accessor lending its complete checked view and origin. Settles with (`sig:composition:foundation-binding-interface`). Gap: the account guide and the structural-selection guide must state the variance of `RetainedReservation`, `ClosingLease`, `Stop` and `SelectionFailure` in their lifetimes, on which the roster's single-lifetime refusal borrow and the embedding of a selection failure with `'static` subjects depend (`sec:execution:allowance-guide-interface`), (`sig:cbor:structural-guide-selection`). Unresolved: the fallible owned-backed provider needed for an account-lifetime-free association result. Settles with (`open:execution:account-owned-promotion`). Gap: the Foundation signature names a three-lifetime `Association`, while the borrowed retained return fixed by Accounting carries `'account`; the Foundation design must reconcile its public shape with (`sig:execution:account-retained-return-interface`). Gap: Foundation and Constraints must fix whether a checked requirements result for a contract-local role also carries all roles needed for the exact-set sharing judgment (`def:composition:foundation-association-judgment`), (`dec:constraints:descriptor-association-reading`). Gap: Foundation and Constraints must fix duplicate supplied binding IDs and a mismatch between an entry's requirements coordinates and a descriptor binding, including the located finding and first-refusal order (`sig:composition:foundation-association-interface`), (`dec:constraints:descriptor-association-findings`). Gap: the selection provider must give its retained diagnosis a close route, and the descriptor guide must spell its association-detail field with the borrowed finding type this guide supplies (`dec:cbor:foundation-outcome-carriers`), (`dec:constraints:descriptor-association-findings`). Gap: the native values provider must provide a fallible account-admitted copy of a `ValuePath` for an owned association finding (`def:cbor:native-guide-layout`), (`open:constraints:guide-provider-joins`). Gap: Foundation must fix association-owned logical record sizes, capacity formulas, copy order and close checkpoints before this guide can expand the entire trace (`sig:composition:foundation-association-interface`), (`dec:execution:account-operation-traces`). The serial order and common primitive prices do not supply a missing storage prescription.

**Argument (Build boundary)** · `arg:composition:supplied-association-examination` The exact-set judgment, first-refusal order, borrowed ownership and absence distinctions are buildable from their stated contracts. The complete requirements reader waits for its declaration form; subject operands wait for the binding accessor; an account-lifetime-free return waits for fallible owned promotion; and an allowance-ready association needs its design-owned resource prescription and this guide's primitive expansion before it can claim a complete trace (`rule:practice:development-order`), (`dec:execution:account-operation-traces`).
