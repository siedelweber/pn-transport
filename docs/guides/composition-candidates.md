# Composition, candidates and bundles · `guide:composition:candidates`

**Abstract (Explicit carriage and acquisition)** · `abst:composition:candidates-guide` This guide specifies the `pn-document` leaf, candidate, following and inventory change and the `pn-envelope` standalone bundle wrapper (`spec:composition:mechanisms-design`), (`spec:transport:transport-composition-record`). Its code listings and checks are requirements for implementation. Composition does not select a source, grant access, discover storage or interpret GraphQL fields (`dec:composition:mechanisms-owners`), (`rule:practice:development-order`).

## Interface contract · `sec:composition:candidates-interface`

**Decision (Status and paths)** · `dec:composition:candidates-contract-status` Each declaration is frozen unless its paragraph marks a partial freeze, proposal or unresolved join. The guide fixes spellings delegated by (`impl:composition:mechanisms-change`) and (`dec:transport:component-guide-boundary`). `pn-document` exports public `composition` beside public `evaluation`; `composition.rs` re-exports the public items of four private leaves, so callers use `pn_document::composition::Candidate`. The existing `name`, `binding` and `publication` modules stay private. `pn-envelope` keeps `bundle` private and re-exports its wrapper at its crate root. Naming-dependent declarations have `feature = "naming"` in their owning crate. Every public type implements `Debug`; retained local owners promise neither `Send` nor `Sync`. Each productive port receives the selected `&Lane<'_>`; a serial caller obtains it from `LaneAccount::root` or `OwnedAccount::root_lane`, while nested work passes the selected lane (`dec:execution:account-shared-borrow`), (`dec:execution:account-capability-limits`).

**Signature (Consumed paths)** · `sig:composition:candidates-consumed` [Declared names](declared-names.md#interface-contract--seccompositiondeclared-names-interface) renders `EncodedName`, `resolve_name`, `Support`, `ResolvedNameType`, `ResolvedName`, `TypedReference`, `RetainedSubject`, `SubjectOrigin`, `NameCheck`, `CheckedSubject`, `CheckResult`, `Encounter`, `check_name` and `compare_encounter` at the `pn_document` root (`sig:composition:naming-carriers`), (`sig:composition:naming-reading`), (`alg:composition:naming-encounter`). [Selected-root checking](selected-root-checking.md#interface-contract--seccborselected-root-guide-interface) renders `PreparedContract`, `ContractPath`, `CheckedView` and `CheckFailure` through public `pn_document::evaluation` (`sig:cbor:foundation-root-interface`). [Native values](native-values.md#interface-contract--seccbornative-guide-interface) renders `ValueView`, `ReadView`, `Payload` and `ValuePath` at `pn_cbor_serde::value::native` (`sig:cbor:native-values-handles`). [The account](allowance-extents.md#interface-contract--secexecutionallowance-guide-interface) renders `Lane`, `Count`, `RetainedReservation`, `ClosingLease`, `Stop` and `OperationFailure` at `pn_cbor_serde::account` (`sig:execution:account-capability-interface`), (`sig:execution:account-retained-return-interface`). The `value` and account features are selected by `pn-document`; its `naming` feature selects name and hash support. This guide consumes those declarations without repeating their listings.

**Signature (Leaf context and reading)** · `sig:composition:candidates-leaf` `LeafContext` borrows the exact prepared position, its admitted alternatives, expected child contract and a name type resolved through naming support. Its constructor obtains the declared type from the prepared contract at the selected position; a value-dependent position requires completed branch selection first (`dec:composition:foundation-reference-type-provider`). `read_leaf` checks only the selected alternative and keeps the containing input. Its `InsertedNamed` arm keeps the exact tag-24 payload and a borrowed retained subject over those bytes, so `check_inserted` can return a finding borrowing that subject. The reference arm uses naming's checked-position reader. Name, child form and body findings remain independent; none of these calls acquires a child (`def:composition:mechanisms-leaf-context`), (`sig:composition:mechanisms-leaf-view`), (`alg:composition:mechanisms-leaf-read`).

```rust
// Declared in crate::composition::leaf; callers write pn_document::composition::LeafView.
pub struct LeafContext<'contract, 'support> { /* private contract, path, branches, resolved type, child */ }
pub enum LeafView<'input, 'contract, 'support> {
    InsertedUnnamed { input: &'input ReadView<'input>, context: &'contract LeafContext<'contract, 'support>, value: ValueView<'input> },
    InsertedNamed {
        input: &'input ReadView<'input>, context: &'contract LeafContext<'contract, 'support>,
        reference: TypedReference<'input, 'contract, 'support>, encoded_child: Payload<'input>,
        child: RetainedSubject<'input, 'contract>,
    },
    Referenced { input: &'input ReadView<'input>, context: &'contract LeafContext<'contract, 'support>, reference: TypedReference<'input, 'contract, 'support> },
}
pub fn prepare_leaf<'contract, 'support>(
    contract: &'contract PreparedContract<'contract>, path: ContractPath,
    support: &'support Support<'support>, lane: &Lane<'_>,
) -> Result<LeafContext<'contract, 'support>, OperationFailure>;
pub fn read_leaf<'input, 'contract, 'support>(
    input: &'input ReadView<'input>, context: &'contract LeafContext<'contract, 'support>,
    lane: &Lane<'_>,
) -> Result<LeafView<'input, 'contract, 'support>, OperationFailure>;
pub fn check_inserted<'check, 'input: 'check, 'contract, 'support, 'account>(
    leaf: &'check LeafView<'input, 'contract, 'support>, lane: &Lane<'account>,
) -> Result<InsertedEvidence<'check, 'contract, 'account>, OperationFailure>;
pub struct InsertedEvidence<'check, 'contract, 'account> { /* private name, form and body findings; retained authority */ }
impl<'check, 'contract, 'account> InsertedEvidence<'check, 'contract, 'account> {
    pub fn name(&self) -> Option<&NameCheck<'check, 'contract, 'account>>;
    pub fn form(&self) -> Option<&CheckFinding<'contract, 'account>>;
    pub fn body(&self) -> Option<&CheckFinding<'contract, 'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Caveat (Leaf provider join)** · `cav:composition:candidates-leaf-join` `prepare_leaf` is partially frozen in its admission of alternatives and expected followed value: the prepared contract supplies the declared `NameType`, while the standard scalar descriptor supplies branch and child-contract parameters (`dec:composition:foundation-reference-type-provider`), (`alg:composition:mechanisms-leaf-read`). Gap: the provider reader through which `prepare_leaf` obtains those alternatives and the expected child contract at the prepared position. (`def:composition:mechanisms-leaf-context`) fixes what the context retains, while the selected-root guide lends only the declared `NameType` and authoritative position through `declared_name_type`; the selected-root provider's position metadata owns that reader, as it owns the name-type association (`dec:composition:foundation-reference-type-provider`). Unresolved: the provider-backed borrowed constructor of the retained subject over the named child's exact payload. Settles with (`open:composition:naming-integration`). `read_reference` already obtains and resolves the declared type through the prepared position, so no second typed-reference constructor or position map is required (`sig:composition:naming-carriers`). `LeafContext` and `LeafView` borrow prepared and input backing; neither owns a closing lease. A generic tag or byte string outside an admitted scalar position does not construct a leaf (`rule:composition:name-only-reference`), (`rule:composition:wire-leaf-carriage-and-position-checks`).

**Signature (Candidate and independent evidence)** · `sig:composition:candidates-check` `Candidate` borrows complete immutable material, its origin and optional supplied contract evidence. Its material kind distinguishes an encoded CBOR item from raw UTF-8 source, with no tag-24 or CBOR text head added to raw source. `check_candidate` consumes the resolved expected name and checks only requested dimensions; an unsupported procedure has no fabricated flag. A name match produces naming's `CheckedSubject` but no body witness; a body witness requires the existing `bind_subject` route after applicable form and contract checks (`def:composition:mechanisms-material`), (`sig:composition:mechanisms-candidate-check`), (`rule:composition:reference-outcomes`).

```rust
// Declared in crate::composition::candidate; callers write pn_document::composition::Candidate.
pub enum CandidateKind { EncodedItem, RawUtf8Source }
pub struct Candidate<'input, 'contract> {
    // The retained subject carries the acquisition occurrence and any supplied checked view.
    subject: &'input RetainedSubject<'input, 'contract>,
    kind: CandidateKind,
}
impl<'input, 'contract> Candidate<'input, 'contract> {
    pub fn from_retained(subject: &'input RetainedSubject<'input, 'contract>, kind: CandidateKind) -> Self;
    pub fn subject(&self) -> &RetainedSubject<'input, 'contract>;
    pub fn kind(&self) -> CandidateKind;
}
pub enum CandidateRequest<'name, 'contract, 'support> {
    Resolved { expected: &'name ResolvedName<'name, 'support>, checks: RequestedChecks },
    Positioned { reference: &'name TypedReference<'name, 'contract, 'support>, checks: RequestedChecks },
}
pub struct RequestedChecks { pub declaration: bool, pub profile: bool, pub body: bool }
pub enum CandidateNameEvidence<'check, 'contract, 'account> {
    Verified(CheckedSubject<'check, 'contract, 'account>),
    HashMismatch(NameCheck<'check, 'contract, 'account>),
    EvidenceUnavailable { capability: &'static str },
    NotExamined,
}
pub struct CandidateEvidence<'check, 'contract, 'account> {
    pub name: CandidateNameEvidence<'check, 'contract, 'account>,
    pub declaration: Option<CheckFinding<'contract, 'account>>,
    pub profile: Option<CheckFinding<'contract, 'account>>,
    pub body: Option<CheckFinding<'contract, 'account>>,
    // Complete material location and occurrence are retained privately.
}
impl<'check, 'contract, 'account> CandidateEvidence<'check, 'contract, 'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub enum CheckFinding<'contract, 'account> {
    Holds,
    Refused(crate::evaluation::CheckFailure<'contract, 'static, 'account>),
    Unavailable { capability: &'static str },
}
pub fn check_candidate<'check, 'contract, 'support, 'account>(
    request: CandidateRequest<'check, 'contract, 'support>,
    candidate: &'check Candidate<'check, 'contract>, lane: &Lane<'account>,
) -> Result<CandidateEvidence<'check, 'contract, 'account>, OperationFailure>;
```

**Caveat (Candidate retention join)** · `cav:composition:candidates-retained-subject` `Candidate` and `from_retained` are frozen borrowed views and own no close authority. The names guide supplies `RetainedSubject::borrow_candidate` and `take_candidate` with provider carrier types partially frozen; this guide consumes the borrowed route for local checking (`sig:composition:declared-names-subject-constructors`). Unresolved: concrete candidate provider backing and the readers of retained origin, complete bytes and checked view needed to construct `NameMatched` and compare retained subjects. Settles with (`open:composition:naming-integration`). A standalone encoded name resolves through naming support before a request is formed; unknown support gives the unsupported outcome with no flag before acquisition (`dec:composition:mechanisms-candidate-outcomes`). A returned `NameCheck` borrows the already resolved expected name and retained subject. `EvidenceUnavailable` remains outside completed reference findings; a malformed input, exhausted allowance or ended action remains an operation failure (`dec:composition:mechanisms-findings`), (`def:execution:account-action-ending`).

**Caveat (Partial-owner failure carrier)** · `cav:composition:candidates-failure-carrier` A failure after a retained reservation is acquired must return the original cause together with its partial owner, whose consuming close can retain a pending or failed settlement (`sig:execution:account-retained-return-interface`). Gap: the lossless failure carrier for `check_inserted`, `check_candidate`, `CandidateAccumulator::new`, `Following::new`, `read_bundle`, `check_inventory` and `BundleDocumentV0::read`, whose displayed `OperationFailure` result cannot carry that owner. (`sig:execution:account-retained-return-interface`) fixes its shape and leaves its Rust name to this guide, which does not render it while the Composition design still displays a plain `OperationFailure` for these operations; that design reconciles its displays with the partial-owner binding before this guide names the carrier (`sig:composition:mechanisms-candidate-check`), (`sig:composition:mechanisms-inventory`), (`dec:transport:component-guide-boundary`). Gap: the same carrier for a substituted lane at `CandidateAccumulator::push` and `finish` and at `Following::advance` and `supply`, and for a used or foreign ticket at `supply`. A substituted lane is the Unsupported `account-lane` capability mismatch, which leaves the cursor and all custody unchanged with no charge or latch; `StoppedRetrieval` holds a latched `Stop` and carries neither refusal (`dec:execution:account-capability-identity`). Each listed result is a partial freeze in its failure carrier; the caller retains its original input on refusal, and no implementation discards an unsettled partial owner.

**Signature (Accumulator and terminal results)** · `sig:composition:candidates-results` `NameMatched` owns a completed `CheckedSubject` and retains its occurrence. The accumulator retains the resolved request and source scope, owns occurrence findings and matched representatives, and selects its branch once from the declaration. `push` consumes the cursor and returns either its successor or a stopped owner; the candidate remains with the caller on refusal. An occurrence record exposes the completed name result, flag and origin, plus whether comparison completed and the optional representative index; it does not duplicate a representative's `CheckedSubject`. `finish` consumes the cursor after explicit enumeration end. Complete and stopped results carry their borrowed account lifetime and original reservation authority independently of the shorter lane loan; consuming `close` returns the owner itself on unsettled release, with its cause available through `close_failure` (`dec:composition:naming-result-shape`), (`sig:composition:mechanisms-results`), (`dec:execution:account-retained-binding`), (`sig:execution:account-retained-return-interface`).

```rust
// Declared in crate::composition::candidate; callers write pn_document::composition::NameMatched.
pub struct NameMatched<'check, 'contract, 'account> {
    subject: CheckedSubject<'check, 'contract, 'account>,
    origin: &'check SubjectOrigin<'check>,
}
impl<'check, 'contract, 'account> NameMatched<'check, 'contract, 'account> {
    pub fn subject(&self) -> &CheckedSubject<'check, 'contract, 'account>;
    pub fn origin(&self) -> &SubjectOrigin<'check>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct CompleteSet<'account, T> {
    /* private ordered members, occurrence records and original reservation authority */
    _retained: core::marker::PhantomData<&'account ()>,
}
impl<'account, T> CompleteSet<'account, T> {
    pub fn as_slice(&self) -> &[T];
}
impl<'check, 'contract, 'account> CompleteSet<'account, NameMatched<'check, 'contract, 'account>> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub enum CompleteRetrieval<'check, 'contract, 'account> {
    Unique(Option<NameMatched<'check, 'contract, 'account>>),
    Matches(CompleteSet<'account, NameMatched<'check, 'contract, 'account>>),
}
impl<'check, 'contract, 'account> CompleteRetrieval<'check, 'contract, 'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct OccurrenceFinding<'check> {
    /* private expected name, origin, completed name result and flag, comparison state, optional representative */
    _retained: core::marker::PhantomData<&'check ()>,
}
impl<'check> OccurrenceFinding<'check> {
    pub fn expected(&self) -> &ResolvedName<'check, 'check>;
    pub fn origin(&self) -> &SubjectOrigin<'check>;
    pub fn name(&self) -> Option<CheckResult>;
    pub fn claims_uniqueness(&self) -> Option<bool>;
    pub fn comparison_complete(&self) -> bool;
    pub fn representative_index(&self) -> Option<&Count>;
}
pub struct StoppedRetrieval<'check, 'contract, 'account> {
    pub failure: Stop<'account>,
    /* completed findings, partial matches and retained reservation authority */
    _retained: core::marker::PhantomData<(&'check (), &'contract (), &'account ())>,
}
impl<'check, 'contract, 'account> StoppedRetrieval<'check, 'contract, 'account> {
    pub fn partial_matches(&self) -> &[NameMatched<'check, 'contract, 'account>];
    pub fn occurrences(&self) -> &[OccurrenceFinding<'check>];
    pub fn occurrence_count(&self) -> &Count;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct CandidateAccumulator<'check, 'contract, 'support, 'account> {
    /* private resolved request, source scope, occurrences, representatives, end state */
    _retained: core::marker::PhantomData<(&'check (), &'contract (), &'support (), &'account ())>,
}
impl<'check, 'contract, 'support, 'account> CandidateAccumulator<'check, 'contract, 'support, 'account> {
    pub fn new(request: &'check ResolvedName<'check, 'support>, scope: SourceScope<'check>, lane: &Lane<'account>)
        -> Result<Self, OperationFailure>;
    pub fn push(self, candidate: &'check Candidate<'check, 'contract>, lane: &Lane<'account>)
        -> Result<Self, StoppedRetrieval<'check, 'contract, 'account>>;
    pub fn occurrences(&self) -> &[OccurrenceFinding<'check>];
    pub fn finish(self, end: EnumerationEnd, lane: &Lane<'account>)
        -> Result<CompleteRetrieval<'check, 'contract, 'account>, StoppedRetrieval<'check, 'contract, 'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct SourceScope<'a> { /* caller-selected source identity, not a discovery rule */ _private: core::marker::PhantomData<&'a ()> }
impl<'a> SourceScope<'a> {
    pub fn selected(identity: &'a str) -> Self;
    pub fn identity(&self) -> &'a str;
}
pub struct EnumerationEnd { /* minted only for an explicitly ended supplied collection or terminal source reply */ }
impl EnumerationEnd {
    pub fn supplied(scope: &SourceScope<'_>) -> Self;
}
```

**Argument (Matching and stop ownership)** · `arg:composition:candidates-merge` Every completed matching reading passes through `compare_encounter` before merge. Under true, equal complete bytes coalesce while distinct matching bytes panic in debug and release; the panic is never converted to `StoppedRetrieval`. Under false, direct comparisons against representatives build a set and retain duplicate occurrence findings. Empty and singleton false branches remain `Matches`, and a stopped comparison retains its name finding outside the set. `finish` checks that `EnumerationEnd` belongs to its selected `SourceScope`. A page size, first match, empty reply or deadline cannot mint that end; only the selected source's explicit terminal reply or a caller's finite supplied collection end can. No result claims discovery outside its selected scope (`alg:composition:mechanisms-encounter`), (`alg:composition:mechanisms-set`), (`dec:composition:mechanisms-enumeration-end`).

**Signature (Explicit following)** · `sig:composition:candidates-following` `FollowRequest` retains the resolved name, applicable context, selected source and finite action contract. `Following` owns the accumulator and outstanding state; `CallTicket` is noncopyable, binds one logical invocation to the selected lane identity and permits one reply. `advance` performs one finite local transition, requests one invocation, completes or stops. `supply` accepts the matching ticket and a complete logical candidate page whose backing lasts for the returned borrowed result; a returned continuation is another semantic invocation on a later `advance`. A callback invocation spends its permit once, even if it returns failure. An admitted source realizes logical pages through its source port; host fragments and polling do not choose another call or charge. Supplying the ticket is the Retrieval call-result site of (`dec:execution:engine-poll-cost`), bounded by (`dec:execution:engine-action-bounds`); the ticket's state occupies that dependency's return position under (`dec:execution:engine-logical-storage`) without a second reservation, and an operational ending transfers the pending future, ticket, backing and closing leases to the stopped owner of (`sig:execution:engine-settlement`) (`def:composition:mechanisms-follow-scope`), (`sig:composition:mechanisms-follow`), (`alg:composition:mechanisms-follow`), (`dec:execution:account-logical-delivery`).

```rust
// Declared in crate::composition::following; callers write pn_document::composition::Following.
pub struct FollowRequest<'name, 'contract, 'support> {
    /* resolved name, optional position, source binding and finite source contract */
    _retained: core::marker::PhantomData<(&'name (), &'contract (), &'support ())>,
}
impl<'name, 'contract, 'support> FollowRequest<'name, 'contract, 'support> {
    pub fn new(expected: &'name ResolvedName<'name, 'support>,
        position: Option<&'contract LeafContext<'contract, 'support>>,
        source: SourceScope<'name>, finite: FiniteEnumeration, lane: &Lane<'_>)
        -> Result<Self, OperationFailure>;
}
pub struct FiniteEnumeration { /* private caller-selected enumeration contract */ }
impl FiniteEnumeration {
    pub fn selected() -> Self;
}
pub struct Following<'check, 'contract, 'support, 'account> { /* private accumulator, state and retained authority */ }
pub struct CallTicket<'check, 'account> { /* private one-use invocation, lane identity and prepaid call */ _retained: core::marker::PhantomData<(&'check (), &'account ())> }
impl<'check, 'account> CallTicket<'check, 'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub enum PageEnd<'scope> { End, Continue(&'scope [u8]) }
pub struct CandidatePage<'page, 'contract, 'scope> {
    pub candidates: &'page [Candidate<'page, 'contract>],
    pub end: PageEnd<'scope>,
}
pub enum FollowAdvance<'check, 'contract, 'account> {
    More,
    Call(CallTicket<'check, 'account>),
    Complete(CompleteRetrieval<'check, 'contract, 'account>),
}
impl<'check, 'contract, 'support, 'account> Following<'check, 'contract, 'support, 'account> {
    pub fn new(request: FollowRequest<'check, 'contract, 'support>, lane: &Lane<'account>)
        -> Result<Self, OperationFailure>;
    pub fn advance(&mut self, lane: &Lane<'account>)
        -> Result<FollowAdvance<'check, 'contract, 'account>, StoppedRetrieval<'check, 'contract, 'account>>;
    pub fn supply<'scope>(&mut self, ticket: &mut CallTicket<'check, 'account>,
        reply: Result<CandidatePage<'check, 'contract, 'scope>, OperationFailure>, lane: &Lane<'account>)
        -> Result<FollowAdvance<'check, 'contract, 'account>, StoppedRetrieval<'check, 'contract, 'account>>;
    pub fn stop(self, cause: Stop<'account>) -> StoppedRetrieval<'check, 'contract, 'account>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Caveat (Follow retention and stopping)** · `cav:composition:candidates-follow-open` One `advance` admits at most one call and one reply dependency; suspension and resumption each cost 4 W plus administration at that site, regardless of immediate or pending readiness (`dec:execution:account-logical-suspension`). `FiniteEnumeration::selected` selects the finite per-action interface; an explicitly unbounded allowance may still permit infinitely many *distinct* `advance` actions, each charged separately (`dec:composition:mechanisms-enumeration-end`), (`rule:execution:finite-repetition-per-action`). `supply`'s shown borrowed page requires its producer to keep page and candidate backing until the result and all retained checks close. Gap: the retained form and charge of a returned `PageEnd::Continue` token. Its `'scope` borrow ends with `supply`, while the next invocation follows on a later `advance`, so `Following` keeps those bytes; no collection formula prices that retention, and the Composition design supplies it beside its record formulas (`dec:composition:mechanisms-collection-storage`), (`arg:composition:mechanisms-continuation-input`). Unresolved: promotion of an expiring source page into an owned retained subject and the concrete source provider carrier. Settles with (`open:composition:naming-integration`) and (`open:execution:account-owned-promotion`). A pending ticket retains its source ownership until reply or explicit settlement; a late reply cannot create completion. Gap: the stopped owner that receives a pending future, ticket, backing and closing leases on an operational ending, and the return-position storage the ticket occupies; the GraphQL engine design fixes them and its guide renders them (`sig:execution:engine-settlement`), (`dec:execution:engine-logical-storage`). `stop` retains the first cause, including `ActionEnded`, plus completed findings and prepaid close authority. Once an allowance refuses under an account, no further productive work or resolver call starts in any of its lanes; another account remains independent (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`). Drop alone is not successful close (`dec:execution:account-retained-binding`).

**Argument (Ticket capability identity)** · `arg:composition:candidates-ticket-identity` A ticket stores `LaneIdentity<'account>` and its outstanding occurrence; `supply` checks that identity against the selected lane and pending ticket before a productive admission. A foreign lane receives the `account-lane` capability refusal of (`dec:execution:account-capability-identity`), and a stale ticket is refused before admission in the same way, leaving ticket and page backing with their callers and all custody unchanged, without another call charge or exhaustion latch. The account guide renders `Lane::identity`, `LaneIdentity` and `LaneIdentity::matches` beside `Lane` (`listing:execution:allowance-guide-capability-proposal`), from which a ticket stores its identity. One accepted reply marks the mutable ticket used and transfers its prepaid authority to the follow owner; the ticket grants no second reply. An account refusal elsewhere in the same account prevents new reply processing, while already reserved finite settlement remains available. A separately selected account is unaffected (`sig:composition:mechanisms-follow`), (`dec:execution:account-capability-identity`), (`rule:execution:no-calls-after-exhaustion`).

**Signature (Bundle view and scoped inventory)** · `sig:composition:candidates-inventory` `BundleView` retains the finite required and deferred lists, raw mode, member occurrences, complete input, selected naming support and borrowed account authority. It names no `pn-envelope` type. `read_bundle` accepts the immutable support table for fixed library reference types, allowing `check_inventory` to use the resolved entries retained in the view (`dec:composition:naming-support`), (`dec:composition:naming-library-positions`). `check_inventory` examines only supplied bytes and the selected scope; findings distinguish declared, advertised and checked presence. Raw mode carriage is frozen, while semantic mode reading and completed writing remain unresolved (`def:composition:mechanisms-bundle-view`), (`sig:composition:mechanisms-inventory`), (`open:composition:mechanisms-inventory-mode`).

```rust
// Declared in crate::composition::inventory; callers write pn_document::composition::BundleView.
pub struct BundleView<'input, 'contract, 'account> {
    /* owns ReadView<'input>; retains support, declarations, mode, occurrences and authority */
    _retained: core::marker::PhantomData<(&'input (), &'contract (), &'account ())>,
}
impl<'input, 'contract, 'account> BundleView<'input, 'contract, 'account> {
    pub fn mode(&self) -> u8;
    pub fn required_len(&self) -> &Count;
    pub fn deferred_len(&self) -> &Count;
    pub fn member_len(&self) -> &Count;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct InventoryScope<'a> { /* explicit finite positions to inspect */ _retained: core::marker::PhantomData<&'a ()> }
impl<'a> InventoryScope<'a> {
    pub fn selected(paths: &'a [ContractPath]) -> Self;
}
pub struct InventoryChecks { pub name: bool, pub form: bool, pub body: bool }
pub struct InventoryEvidence<'input, 'contract, 'account> {
    /* private declarations, advertised and checked occurrences, unavailable findings, scope */
    _retained: core::marker::PhantomData<(&'input (), &'contract (), &'account ())>,
}
impl<'input, 'contract, 'account> InventoryEvidence<'input, 'contract, 'account> {
    pub fn required_count(&self) -> &Count;
    pub fn advertised_count(&self) -> &Count;
    pub fn checked_count(&self) -> &Count;
    pub fn scope_complete(&self) -> bool;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub fn read_bundle<'input, 'contract, 'account>(
    input: ReadView<'input>, contract: &'contract PreparedContract<'contract>,
    support: &'contract Support<'contract>, lane: &Lane<'account>,
) -> Result<BundleView<'input, 'contract, 'account>, OperationFailure>;
pub fn check_inventory<'input, 'contract, 'account>(
    bundle: &BundleView<'input, 'contract, 'account>, scope: InventoryScope<'_>,
    selected_checks: InventoryChecks, lane: &Lane<'account>,
) -> Result<InventoryEvidence<'input, 'contract, 'account>, OperationFailure>;
```

**Caveat (Inventory mode)** · `cav:composition:candidates-bundle-open` Unresolved: the meanings of completeness modes 0 and 1 for semantic inventory reading and completed bundle writing. Settles with (`open:composition:mechanisms-inventory-mode`). `BundleView::mode` therefore reports the raw admitted value without assigning a completion claim. A member's label alone is advertised presence, not a checked match; required identities compare complete name type and digest, deferred identities form a subset of required, and unrelated extra members are permitted. Every occurrence advertising a required identity must be checked before complete evidence; the first matching member cannot hide a later collision (`dec:composition:mechanisms-inventory-keys`), (`alg:composition:mechanisms-inventory-check`).

**Signature (Envelope wrapper)** · `sig:composition:candidates-envelope` `pn-envelope` owns the standalone wrapper in private `bundle.rs` and re-exports `BundleDocumentV0` at its root under `naming`. The wrapper retains exact input, the document `BundleView` and borrowed account authority, using the standalone framing helper supplied by the typed document boundary. Its edition is `[0,0,0]`, kind and namespace are `.bundle`, framing is faithful by default, and `.det` applies only to its own framing. It does not reinterpret a tag-24 child or raw source (`def:composition:wire-bundle-and-completeness-forms`), (`listing:transport:wire-bundle-cddl`), (`dec:composition:mechanisms-owners`), (`dec:transport:stable-identities`).

```rust
// Declared in crate::bundle; re-exported at pn_envelope's root.
use pn_cbor_serde::account::{Lane, OperationFailure, Stop};
pub struct BundleDocumentV0<'input, 'contract, 'account> {
    view: pn_document::composition::BundleView<'input, 'contract, 'account>,
    /* exact standalone input and checked head retained privately */
}
impl<'input, 'contract, 'account> BundleDocumentV0<'input, 'contract, 'account> {
    pub fn read(input: &'input [u8], contract: &'contract pn_document::evaluation::PreparedContract<'contract>,
        support: &'contract pn_document::Support<'contract>, lane: &Lane<'account>) -> Result<Self, OperationFailure>;
    pub fn view(&self) -> &pn_document::composition::BundleView<'input, 'contract, 'account>;
    pub fn write<S: ?Sized>(&self, sink: &mut S, lane: &Lane<'account>)
        -> Result<WrittenBundle, OperationFailure>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct WrittenBundle { /* private completion token */ }
```

**Caveat (Envelope partial freezes)** · `cav:composition:candidates-envelope-joins` Gap: the standalone framing helper and its failure carrier. The contract-documents guide declares them in private `pn_envelope::standalone` under (`sig:documents:admission-contract-operations`), with the `ContractCarrierFailure<'account>` carrier; this wrapper consumes that helper at its provider interface and does not implement a second framing writer. Gap: the typed declaring form used to check the bundle body, which the document admission runtime's guide renders under (`sig:documents:admission-runtime`). `BundleDocumentV0::read` is partially frozen because the shown `OperationFailure` cannot carry every contract, codec and check refusal of that helper. Unresolved: the admitted external sink type and its returned failure, whose prefix boundary (`def:adapters:sink-failure`) fixes. Settles with (`open:cbor:native-values-adapter-readiness`). `S` marks the unresolved sink role, not an output trait; `write` is partially frozen until the sink provider fixes it. Delivery repetition is limited per logical action by the admitted sink's finite attempts contract (`def:execution:account-delivery-attempts`). Only successful sink finish yields `WrittenBundle`; an accepted prefix on failure does not (`alg:composition:mechanisms-bundle-write`). Owned return without the borrowed account lifetime waits for (`open:execution:account-owned-promotion`).

**Table (Declaration status)** · `tab:composition:candidates-status` Frozen declarations render the cited design or its delegated spelling; a partial freeze retains only the stated name, parameter roles and order and result class until its join settles (`dec:transport:component-guide-boundary`), (`rule:practice:development-order`).

|Declaration|Status and ground|
|-----------|-----------------|
|`pn_document::composition`|Frozen; (`impl:composition:mechanisms-change`).|
|`LeafContext`, `prepare_leaf`|Partial freeze of admitted alternatives and child-contract carrier; (`def:composition:mechanisms-leaf-context`).|
|`LeafView`, `read_leaf`|Frozen borrowed structural view and selected-lane reader; (`sig:composition:mechanisms-leaf-view`).|
|`InsertedEvidence` and its readers and close|Frozen borrowed findings and close; (`dec:composition:mechanisms-child-checks`), (`sig:execution:account-retained-return-interface`).|
|`check_inserted`|Partial freeze of failure carrier after retained acquisition; (`cav:composition:candidates-failure-carrier`).|
|`CandidateKind`, `Candidate`, `Candidate::from_retained`, `Candidate::subject`, `Candidate::kind`|Frozen borrowed material roles; (`def:composition:mechanisms-material`).|
|`CandidateRequest`, `RequestedChecks`, `CandidateNameEvidence`, `CandidateEvidence`, `CheckFinding` and their closes|Frozen independent candidate findings; (`sig:composition:mechanisms-candidate-check`), (`dec:composition:mechanisms-findings`).|
|`check_candidate`|Partial freeze of failure carrier after retained acquisition; (`cav:composition:candidates-failure-carrier`).|
|`NameMatched`, `CompleteSet`, `CompleteRetrieval`, `StoppedRetrieval`, `OccurrenceFinding` and their readers and closes|Frozen borrowed account binding, occurrence evidence and flag-shaped result; (`sig:composition:mechanisms-results`), (`dec:execution:account-retained-binding`).|
|`CandidateAccumulator`, its readers and close, and the success results of `push` and `finish`|Frozen borrowed owner and serial accumulator; (`def:composition:mechanisms-accumulator`), (`sig:composition:mechanisms-results`).|
|`CandidateAccumulator::new`|Partial freeze of failure carrier after retained acquisition; (`cav:composition:candidates-failure-carrier`).|
|`SourceScope`, `EnumerationEnd`, `FiniteEnumeration`, `FollowRequest` and their constructors|Frozen explicit scope and finite action selection; (`def:composition:mechanisms-follow-scope`), (`dec:composition:mechanisms-enumeration-end`).|
|`Following`, `CallTicket`, `PageEnd`, `CandidatePage`, `FollowAdvance`, `stop` and closes|Frozen one-call ticket, borrowed page and stopped ownership; (`sig:composition:mechanisms-follow`), (`alg:composition:mechanisms-follow`).|
|`Following::new`|Partial freeze of failure carrier after retained acquisition; (`cav:composition:candidates-failure-carrier`).|
|`Following::advance`, `CandidateAccumulator::push` and `CandidateAccumulator::finish`|Partial freeze of the failure carrier for a substituted lane; (`cav:composition:candidates-failure-carrier`), (`dec:execution:account-capability-identity`).|
|`Following::supply`|Partial freeze of owned page transfer, continuation retention and the failure carrier for a substituted lane or used ticket; (`open:composition:naming-integration`), (`open:execution:account-owned-promotion`), (`cav:composition:candidates-failure-carrier`).|
|Iterative exploration helper|Gap: this guide has not rendered its public carrier and method signatures; (`dec:composition:mechanisms-graph`), (`dec:transport:component-guide-boundary`).|
|`BundleView`, its readers and close, `InventoryScope`, `InventoryChecks`|Frozen raw carriage, support binding and borrowed ownership, with the account lifetime of the borrowed binding; (`def:composition:mechanisms-bundle-view`), (`dec:composition:naming-support`), (`sig:execution:account-retained-return-interface`).|
|`read_bundle`|Partial freeze of failure carrier after retained acquisition; (`cav:composition:candidates-failure-carrier`).|
|`InventoryEvidence`, its readers and close|Partial freeze of semantic mode findings; (`open:composition:mechanisms-inventory-mode`).|
|`check_inventory`|Partial freeze of mode findings and partial-owner failure carrier; (`open:composition:mechanisms-inventory-mode`), (`cav:composition:candidates-failure-carrier`).|
|`pn_envelope::BundleDocumentV0`, `WrittenBundle`, `view` and close|Frozen edition-zero wrapper and completion token; (`def:composition:wire-bundle-and-completeness-forms`).|
|`BundleDocumentV0::read`|Partial freeze of declaring helper and failure carrier; (`sig:documents:admission-contract-operations`), (`sig:documents:admission-runtime`).|
|`BundleDocumentV0::write`|Partial freeze of admitted sink and failure carrier; (`open:cbor:native-values-adapter-readiness`), (`def:adapters:sink-failure`).|

## Wire and construction · `sec:composition:candidates-wire`

**Argument (Leaf encoding)** · `arg:composition:candidates-leaf-wire` At an admitted leaf position, tag 60000 contains `[0, value]` or `[1, digest, tag 24 encoded child]`; tag 60001 contains only the digest. The tags are provisional design values, not public allocations. The writer emits the chosen discriminator through the enclosing codec, copies a named child's exact encoded bytes into tag 24 and retains its source until the last byte is consumed. The child is checked under its own form and body contract; the parent's profile proves neither. An unnamed nested value gains no persistent name. Changing an insertion to a reference is a newly encoded parent, not a size optimization (`listing:transport:wire-document-leaf-cddl`), (`alg:composition:mechanisms-leaf-write`), (`open:transport:insertion-discriminator`).

**Argument (Bundle framing)** · `arg:composition:candidates-bundle-wire` A bundle body has closed keys 0 for completeness and 1 for members. Completeness has closed keys 0 for mode, 1 for required and 2 for deferred identities. Member discriminator 0 carries a typed library document reference and a tag-24 encoded item; discriminator 1 carries a typed library blob reference and raw UTF-8 SDL or operation source. Reject duplicate metadata keys, unknown fields, wrong discriminator shape and a raw source carried as tag 24. Preserve list order and duplicate array occurrences as evidence; do not impose an unrelated array-element uniqueness rule. A deterministic standalone framing checks its own profile while preserving every named child byte. Completion waits on the mode decision and all required checks (`listing:transport:wire-bundle-cddl`), (`rule:composition:wire-bundle-member-carriage`), (`alg:composition:mechanisms-bundle-write`).

**Argument (Exact association is separate)** · `arg:composition:candidates-association` A general bundle may carry unrelated members. A caller whose referring contract requires an exact supplied set passes selected complete bindings to `associate_exact`; its missing, wrong, duplicate and extra findings remain distinct from inventory findings and the four standard reference outcomes. That facility acquires nothing. Gap: the exact `BoundSubject` and `associate_exact` signatures consumed here. The external-correspondence guide declares `BoundSubject` under (`sig:composition:foundation-binding-interface`), and the supplied-association guide declares `associate_exact` under (`sig:composition:foundation-association-interface`) (`dec:composition:mechanisms-exact-association`).

## Source and accounting recipe · `sec:composition:candidates-recipe`

**Procedure (Leaf and candidate files)** · `alg:composition:candidates-leaf-recipe` `leaf.rs` reads the checked position and discriminator, resolves support before digest-width validation, and retains the containing `ReadView` and `ContractPath`. It reads tag 24 as an encoded item with exactly one complete child under the selected child contract; it does not decode and re-encode that item to check its name. `candidate.rs` prepares a retained subject from exact bytes and origin through the names provider, runs the selected name reading, then records declaration, profile and body results separately. An unknown procedure, algorithm or required profile gives unsupported with null flag before a completed name check. A known implementation lacking admission evidence yields `EvidenceUnavailable`; malformed carriage and operational stops never become an extra reference status (`alg:composition:mechanisms-leaf-read`), (`dec:composition:mechanisms-candidate-outcomes`).

**Procedure (Accumulator file)** · `alg:composition:candidates-accumulator-recipe` Select the branch from the resolved declaration once. For every supplied candidate, append occurrence evidence before its source can invalidate backing, complete its name reading, and pass a match through the naming encounter gate. Under true keep at most one compared representative; under false search members in first-encounter order and append only after every required comparison is unequal. A comparison refusal leaves the new occurrence marked unfinished and outside the set. `finish` requires explicit end, then transfers the retained subject, origin and reservations into `NameMatched` results. A complete empty result means missing only within its source scope (`def:composition:mechanisms-accumulator`), (`alg:composition:mechanisms-encounter`), (`sig:composition:mechanisms-results`).

**Procedure (Following file)** · `alg:composition:candidates-follow-recipe` `following.rs` retains one state for local work, an outstanding ticket, reply processing, completion or stop. `advance` admits one resolver invocation before yielding its ticket. `supply` rejects a stale, repeated or wrong-lane ticket and processes a complete borrowed page in candidate order. A continuation supplies the logical input to a later explicit `advance`; no implicit follow of references found in candidates occurs. Returned source failure stops without substitution or retry. A pending owner retains its ticket and backing until reply or explicit settlement; neither cancellation nor drop claims completion (`alg:composition:mechanisms-follow`), (`arg:composition:mechanisms-continuation-input`), (`dec:composition:mechanisms-closing`).

**Procedure (Inventory and envelope files)** · `alg:composition:candidates-inventory-recipe` `inventory.rs` parses the finite lists and members, indexes required identities by complete resolved type and digest with accounted comparisons and actual-element backing, checks deferred-subset membership, and scans every advertised required occurrence. It records declared, advertised, name-matched and checked states separately. It never fetches a missing member or substitutes a current SDL for recorded bytes. `pn-envelope` validates the standalone head, delegates body reading to `pn-document`, and writes only after the wrapper's source and selected checks complete. A failed sink may have an accepted prefix but cannot return a completed wrapper. A fetched supplement creates another bundle value instead of mutating the received declaration (`sig:composition:mechanisms-inventory`), (`dec:composition:mechanisms-record-coverage`), (`alg:composition:mechanisms-bundle-write`).

**Argument (One logical schedule)** · `arg:composition:candidates-account` Pass the selected lane through support lookup, structural inspection, naming, enumeration, comparison, retention and output. Each primitive is admitted before its action, split into 1,024-octet logical blocks where prescribed, and given one sequential administrative charge; counter growth uses the same lane state. A composed call concatenates its providers' traces without another wrapper charge. The admitted hash session owns its quote. Charges and capacities use requested logical content, never host delivery partitions, physical pages, caches, native sizes, leftover capacity or process state. A returned allocation failure remains `HostResourceFailure` under an unbounded allowance. An exact ceiling permits the action that reaches it; only a request exceeding it refuses, and the refusal stops productive work under that account's lanes (`dec:execution:account-operation-traces`), (`dec:execution:account-admission-spend`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Algorithm (Local primitive sequence)** · `alg:composition:candidates-local-trace` At an admitted leaf, enter the selected structural alternative (one 4 W event), use the native checked view's own trace for its tag, discriminator, digest and payload, invoke the prepared-position lookup and naming resolution at their owners, then exit (one 1 W event); no second payload scan or hash charge is added here. For a supplied candidate, enter its material-kind branch (4 W), invoke naming and requested independent checks in declaration, profile, body order, append its occurrence record, then exit (1 W). An unavailable requested dimension records its finding at that position and skips only that dimension's unperformed provider trace. For a matching occurrence, invoke `compare_encounter` once for a true-flag representative; for false, search representatives in first-encounter order by the logical lookup sequence, whose equality is the complete length-first retained-byte trace, and append one representative only on a miss. A mismatch appends no representative. On failure retain the completed prefix and unmerged occurrence. A borrowed `CandidatePage` prescribes no copy or page allocation of its own; its candidate sequence invokes these same per-occurrence traces in order. A requested owned materialization instead uses its provider's logical copy and transfer trace before page advancement. This is the ordered expansion of (`alg:composition:mechanisms-leaf-read`), (`sig:composition:mechanisms-candidate-check`), (`alg:composition:mechanisms-encounter`), (`alg:composition:mechanisms-set`), (`dec:execution:account-logical-lookup`), (`def:execution:account-logical-materialization`), (`tab:execution:account-primitive-charges`).

**Algorithm (Collection and inventory primitive sequence)** · `alg:composition:candidates-collection-trace` Construct each collection header as one resident logical allocation request for 128 bytes and its exact zero count as a separate four-byte natural reservation. Append each required distinct key, required or member occurrence, accumulator representative, occurrence finding or graph status as one 128-byte request, followed by four indexed writes to initialize its positions, one predecessor-link write or empty-header-head write, one header-tail write and one exact natural increment; the stored insertion ordinal has its own `4 * w(ordinal)` capacity. No spare logical capacity or copy of earlier records is prescribed. If an exact natural widens, request its full new `4 * w(x)` capacity before increment, copy the old limbs as one logical byte run, then release the old reservation. Borrowed paths add no slots; a newly owned path adds a 128-byte header and one 64-byte pair request per component, with two position writes per pair. Build the required index in list order by a lookup among prior distinct keys before each missing-key append; visit deferred keys in list order with lookup in the completed index; then visit distinct required keys in first-occurrence order, scanning the entire member list from index zero for each. After each member hit add `i+1` and continue, including the final length comparison, so later conflicts remain eligible. Each lookup uses exact natural length comparisons/additions, one indexed access per candidate, and the naming complete-key equality trace. Invoke member name reading and encounter only after its advertised occurrence has been reached. The header/record capacity is `128 * (h + r)`, owned path slots add `64 * p`, and each stored natural adds `4 * w(x)` logical bytes; for one empty collection the fixed header plus zero count is `128 + 4 = 132` logical bytes in two requests. All allocation starts, releases, indexed writes, natural operations and provider calls receive their common prices and sequential administration (`dec:composition:mechanisms-collection-storage`), (`alg:composition:mechanisms-inventory-check`), (`dec:composition:mechanisms-inventory-keys`), (`dec:execution:account-logical-lookup`), (`tab:execution:account-primitive-charges`).

**Algorithm (Following and graph trace)** · `alg:composition:candidates-follow-trace` A follow orders support preparation, one admitted 64 W resolver invocation and call-count increment, one 4 W suspension at its reply dependency, one 4 W resumption on a returned result, reply candidate processing, and only then another semantic invocation selected by a returned continuation. Each event also pays its own administration. A failed invocation keeps its call charge; an account refusal before invocation starts no call. An admitted source pull instead uses its provider's logical page dispatch and finite attempt trace. An explicitly requested finite batch of independent follows forks one child lane per request in supplied order under role `follow`, with membership fixed before the fork. A follow through an admitted source joins that batch only when its admission qualifies a session private to the call with no intended effect beyond its result and charge; a shared cursor, an acquisition that changes externally retained state or a follow with intended effects takes the serial sequence. A content continuation uses role `follow-content` in the same fork, and the parent joins every child before stating the outcome. Speculative work follows an as-if rule: an implementation may carry it out, skip it or abandon it only where the specified answer and account stay those of the prescribed question, and prescribed sibling actions keep their charges when a returned finding makes their results discardable. A graph exploration uses the explicit iterative status worklist and logical status lookup; completed eligible identity material is reused only at its prescribed occurrence, while a fresh request has the full preparation and call trace. Physical caches, task arrival and source fragments do not choose a cheaper occurrence (`alg:composition:mechanisms-follow`), (`dec:composition:mechanisms-follow-order`), (`dec:composition:mechanisms-graph`), (`alg:composition:mechanisms-cycles`), (`dec:execution:account-logical-suspension`), (`dec:execution:account-logical-reuse`).

**Algorithm (Elected graph search expansion)** · `alg:composition:candidates-graph-trace` For each elected worklist occurrence, append one 128-byte status record in caller order and retain it through pending, in-progress and completed states. On scheduling and on accepting its terminal result, search the entire current status sequence by occurrence ordinal using the default logical lookup, whose key equality is exact natural comparison; then charge one indexed status read, one fixed scalar comparison against the required prior state and one indexed status write for the transition. A true-flag reuse election searches prior worklist entries in order: each candidate receives one indexed status read and one fixed scalar completed-status comparison before any key comparison; only completed entries receive the full name-key equality trace, and the first eligible equal key ends the search. Pending and in-progress entries remain in the length and loop trace. A supplied non-unique completed-scope handle uses one occurrence lookup and completed-status test instead of name search. A fresh election uses full follow preparation, enumeration and checking even if physical backing is retained. Discovery of an un-elected reference adds no worklist entry or lookup. Closure requires the selected finite worklist entries to settle; a back edge to in-progress work grants no completed material (`alg:composition:mechanisms-cycles`), (`dec:composition:mechanisms-graph`), (`dec:execution:account-logical-lookup`), (`dec:composition:naming-key-equality`).

**Caveat (Exploration interface)** · `cav:composition:candidates-graph-interface` Gap: the public carrier and method signatures by which a caller supplies elected worklist occurrences, chooses fresh or completed-operand reuse and receives graph scope closure. (`dec:composition:mechanisms-graph`) decides that the helper is offered and (`alg:composition:mechanisms-cycles`) fixes its trace, while (`dec:transport:component-guide-boundary`) leaves its Rust spelling to this guide, which has not rendered it. The serial trace above is fixed for any supported exploration route; no automatic recursive follow, global registry or unpriced index is implied.

## Ownership and assertions · `sec:composition:candidates-ownership`

**Table (Terminal ownership)** · `tab:composition:candidates-terminal`

|Handle|Completion, refusal and drop|
|------|----------------------------|
|`LeafContext`, `LeafView`, `Candidate`|Borrow their prepared contract, support and complete input or retained subject; refusal leaves those providers with the caller. They own no separate close authority.|
|`InsertedEvidence`, `CandidateEvidence`, `NameMatched`|Borrow complete subject and contract backing and retain original account reservations for completed checks. Consuming `close` settles them; failed close returns the owner and its cause. A stopped body check grants no body witness.|
|`CandidateAccumulator`, `CompleteSet`, `CompleteRetrieval`, `StoppedRetrieval`|Own occurrence records, representatives and reservations under the originating account lifetime. Failure retains the completed prefix and first cause. Consuming `close` follows the retained-result checkpoint; drop alone settles no success or enumeration end.|
|`CallTicket`, `Following`|A ticket binds one invocation, source scope, lane identity and reply dependency. Only its matching reply or explicit settlement consumes it. Pending work retains its backing and close authority; a late reply or drop creates no completion.|
|`BundleView`, `InventoryEvidence`|Borrow exact enclosing bytes, support, contract and account authority; consuming `close` settles their own records. Declared presence, checked presence and scope completion remain separate.|
|`BundleDocumentV0`, `WrittenBundle`|The wrapper borrows the document view and account and closes by consuming itself. `WrittenBundle` is only a completed sink-finish token; a failed write may leave an accepted sink prefix but no token.|

**Argument (Closing checkpoints)** · `arg:composition:candidates-closing-checkpoints` Reserve finite release work before acquiring each composition collection record, workspace or source session. A child-local temporary reservation closes in acquisition-occurrence order after that child's final productive action and before child completion. A retained result carries its original borrowed reservation or closing lease across joins and closes in the requesting owner's receiving continuation after its productive joins, ordered by reservation occurrence before account finish. At that checkpoint, physical release outcome and logical settlement are separate: successful release spends the prepaid release, removes stored logical capacity and cancels unused credit in the prescribed order; a pending or failed release returns the same owner from `close`, preserving its cause and obligation. Drop alone is no completion signal, and early physical release does not change counters or move the checkpoint. A native owned payload's disposal remains with its native owner rather than a new composition destructor (`dec:composition:mechanisms-closing`), (`dec:execution:account-retained-binding`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-release-signals`), (`dec:execution:account-value-disposal`).

**Table (Assertions and controls)** · `tab:composition:candidates-assertions`

|Code region|Ground and predicate|Valid neighbour and broken control|
|-----------|--------------------|----------------------------------|
|Leaf and bundle readers|Check closed map keys and discriminators as ordinary input validation in all builds under (`rule:composition:wire-leaf-carriage-and-position-checks`) and (`listing:transport:wire-bundle-cddl`); private checked context never admits an unselected tag.|A selected tag parses; a generic tag at another position refuses without a panic.|
|Candidate encounter|The names provider asserts different complete bytes under one matching true-flag name in both release and debug (`rule:composition:release-enabled-uniqueness-assertion`). Composition never catches it.|Identical bytes coalesce; controlled distinct colliding bytes panic.|
|Accumulator completion|Private assertion: `EnumerationEnd` exists and no comparison is pending before constructing a complete result, enforcing (`inv:composition:retrieval-shape-follows-the-declared-flag`).|Explicit end releases zero matches; deliberately omit end after one match and obtain no complete result.|
|Inventory completion|Private assertion: each selected required occurrence has a terminal finding before complete evidence, enforcing (`inv:composition:availability-and-completeness-claims-remain-honest`).|An unrelated extra is permitted; stop during a later advertised occurrence and obtain no complete checked claim.|

## Focused evidence · `sec:composition:candidates-evidence`

**Table (Paths to cases)** · `tab:composition:candidates-cases` These are selected tests to build, not reports of executed code. Literal wire bytes and expected readings are independent of the operation under test; the package's `test-support` feature supplies owner-local account events and allocation plans (`def:testing:shared-events`), (`rule:testing:independent-expectations`).

|Case and home|Input and expected observation|Support and limit|
|-------------|------------------------------|-----------------|
|`leaf-exact-child` in `packages/document/tests/native.rs`|A tag-60000 named insertion with a legal non-shortest child head keeps the exact tag-24 payload after parent writing; altering one child byte preserves a mismatch rather than repairing it.|Literal bytes, account trace and zero resolver calls; a resident fixture proves only its supplied bytes.|
|`leaf-branches` in `packages/document/tests/native.rs`|Unnamed insertion, named insertion and reference select distinct arms; a generic tag outside the declared position refuses.|The scalar discriminator fixture supplies the valid neighbour; no implicit follow occurs.|
|`false-set` in `packages/document/tests/native.rs`|Empty, singleton and two distinct false-flag matches all return `Matches`; one repeated complete byte string with different delivery partitions coalesces but retains both occurrence findings.|Admitted controlled reading and independent complete-byte oracle.|
|`true-encounter` in `packages/document/tests/native.rs`|One matching representative followed by identical bytes completes; distinct colliding bytes panic in both gate and release selections.|Controlled collision reading; the release selection must enable `naming` rather than merely `hash-protocol`.|
|`follow-stop` in `packages/document/tests/native.rs`|An empty logical reply with a continuation selects another call; an empty host delivery selects none. Refusal before that call makes no call or complete set; a returned `ActionEnded` retains its distinct cause.|A one-use ticket counter and selected-lane snapshot distinguish invocation from reply processing; no external service is qualified.|
|`bundle-scope` in `packages/envelope/tests/declarations.rs`|Required A, deferred B, matching A and unrelated C retain their distinct declarations and findings; missing B and a wrong digest remain visible. Stop during a later advertised A yields no complete check.|Literal member bytes and selected scope; mode semantics await (`open:composition:mechanisms-inventory-mode`).|
|`bundle-output` in `packages/envelope/tests/declarations.rs`|Fault during final sink output leaves a prefix and no `WrittenBundle`; a successful faithful child remains byte-exact.|Admitted sink fault site and prepaid close trace; it does not prove an external backend.|

**Procedure (Code checks)** · `alg:composition:candidates-verification` On the built implementation, run from the repository root with its admitted nightly toolchain and offline locked graph: `cargo +nightly test -p pn-document --no-default-features --features naming,test-support --lib --tests --offline --locked --profile gate`, the corresponding `--release` selection, and `cargo +nightly test -p pn-envelope --no-default-features --features derive,naming --lib --tests --offline --locked --profile gate`; `derive` is required because `packages/envelope/tests/declarations.rs` compiles only under it. The package integration writer must add `test-support` only as the accepted non-default support feature, without making it part of `naming`. The operative full `ci/check.sh` entry and its actual selected graph remain required for a source change; this guide claims no command executed. Gate and release must both compile and run the true-flag panic control, and the final full entry must include both packages, their shared edits and the selected support contract (`dec:composition:mechanisms-entry`), (`rule:practice:documentation-verification`).

**Caveat (Evidence limits and backlog)** · `cav:composition:candidates-evidence-limits` A scripted supplier proves its selected pages, failure and call count, not the honesty or completeness of an external index. A resident sink proves accepted-prefix and close handling under that selected implementation, not every external backend. A broader test of adversarial page partition patterns could expose a hidden page-dependent charge; the focused empty, singleton, duplicate and fragmented cases compare equivalent logical work. The `pn-document` package owner may add that test when the source adapter's finite repetition contract is adopted or the page driver changes, using the existing testing backlog fields rather than a new harness (`def:testing:deferred-test`), (`cav:practice:mock-evidence`).

## Integration requests · `sec:composition:candidates-integration`

**Requirement (Exclusive implementation files)** · `req:composition:candidates-files` The composition change introduces `packages/document/src/composition.rs` and `packages/document/src/composition/{leaf,candidate,following,inventory}.rs`, plus `packages/envelope/src/bundle.rs`. `composition.rs` declares those four private leaves and re-exports their public items from the public parent. It adds no storage registry, second naming evaluator, second exact-association evaluator, GraphQL dependency or new package (`impl:composition:mechanisms-change`), (`dec:composition:mechanisms-owners`).

**Requirement (Package integration)** · `req:composition:candidates-package-integration` The `pn-document` package integration owner adds `#[cfg(feature = "naming")] pub mod composition;` in `packages/document/src/lib.rs`, without crate-root composition re-exports or public exposure of `name`, `binding` or `publication`. It retains the existing `naming = ["hash-protocol"]` selection and adds non-default `test-support = []` in `packages/document/Cargo.toml` only if its support owner has not supplied that feature. It joins focused cases in `packages/document/tests/native.rs` under `naming,test-support`. The `pn-envelope` integration owner adds private `mod bundle;` and `pub use bundle::{BundleDocumentV0, WrittenBundle};` behind `naming` in `packages/envelope/src/lib.rs`, joining bundle cases in `packages/envelope/tests/declarations.rs`. The wrapper consumes the standalone helper at its provider interface; these requests do not edit that helper. Package owners apply their manifests, support modules, roots and test changes (`rule:testing:shared-file-owner`).

**Requirement (Root and documentation integration)** · `req:composition:candidates-root-integration` The root integration owner admits any actual dependency or feature selection and updates `Cargo.lock` only if the selected graph changes; `pn-document` does not depend on `pn-envelope`. The testing index owner adds `packages/document/tests/native.rs` and `packages/envelope/tests/declarations.rs` entries in `docs/testing.md` for leaf, candidate, following, inventory, output and release assertion cases, with selected commands and focused changed-path disposition. The verification entry owner enables `naming` in the native release assertion selection or supplies an equivalent release test target. The documentation and status owner links this guide and records guide and later code examination separately by commit id and label (`dec:composition:mechanisms-entry`), (`rule:practice:completion-record`).

**Caveat (Required joins)** · `cav:composition:candidates-joins` Gap: the exact `CompleteInstance`, `BoundSubject` and `bind_subject` signatures consumed for typed child admission, which the external-correspondence guide declares under (`sig:composition:foundation-binding-interface`). Gap: the `associate_exact` signature and its findings, which the supplied-association guide declares under (`sig:composition:foundation-association-interface`). Gap: typed document admission and standalone framing signatures, which the document admission guides declare under (`sig:documents:admission-runtime`) and (`sig:documents:admission-contract-operations`). Unresolved: stable retained backing for candidate ownership and byte comparison. Settles with (`open:composition:naming-integration`). The sealed-access provider supplies frozen reads under (`dec:composition:sealed-access-naming-backing`), and naming supplies its constructor and readers. These joins prevent an integrated build before those provider interfaces exist (`rule:practice:development-order`).

## Open conditions · `sec:composition:candidates-compatibility`

**Argument (Pinned forms)** · `arg:composition:candidates-compatibility` The leaf and bundle carriers use the meanings and edition-zero identifiers of the pinned revision. Before stable, no earlier import, encoding, refusal or accounting schedule has a continuity or notice promise. The library owes a consumer no adaptation, coexistence or alias across pins; a consumer chooses its own adaptation to a new pin. Stable allocation of the provisional insertion tags remains with the recorded public act (`dec:transport:stable-identities`), (`dec:transport:separate-reuse`), (`open:transport:insertion-discriminator`).

**Caveat (Remaining design decisions)** · `cav:composition:candidates-open` Unresolved: semantic completeness mode meanings. Settles with (`open:composition:mechanisms-inventory-mode`). Unresolved: the external sink and owned source backing. Settles with (`open:cbor:native-values-adapter-readiness`) and (`open:composition:naming-integration`). Unresolved: owned account promotion for a result independent of the caller's account lifetime. Settles with (`open:execution:account-owned-promotion`). Combined stopped-report wire placement follows (`dec:evidence:records-exhaustion-carrier`), while `ActionEnded` uses the distinct local carriage of (`dec:evidence:records-ended-carriage`); `StoppedRetrieval` itself makes no wire claim. Borrowed candidate checking and local carrier reading can proceed without an external source (`cav:composition:mechanisms-open-routes`).

**Caveat (Evidence boundary)** · `cav:composition:candidates-examination` The guide fixes implementation requirements, not evidence that a source or external adapter has been built or qualified. The owned provider, sink, typed document and semantic inventory paths require their named joins before those paths can return completed results (`crit:practice:finished-set`), (`cav:composition:mechanisms-open-routes`).
