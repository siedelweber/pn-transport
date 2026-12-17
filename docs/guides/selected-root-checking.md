# Selected-root checking and retained views · `guide:cbor:selected-root-checking`

## Interface contract · `sec:cbor:selected-root-guide-interface`

**Decision (Contract boundary)** · `dec:cbor:selected-root-guide-boundary` This guide renders the selected-root boundary in `pn-document` against Foundation (`sig:cbor:foundation-root-interface`), (`sig:cbor:foundation-alternative-interface`), Native Values (`def:cbor:native-values-retained-context`) and Accounting (`sig:execution:account-capability-interface`). `pn-document` owns CDDL interpretation, explicit root choice and contract refusal; `pn-cbor-serde` owns native access and deterministic profile refusal. The design fixes the operation names `prepare`, `check`, `retain_selected_form` and `check_owned_form`, their parameter roles and order, the prepared and checked result classes, exact contract identity, selected form and retained input origin. This guide renders Rust names, module paths, fields and failure refinement within those contracts (`dec:transport:component-guide-boundary`). A frozen declaration renders a fixed or delegated contract; a partial freeze keeps unresolved parameter or carrier types explicit; an unresolved join names the label that settles it (`crit:practice:finished-set`).

**Signature (Retained description intake)** · `sig:cbor:selected-root-guide-description` `pn_document::evaluation::prepare_syntax_retained(syntax, lane)` transfers the integrated `pn-document` accounted resolved-syntax owner into a distinct `RetainedTheory<'model, 'source>` that owns its resolver table and borrows the parsed model and exact source independently. It does not clone or convert the legacy `PreparedTheory`, copy source, rebuild the resolver table, walk unrelated rules or compile patterns. The selected-root reachable walk checks controls and patterns; the legacy whole-description intake keeps its own behavior (`dec:cbor:foundation-description-intake`), (`dec:cddl:syntax-account-binding`). The wrapper admits a 20-W control action after capability preflights, then one 128-byte resident acquisition at 20 W. Its total is 40 W and one 128-byte request; the plain header needs no closing hold or owned-backed lane. The original resolved owner and cause return on a deterministic request or admitted adapter refusal, with any actual unsettled resolver duty. Failed memory supply has no returned outcome (`dec:cbor:foundation-description-resources`), (`dec:execution:account-host-allocation`), (`sig:execution:account-retained-return-interface`).

**Listing (Retained description intake)** · `listing:cbor:selected-root-guide-description`

```rust
// pn_document::evaluation::prepared; partial freeze at the integrated CDDL provider type.
// The retained owner is distinct from the legacy PreparedTheory and is neither Clone nor Copy.
// Debug is implemented by hand on both types without requiring the syntax owner to implement it.
pub struct RetainedTheory<'model, 'source> {
    /* transferred resolved syntax with independent model and source borrows; plain header */
}
pub struct RetainedTheoryFailure<'model, 'source, 'account> {
    /* original resolved owner, original cause, and any actual unsettled resolver duty */
}
pub fn prepare_syntax_retained<'model, 'source, 'account>(
    syntax: /* the CDDL guide's ResolvedSyntax<'model, 'source>, moved in */,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<RetainedTheory<'model, 'source>, RetainedTheoryFailure<'model, 'source, 'account>>;
impl<'model, 'source, 'account> RetainedTheoryFailure<'model, 'source, 'account> {
    pub fn syntax(&self) -> /* borrowed original resolved owner */;
    pub fn cause(&self) -> /* borrowed original cause */;
    pub fn closing_failure(&self) -> /* borrowed actual real-closing cause, if any */;
}
```

**Signature (Root and failure surface)** · `sig:cbor:selected-root-guide-root` `pn_document::evaluation::root` declares the selected contract and re-exports its public surface from `pn_document::evaluation`. `RootSelector` names the resolved rule and ordered generic arguments. `ContractIdentity` compares exact retained description octets; `PlanBinding` separately retains the resolved root, arguments and admitted extension bindings. The contract borrows the distinct retained theory and retains supplier entry projections from their original backing rather than the registry handle. `supplier_binding(position, requirement, lane)` lends the retained descriptor occurrence, selected supplier and configuration-preparation result at that position after the common ordered lookup; it creates no new binding or supplier preparation. A missing position or requirement is `BindingMismatch` with `Nonconforming` class and a distinct position-binding reason, while an account stop keeps its original cause (`dec:constraints:foundation-position-binding`). `prepare` takes the borrowed `AdmittedRegistry` and selected `&Lane<'_>`; a serial caller obtains that lane from `LaneAccount::root` or `OwnedAccount::root_lane`. The preparation failure preserves descriptor preparation's original class and any actual unsettled owner (`sig:cbor:foundation-root-interface`), (`dec:cbor:foundation-plan-binding`), (`dec:constraints:descriptor-position-refusals`), (`dec:execution:account-shared-borrow`). `RootSelector`'s generic argument is the CDDL `TypeFragment`; its concrete integrated provider parameter remains partial. Unresolved: qualification of the concrete CDDL provider and generic-argument carrier. Settles with (`open:cddl:concrete-account-binding`). Public types implement `Debug` without requiring private supplier payloads to implement it; `RegistryRole` supports equality for its query roles (`dec:adapters:registry-boundary`).

**Signature (Accepted-set binding)** · `sig:documents:selected-root-guide-accepted-set` `AcceptedSetBinding` is retained at each resolved accepted-set position and lent by the accounted `accepted_set_at` lookup; absence identifies a raw-byte position. It lends grammar identity and semantic edition, ordered exclusions, admission evidence, supplier selection and authoritative contract position from the prepared contract. The supplier is the selected complete-slice-membership entry of the shared registry, retained as the borrowed projection of its original supplier backing; the crate-private `AdmittedMembership::entry` lends it to the membership caller outside `evaluation::root` (`dec:adapters:registry-preparation`), (`sig:adapters:predicate-guide-driver`). The contract borrows its retained theory and any actual supplier obligation keeps its original closing authority; plain binding storage needs no closing loan. `accepted_set_at` is a public operation: it admits its 20-W control action and one 20-W prepared-use action, compares the shared plan operands once, then visits positions in resolved syntax order, comparing path and requirement components per candidate with the common length-first block trace; a successful search includes access to the selected slot, and a later `check_accepted_bytes` repeats none of this selection (`def:documents:foundation-accepted-set-binding`), (`dec:execution:foundation-action-schedule`), (`dec:execution:foundation-logical-order`), (`dec:execution:account-logical-lookup`), (`dec:cbor:foundation-preparation-closing`). Library-assigned editions are zero before stable (`dec:transport:stable-identities`).

**Listing (Root declarations)** · `listing:cbor:selected-root-guide-root`

```rust
// pn_document::evaluation::root; frozen except where a line says otherwise
// Debug is implemented by hand, writing the entry count, without requiring it of AdmittedEntry.
pub struct AdmittedRegistry<'supplier> { entries: Vec<AdmittedEntry<'supplier>> }
#[derive(Clone, Copy)]
pub(crate) enum AdmittedEntry<'supplier> {
    Predicate(crate::adapters::matching::MatchingEntry<'supplier>),
    PrefixGrammar(crate::adapters::matching::MatchingEntry<'supplier>),
    Membership(crate::adapters::matching::MatchingEntry<'supplier>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RegistryRole { Predicate, PrefixGrammar, Membership, Source, ObservationSink }
#[derive(Debug)]
pub(crate) struct RegistryQuery<'query> {
    pub role: RegistryRole,
    pub identifier: &'query str,
    pub semantic_edition: u64,
    // Present only where the caller has a requested cost identity; the role fixes the required operation keys.
    pub cost: Option<crate::adapters::matching::AdmissionId<'query>>,
}
// Debug is implemented by hand without requiring it of AdmittedEntry.
pub(crate) enum RegistryResolution<'registry, 'supplier> {
    Unknown,
    EvidenceUnavailable,
    Unsupported,
    Admitted(&'registry AdmittedEntry<'supplier>),
}
impl<'supplier> AdmittedRegistry<'supplier> {
    pub fn empty() -> Self;
    pub(crate) fn resolve<'registry, 'account>(
        &'registry self,
        query: &RegistryQuery<'_>,
        lane: &pn_cbor_serde::account::Lane<'account>,
    ) -> Result<RegistryResolution<'registry, 'supplier>, pn_cbor_serde::account::Stop<'account>>;
}
// Debug is implemented by hand, writing the rule and the argument count.
pub struct RootSelector {
    pub rule: String,
    // partially frozen: the place is fixed; the carrier type is unresolved
    pub arguments: Vec</* generic-argument carrier: one CDDL type fragment */>,
}
// Debug is implemented by hand, writing the root selector and contract identity.
pub struct PreparedContract<'description> {
    description: &'description crate::evaluation::RetainedTheory<'description, 'description>,
    root: RootSelector,
    identity: ContractIdentity<'description>,
    binding: PlanBinding<'description>,
    plan: StructuralPlan<'description>,
}
#[derive(Clone)]
pub(crate) struct PlanBinding<'description> {
    source: &'description crate::evaluation::RetainedTheory<'description, 'description>,
    /* retained root, resolved arguments and admitted extension handles */
}
#[derive(Clone, Debug)]
pub struct ContractIdentity<'description> { bytes: &'description [u8] }
impl<'description> ContractIdentity<'description> {
    pub fn same_content<'account>(&self, other: &Self,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<bool, pn_cbor_serde::account::Stop<'account>>;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractPath { node: PlanNode }
pub(crate) struct PreparedArm { node: PlanNode }
#[derive(Debug)]
pub struct AcceptedSetIdentity { grammar: String, edition: u64 }
impl AcceptedSetIdentity {
    pub fn grammar(&self) -> &str;
    pub fn edition(&self) -> u64;
}
#[derive(Debug)]
pub struct AcceptedSetExclusion { identity: String }
impl AcceptedSetExclusion { pub fn identity(&self) -> &str; }
#[derive(Debug)]
pub struct AcceptedSetEvidence { /* private admitted consumer and supplier evidence */ }
// Debug is implemented by hand over the admitted semantic and cost identities.
pub struct AdmittedMembership<'supplier> { entry: crate::adapters::matching::MatchingEntry<'supplier> }
impl<'supplier> AdmittedMembership<'supplier> {
    pub(crate) fn entry(&self) -> &crate::adapters::matching::MatchingEntry<'supplier>;
}
#[derive(Debug)]
pub struct AcceptedSetBinding<'description> {
    identity: AcceptedSetIdentity,
    exclusions: Vec<AcceptedSetExclusion>,
    source: &'description crate::evaluation::RetainedTheory<'description, 'description>,
    evidence: AcceptedSetEvidence,
    supplier: AdmittedMembership<'description>,
    position: ContractPath,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequirementId { /* descriptor-use and expression occurrence */ }
pub(crate) struct PositionSupplierBinding<'description> {
    /* contract position, descriptor use and definition spans, operand, requirement, original supplier projection and retained configuration-preparation result */
    loan: std::marker::PhantomData<&'description ()>,
}
impl<'description> AcceptedSetBinding<'description> {
    pub fn identity(&self) -> &AcceptedSetIdentity;
    pub fn exclusions(&self) -> &[AcceptedSetExclusion];
    pub fn evidence(&self) -> &AcceptedSetEvidence;
    pub fn supplier(&self) -> &AdmittedMembership<'description>;
    pub fn position(&self) -> &ContractPath;
}
#[derive(Debug)]
pub struct PreparedPartial<'description, 'account> {
    /* actual unsettled plan or supplier owner and its original closing authority */
    loans: std::marker::PhantomData<(&'description (), &'account ())>,
}
impl PreparedPartial<'_, '_> {
    pub fn try_close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
}
#[derive(Debug)]
pub enum RootFailure<'description, 'account> {
    MissingRule { rule: String },
    InvalidArgument { rule: String, position: usize },
    NonproductiveDefinition { rule: String },
    InvalidPattern { rule: String, construct: ConstructId },
    InvalidLiteral { rule: String, construct: ConstructId },
    Unsupported { rule: String, construct: ConstructId },
    BindingMismatch { position: ContractPath, requirement: RequirementId },
    Descriptor { cause: crate::evaluation::constraints::PrepareDescriptorFailure<'description, 'account> },
    OwnerRequired { selector: RootSelector, /* actual retained duty requiring owned authority */ },
    Operation { cause: pn_cbor_serde::account::OperationFailure, returned_selector: Option<RootSelector>, partial: Option<PreparedPartial<'description, 'account>> },
}
#[derive(Debug)]
pub struct ConstructId { pub source_offset: usize }
// Frozen except the open TypeFragment provider parameter in RootSelector.
pub fn prepare<'description, 'account>(
    description: &'description crate::evaluation::RetainedTheory<'description, 'description>,
    selector: RootSelector,
    extensions: &AdmittedRegistry<'description>,
    lane: &pn_cbor_serde::account::Lane<'account>,
) -> Result<PreparedContract<'description>, RootFailure<'description, 'account>>;
impl<'description> PreparedContract<'description> {
    pub fn root(&self) -> &RootSelector;
    pub fn identity(&self) -> &ContractIdentity<'description>;
    pub(crate) fn binding(&self) -> &PlanBinding<'description>;
    #[cfg(feature = "naming")]
    pub fn declared_name_type<'account>(&self, position: &ContractPath, lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Option<(&ContractPath, crate::NameType<'_>)>, RootFailure<'description, 'account>>;
    // AlternativePlan is supplied by structural selection.
    pub fn alternative_at<'account>(&self, position: &ContractPath, lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Option<&crate::evaluation::alternatives::AlternativePlan<'description>>, RootFailure<'description, 'account>>;
    pub fn accepted_set_at<'account>(&self, position: &ContractPath, lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Option<&AcceptedSetBinding<'description>>, RootFailure<'description, 'account>>;
    pub(crate) fn supplier_binding<'account>(&self, position: &ContractPath, requirement: &RequirementId,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<&PositionSupplierBinding<'description>, RootFailure<'description, 'account>>;
}
```

**Argument (Root ownership)** · `arg:cbor:selected-root-guide-root-ownership` `prepare` borrows the retained theory and registry and retains the selector and selected supplier projections on success. A preflight returns the selector without admission; an existing stop takes precedence. Plain prepared headers, sequences, paths and plans require neither an owned-backed lane nor a closing lease. A supplier plan with an actual retained closing obligation preserves its original authority and can require owned closing if its result outlives the productive loan; only that obligation can produce `OwnerRequired` (`dec:cbor:foundation-preparation-closing`), (`dec:execution:account-owned-closing`). The registry declares predicate, prefix grammar and complete-slice membership entries; an observation-sink entry lends its retained immutable declaration binding and admission identity to the lower constructor and holds no admitted handle of its own. Unresolved: the source and observation-sink variants, whose storage and lookup rendering this guide owns over the typed declarations of the source and observation guide. Settles with (`dec:adapters:foundation-observation-binding`). The empty registry has no entries and its ordered lookup returns `Unknown` after the 20-W terminal miss action, with no supplier call. For a populated registry, candidates follow role, unsigned identifier octets with proper prefixes first, then semantic edition; each candidate costs 20 W before length-first identifier equality and edition comparison, and a final miss costs 20 W. On a hit, inspect the eight presence/kind tags in the design's order, one 20-W slot action each, stopping at the first missing or incompatible field. Missing evidence is `EvidenceUnavailable` and incompatible binding is `Unsupported`. Then compare the requested semantic identity with the entry's retained exact identifier by the same length, block and edition trace, and the requested cost identity likewise when the query carries one; a query without one selects the entry's bound cost identity and makes no cost comparison. Next, search the entry's operation list for each required key of the role in its action order, membership's being prepare, check, quote and close, each by one default lookup with the candidate, length-first equality and terminal trace; the role fixes these keys, so no caller obtains a partial role, and a missing required action is `EvidenceUnavailable`, never a silent admission. Last, inspect the directly supplied operation extents in operation-list order and then each named resource in roster order with one 20-W structural visit, comparing each declared length or bound by one data-natural comparison; the declaration visits, vocabulary searches and neighbour comparisons of registry preparation are not repeated (`dec:adapters:foundation-registry-interface`). With one entry, one-block identities, no direct extent and an empty resource roster, a membership resolution therefore costs 80 W for the hit, 160 W for the tags, 60 W for each requested identity and 540 W for the four key searches: 900 W with a requested cost identity and 840 W without. Supplier configuration is a separate admitted operation. `Unknown` stays distinct from missing evidence, and a consumer refuses it as `Unsupported`. No supplier is called by lookup. Physical indices do not change that trace (`dec:adapters:registry-boundary`), (`dec:adapters:resolve`), (`dec:adapters:admission-check`), (`dec:execution:account-logical-lookup`). Reachable unsupported controls refuse preparation, while unrelated rules do not block it (`dec:cbor:foundation-supported-domain`).

**Signature (Registry lookup phases)** · `sig:cbor:selected-root-guide-registry-phases` `AdmittedRegistry::resolve` names its admitted account phases `registry.resolve.candidate`, `registry.resolve.identifier-length`, `registry.resolve.identifier-block`, `registry.resolve.edition`, `registry.resolve.evidence-tag`, `registry.resolve.operation-candidate`, `registry.resolve.operation-key`, `registry.resolve.extent`, `registry.resolve.resource` and `registry.resolve.terminal`. Each names the corresponding prescribed action, the identifier and edition phases serving both the candidate's key equality and the requested-identity comparisons after the tags, the extent phase each data-natural comparison of a direct extent or bound and the resource phase each structural visit of a named resource; an empty registry uses only the terminal phase. Cursor and meter bookkeeping add no phase. Resolution borrows the prepared registry and makes no resident request, so it has no request-layout or failed-allocation phase (`dec:adapters:resolve`), (`dec:adapters:admission-check`), (`dec:execution:account-host-allocation`), (`dec:execution:account-admission-spend`).

**Signature (Checked access)** · `sig:cbor:selected-root-guide-check` `CheckedView` retains the native value, selected contract, position and selected form. `check(view, contract, supplied_associations, lane)` borrows the caller's explicit association operand as `&'roster SuppliedAssociations<'subjects>` and forwards it unchanged to candidate checks; an empty set is supplied explicitly when none exists. The returned evidence keeps any required subject loans. The native `ValuePath` is plain owned data with no account lifetime; a located failure copies it through `ValuePath::try_copy_in(lane)` and retains the native failure's account cause and any actual partial owner separately. Native cursors bind the selected lane and lend a stored failure on failed advancement; the checked wrapper transfers that failure after consuming its cursor (`sig:cbor:foundation-root-interface`), (`def:cbor:native-values-retained-context`), (`dec:cbor:native-values-cursor-binding`), (`def:cbor:native-values-failures`). `CheckFailure` keeps structural mismatch, unsupported meaning, evaluator stop, native refusal and original selection detail separate (`dec:cbor:foundation-outcome-carriers`). The association operand is the supplied-association guide's `SuppliedAssociations`, exported at the crate root in every feature selection, and `SuppliedAssociations::empty()` is its explicit empty set (`sig:composition:supplied-association-result`). Unresolved: the declaration form from which a nonempty operand's checked requirements are read. Settles with (`open:constraints:descriptor-requirements-form`). `CheckedView<'bytes, 'contract, 'subjects>`, its checked children and the selected-form owners retained from it hold evidence that depends on that operand as references projected from its entries to their original owners for `'subjects`, never as a borrow of the roster wrapper, which a call holds only while it inspects entries; an empty local roster can therefore be dropped after `check` without shortening the result (`sig:cbor:foundation-root-interface`), (`sig:cbor:foundation-alternative-interface`), (`dec:cbor:foundation-selected-form-transfer`).

**Listing (Checked declarations)** · `listing:cbor:selected-root-guide-check`

```rust
// pn_document::evaluation::root; frozen except where a line says otherwise
use pn_cbor_serde::account::{Lane, OperationFailure, Stop};
use pn_cbor_serde::profile::typing::CodecTyping;
use pn_cbor_serde::value::native::{Children, CodecFailure, NativeKind, ValuePath, ValueView};
use crate::SuppliedAssociations;
#[derive(Debug)]
pub struct CheckedView<'bytes, 'contract, 'subjects> {
    value: ValueView<'bytes>,
    contract: &'contract PreparedContract<'contract>,
    position: ContractPath,
    selected_form: SelectedForm,
    /* evidence references projected from supplied entries to their original owners, never the roster wrapper */
    evidence: std::marker::PhantomData<&'subjects ()>,
}
#[derive(Debug)]
pub struct SelectedForm { /* private; reading form, profile, completed branch routes and origin */ }
#[derive(Debug)]
pub struct Expected { pub contract_offset: usize }
#[derive(Debug)]
pub struct Found { pub kind: NativeKind }
#[derive(Debug)]
pub struct CheckedPartial<'account> {
    /* actual unsettled supplier or adapter owner and its original closing authority */
    loan: std::marker::PhantomData<&'account ()>,
}
impl CheckedPartial<'_> {
    pub fn try_close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[derive(Debug)]
pub enum CheckFailure<'contract, 'subjects, 'account> {
    Nonconforming { path: ValuePath, expected: Expected, found: Found },
    Unsupported { path: ValuePath, construct: ConstructId },
    Operation { cause: OperationFailure, partial: Option<CheckedPartial<'account>> },
    Codec(CodecFailure<'account>),
    OwnerRequired { /* the unconsumed input and its actual retained closing obligation */ },
    Selection(crate::evaluation::alternatives::SelectionFailure<'contract, 'subjects, 'account>),
}
pub fn check<'bytes, 'contract, 'roster, 'subjects, 'account>(
    view: ValueView<'bytes>,
    contract: &'contract PreparedContract<'contract>,
    supplied_associations: &'roster SuppliedAssociations<'subjects>,
    lane: &Lane<'account>,
) -> Result<CheckedView<'bytes, 'contract, 'subjects>, CheckFailure<'contract, 'subjects, 'account>>;
impl<'bytes, 'contract, 'subjects> CheckedView<'bytes, 'contract, 'subjects> {
    pub fn root(&self) -> &RootSelector;
    pub fn contract(&self) -> &'contract PreparedContract<'contract>;
    pub fn contract_path(&self) -> &ContractPath;
    pub fn value(&self) -> &ValueView<'bytes>;
    pub fn path(&self) -> &ValuePath;
    pub fn selected_form(&self) -> &SelectedForm;
    pub fn kind<'account>(&self, lane: &Lane<'account>)
        -> Result<NativeKind, CheckFailure<'contract, 'static, 'account>>;
    pub fn children<'account>(&self, lane: &Lane<'account>)
        -> Result<CheckedChildren<'bytes, 'contract, 'subjects, 'account>, CheckFailure<'contract, 'static, 'account>>;
    pub fn codec_typing<'account>(&self, lane: &Lane<'account>)
        -> Result<CodecTyping, CheckFailure<'contract, 'subjects, 'account>>;
}
// Plain form storage is owned; required input, contract and subject loans stay independent.
#[derive(Debug)]
pub struct RetainedSelectedForm<'bytes, 'contract, 'subjects> {
    origin: ValueView<'bytes>,
    contract: &'contract PreparedContract<'contract>,
    form: SelectedForm,
    evidence: std::marker::PhantomData<&'subjects ()>,
}
#[derive(Debug)]
pub struct OwnedSelectedForm<'contract, 'subjects> {
    origin: /* ordinary OwnedByteLease from typed admission; provider path unresolved */,
    contract: &'contract PreparedContract<'contract>,
    form: SelectedForm,
    evidence: std::marker::PhantomData<&'subjects ()>,
}
pub fn retain_selected_form<'bytes, 'contract, 'subjects, 'account>(
    checked: &CheckedView<'bytes, 'contract, 'subjects>, lane: &Lane<'account>,
) -> Result<RetainedSelectedForm<'bytes, 'contract, 'subjects>, CheckFailure<'contract, 'static, 'account>>;
pub fn check_owned_form<'contract, 'roster, 'subjects, 'account>(
    input: /* ordinary OwnedByteLease from typed admission; provider path unresolved */,
    prepared: &'contract PreparedContract<'contract>,
    supplied_associations: &'roster SuppliedAssociations<'subjects>,
    lane: &Lane<'account>,
) -> Result<OwnedSelectedForm<'contract, 'subjects>, CheckFailure<'contract, 'subjects, 'account>>;
impl RetainedSelectedForm<'_, '_, '_> {
    pub fn selected_form(&self) -> &SelectedForm;
}
impl OwnedSelectedForm<'_, '_> {
    pub fn selected_form(&self) -> &SelectedForm;
}
#[derive(Debug)]
pub struct CheckedChildren<'bytes, 'contract, 'subjects, 'account> {
    children: Option<Children<'bytes, 'account>>,
    contract: &'contract PreparedContract<'contract>,
    cursor: StructuralCursor,
    failure: Option<CheckFailure<'contract, 'subjects, 'account>>,
    evidence: std::marker::PhantomData<&'subjects ()>,
}
impl<'bytes, 'contract, 'subjects, 'account> CheckedChildren<'bytes, 'contract, 'subjects, 'account> {
    pub fn next(&mut self, lane: &Lane<'account>)
        -> Result<Option<CheckedView<'bytes, 'contract, 'subjects>>, &CheckFailure<'contract, 'subjects, 'account>>;
    pub fn into_failure(self) -> Result<CheckFailure<'contract, 'subjects, 'account>, Self>;
}
pub(crate) struct CandidateInput<'input, 'contract, 'roster, 'subjects> {
    value: ValueView<'input>,
    arm: &'contract PreparedArm,
    position: &'contract ContractPath,
    supplied_associations: &'roster SuppliedAssociations<'subjects>,
}
pub(crate) struct StructuralWitness { /* completed structural checks at the controlled value */ }
pub(crate) struct CandidateOccurrences { /* candidate-local type occurrences */ }
pub(crate) struct CandidateSelections { /* completed dependent selections */ }
pub(crate) struct EvaluationFrame { /* active candidate walk and backing */ }
pub(crate) struct CandidateDescriptorScope<'scope, 'input, 'contract> {
    pub(crate) value: ValueView<'input>,
    pub(crate) position: &'contract ContractPath,
    pub(crate) interpretation: &'contract PreparedArm,
    pub(crate) identity: &'contract ContractIdentity<'contract>,
    pub(crate) root_binding: &'contract RootSelector,
    pub(crate) arm_position: &'contract ContractPath,
    pub(crate) input_position: ValuePath,
    pub(crate) structural_evidence: &'scope StructuralWitness,
    pub(crate) occurrences: &'scope CandidateOccurrences,
    pub(crate) selections: &'scope CandidateSelections,
    pub(crate) frame: &'scope mut EvaluationFrame,
}
pub(crate) fn check_arm<'input, 'contract, 'subjects, 'account>(
    input: CandidateInput<'input, 'contract, '_, 'subjects>, lane: &Lane<'account>,
) -> crate::evaluation::alternatives::CandidateResult<'contract, 'subjects, 'account>;
```

**Signature (Lifetime variance)** · `sig:cbor:selected-root-guide-variance` `PreparedContract<'description>` is covariant in its retained-theory borrow. `CheckedView<'bytes, 'contract, 'subjects>` and `CheckedChildren<'bytes, 'contract, 'subjects, 'account>` retain their input, contract and evidence loans; native `ValuePath` adds no lifetime, while a productive cursor retains its selected account identity. A compile-time consumer checks shortening of each shared input, contract and evidence borrow independently. The evidence lifetime is that of the owner loans projected from supplied association entries, independent of the roster wrapper's borrow, and an empty roster imposes no actual subject loan (`sig:cbor:foundation-root-interface`), (`sig:cbor:foundation-alternative-interface`).

**Caveat (Signature joins)** · `cav:cbor:selected-root-guide-signature-joins` `StructuralPlan`, `StructuralCursor` and `PlanNode` are private implementation placeholders. `evaluation::root` declares `StructuralWitness`, `CandidateOccurrences`, `CandidateSelections` and `EvaluationFrame` and lends them through the exclusive `CandidateDescriptorScope`, whose frame is `&mut EvaluationFrame` (`dec:cbor:foundation-candidate-controls`), (`sig:constraints:descriptor-candidate-interface`). `SelectedForm` retains immutable reading form, profile, completed branch routes and their contract and input paths, exact contract and separate root, argument, extension and origin operands. Ordinary union membership creates no selected branch. The native value exposes bytes and text through payload views and accounted chunks, arrays and maps through lane-bound cursors, and scalars without conversion (`dec:cbor:foundation-selected-form-transfer`), (`sig:cbor:native-values-accessors`). `codec_typing` produces an owned immutable typing plan only after required selections complete (`def:cbor:native-values-typing-lifetime`). Public auto traits follow provider types; the account context is `Send` but not `Sync` (`dec:execution:account-capability-limits`).

**Argument (Selection hooks)** · `arg:cbor:selected-root-guide-selection-hooks` Preparation calls `prepare_plan` at every reachable union position in resolved order and retains the resulting plan; `alternative_at` performs the accounted prepared-position lookup. `check_arm` takes a candidate input before whole-root proof, checks its codec, backing and structural contract, completes nested controls and required child selections, then exclusively lends `CandidateDescriptorScope` to `check_candidate_constraints` with its original value, interpretation, root, arm and input coordinates, structural witness, occurrences, selections and frame. Descriptor preparation for an occurrence precedes installation of its enclosing position binding and retains its original refusal and any real partial owner (`dec:cbor:foundation-candidate-controls`), (`sig:constraints:descriptor-candidate-interface`), (`dec:constraints:descriptor-position-refusals`). `check` and `select_alternative` forward the caller's supplied association operand unchanged; an empty set is the explicit `SuppliedAssociations::empty()` (`sig:composition:supplied-association-result`). Only a fully completed candidate yields `Match`; mismatch, semantic incompletion and operational stop retain their original causes. Plan applicability compares exact description octets, selected root source path, resolved generic arguments, admitted extensions and position in that order before candidate work (`dec:cbor:foundation-plan-binding`), (`dec:cbor:foundation-candidate-results`).

**Table (Declaration statuses)** · `tab:cbor:selected-root-guide-statuses` Status follows the fixed design and its recorded provider joins (`dec:transport:component-guide-boundary`), (`crit:practice:finished-set`).

|Declaration|Status|Ground or join|
|-----------|------|--------------|
|`RetainedTheory`, `prepare_syntax_retained`, `RetainedTheoryFailure`|Frozen in operation, lifetimes and plain-header trace; partial at the integrated CDDL provider type|(`dec:cbor:foundation-description-intake`), (`dec:cbor:foundation-description-resources`), (`open:cddl:concrete-account-binding`)|
|`AdmittedRegistry`, `AdmittedEntry`, role/query/result, `empty`, `resolve`|Frozen for the empty handle and matching-entry roles and for a query of role, semantic identity and optional requested cost identity; source and observation-sink variants remain partial at their typed declarations|(`dec:adapters:registry-boundary`), (`dec:adapters:foundation-registry-interface`), (`dec:adapters:resolve`), (`dec:adapters:admission-check`), (`dec:adapters:foundation-observation-binding`)|
|`RootSelector` and ordered arguments|Partial at the concrete `TypeFragment` provider parameter; an accounted copy for a caller that retains its selector is a gap of this guide|(`sig:cbor:foundation-root-interface`), (`open:cddl:concrete-account-binding`)|
|`PreparedContract`, `PlanBinding`, `ContractIdentity`, `ContractPath`, `PreparedArm`, `RequirementId`, `PositionSupplierBinding` and their accessors|Frozen; exact description octets, separate selector/extension operands and retained position binding|(`sig:cbor:foundation-root-interface`), (`dec:cbor:foundation-plan-binding`), (`dec:constraints:foundation-position-binding`)|
|`AcceptedSetIdentity`, exclusions, evidence, membership, binding and `accepted_set_at`|Frozen|(`def:documents:foundation-accepted-set-binding`), (`dec:constraints:foundation-position-binding`), (`dec:adapters:slice-membership`)|
|`prepare` and `RootFailure`|Frozen for the ordered preparation, the refusal classes and the partial owner's `try_close` and `close_failure`|(`sig:cbor:foundation-root-interface`), (`dec:constraints:descriptor-position-refusals`), (`sig:execution:account-retained-return-interface`)|
|`CheckedView`, `check`, checked accessors and `CheckedChildren`|Frozen at operation, selected-lane receiver and evidence lifetime|(`sig:cbor:foundation-root-interface`), (`sig:cbor:foundation-alternative-interface`), (`dec:cbor:native-values-cursor-binding`), (`sig:composition:supplied-association-result`)|
|`CandidateInput`, candidate scope, witness, occurrences, selections, frame and `check_arm`|Frozen at owner, exclusive borrow, association operand and result|(`dec:cbor:foundation-candidate-controls`), (`sig:constraints:descriptor-candidate-interface`), (`sig:composition:supplied-association-result`)|
|`SelectedForm`, `retain_selected_form`, `check_owned_form` and their plain form owners|Frozen at behavior and trace; the owned byte-lease provider path and the owned form's byte accessor over it remain unresolved|(`dec:cbor:foundation-selected-form-transfer`), (`dec:cbor:foundation-selected-form-capacity`), (`open:execution:account-typed-byte-lease`)|
|`Expected`, `Found`, `CheckFailure`, `CodecFailure<'account>` and `ValuePath`|Frozen; path has no account lifetime, original native cause and real partial owner remain|(`def:transport:foundation-checked-outcomes`), (`def:cbor:native-values-retained-context`), (`def:cbor:native-values-failures`)|
|`Lane`, `OperationFailure` and `Count`|Frozen|(`listing:execution:account-capability-types`), (`dec:execution:account-shared-borrow`)|

**Table (Provided interfaces and consumers)** · `tab:cbor:selected-root-guide-consumers` These consumers import the selected-root declarations and their explicit provider joins (`sig:cbor:foundation-root-interface`). The prepared contract lends a declared `NameType` and authoritative position through the accounted `declared_name_type` lookup when that position has a declaration (`dec:composition:foundation-reference-type-provider`). `retain_selected_form` retains plain selected-form data over a borrowed input; `check_owned_form` takes the ordinary complete `OwnedByteLease`, runs the common check and returns the same evidence with owned input origin. Neither plain owner needs an owned-backed lane or disposal-only closing lease; actual source or supplier duties retain their original authority (`dec:cbor:foundation-selected-form-transfer`), (`dec:execution:account-owned-closing`).

|Provided interface|Known consumers|
|------------------|---------------|
|`AdmittedRegistry::empty` and the borrowed registry argument|Selected-root and descriptor preparation; extension discovery populates the same handle; descriptor preparation looks up predicate and prefix-grammar entries, and source and sink entries are looked up only for an explicitly selected operation adapter (`dec:adapters:registry-boundary`).|
|`prepare`, `RootSelector`, `PreparedContract`, `declared_name_type`|Structural alternative selection, descriptor preparation, exact CDDL carriers, accepted-set binding, typed document admission and checked reference reading.|
|`AcceptedSetBinding`, its identity/exclusion/evidence/supplier accessors and `accepted_set_at`|Predicate complete-slice-membership preparation and checking, and the accepted-set reader; both use the same prepared position binding (`def:documents:foundation-accepted-set-binding`).|
|`check`, `CheckedView`, `CheckedChildren`, `Expected`, `Found`|Structural alternatives, descriptor checks, exact CDDL carriers, borrowed correspondence, checked construction and reading, and GraphQL contract checks through their owning higher packages.|
|`ContractIdentity<'description>`, `PlanBinding<'description>`, `ContractPath`, `PreparedArm`, `alternative_at`, `check_arm` and the selection mapping|Structural alternative selection; descriptor checks and reports for the contract identity.|
|`codec_typing`, selected form and owned selected-form retention|Deterministic codec, typed document admission and generated document adapters through that runtime.|

**Argument (Checked ownership and stop)** · `arg:cbor:selected-root-guide-stop` `CheckFailure::Codec` retains the native failure's account cause and any actual partial owner. A checked value retains its complete input or store, prepared contract, selected form and plain owned path; a checked child retains the same subject through its own native view. The native cursor binds the selected lane. On advancement refusal it stores its original failure, lends it on repeated calls without new admission and transfers it through `into_failure` when the enclosing checked cursor must own the diagnostic (`dec:cbor:native-values-cursor-binding`), (`def:cbor:native-values-failures`). Exhaustion is the refused next prescribed admission that cannot fit a bounded allowance; reaching the ceiling exactly is not exhaustion. Under the refusing account no new productive work or resolver call starts in any sharing lane or operation; previously admitted real closing and the exhaustion outcome remain, while other accounts are unaffected (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`). Plain paths, frames, indices, headers and selected-form data dispose without a closing charge or loan. An actual supplier or adapter obligation retains its original close authority and, on failed settlement, its partial owner and separate closing cause: the consuming `try_close` of `PreparedPartial` and `CheckedPartial` returns the remaining owner, whose `close_failure` lends that cause without allocation and is `None` while settlement is pending without a recorded cause (`dec:cbor:foundation-preparation-closing`), (`sig:execution:account-retained-return-interface`).

## Identity and finished boundary · `sec:cbor:selected-root-guide-identity`

**Definition (Facility)** · `def:cbor:selected-root-guide-identity` The selected-root implementation belongs in `packages/document/src/evaluation/root.rs`, with owned/borrowed access shared through `packages/document/src/evaluation/borrowed.rs`. `root.rs` retains plans, implements `alternative_at` and maps selection outcomes; `borrowed.rs` delegates interpretation-bearing choice to structural selection, and the accounted `.regexp` route joins the same evaluator. The integration requests for shared files are in (`sec:cbor:selected-root-guide-integration`); implementation status belongs in (`tab:transport:implementation-gaps`). It checks the actual named rule of a runtime description over scalar, byte, array and map values without an artificial map wrapper. It extends the existing evaluator and preparation. Structural alternatives, descriptor constraints, extension suppliers, exact accepted byte sets, typed document admission and GraphQL meaning remain separate facilities (`def:cbor:foundation-root-judgment`), (`tab:transport:foundation-production-dependencies`).

**Caveat (Configurations)** · `cav:cbor:selected-root-guide-configurations` The guide requires the package's ordinary owned and borrowed configurations and its existing CDDL intake; it introduces no feature for a new evaluator. The `pn-document` dependency already selects `pn-cbor-serde`'s `serde`, `value` and `alloc` features, which provide native views and profile typing under `value` and the account under either `serde` or `value` (`sig:cbor:native-guide-handles`), (`sig:cbor:deterministic-codecs-typing`), (`dec:execution:account-concrete-interface`). A supported route has no hidden fixed depth, parser-follow or pattern-follow ceiling under either bounded or unbounded allowance; unsupported semantics remain explicit (`dec:transport:foundation-readiness-notices`), (`rule:cbor:selected-root-evaluation`).

## Behavior and implementation · `sec:cbor:selected-root-guide-recipe`

**Algorithm (Preparation in `root.rs`)** · `alg:cbor:selected-root-guide-preparation` Resolve the selected rule from `RetainedTheory`, bind its admitted generic arguments and walk reachable syntax depth first with explicit continuations. Before a referenced position is entered, search the entered sequence in first-entry order, comparing source path then resolved arguments; reuse a hit and append a miss before visiting its children. First entry appends the entered entry and then the prepared-position record. For each applicable descriptor occurrence in occurrence order it then extracts and validates the literal and, for each requirement in expression order, completes resolution and configuration preparation and appends that requirement's binding record before preparing the next; the traversal frame is pushed last. Child edges append in source order before descent, and a frame pops after its children (`dec:cbor:foundation-preparation-storage`), (`dec:constraints:foundation-position-binding`). Each reached position, child edge and retained requirement binding admits one 20-W action before its record capacity. Descriptor occurrence extraction, validation, requirement lookup and configuration preparation keep their original located refusal and any actual partial owner (`dec:execution:foundation-logical-order`), (`dec:execution:foundation-action-schedule`), (`dec:constraints:descriptor-position-refusals`). The five preparation sequences use separate 128-byte slots, start at capacity zero, request four slots before first insertion and double before insertion beyond capacity. Each whole new capacity c costs `20*B(c)` W; a replacement copies its n occupied slots in increasing order for `20*B(128*n)` W before disposing old plain backing. The prepared and scratch headers each request 128 bytes at 20 W before traversal, in that order. Record tags, exact counters and cursor arithmetic are included in the containing action; no limb or meter-growth request is added (`dec:cbor:foundation-preparation-storage`), (`dec:cbor:foundation-prepared-extent`). A zero-progress recursive revisit refuses as `NonproductiveDefinition`; a child-progress cycle retains a plan edge. Recognized unsupported controls refuse at their reachable use, and unused rules do not block preparation. Each reached literal is decoded once through the syntax provider's `decode_literal` on the same lane, and the plan retains that `DecodedLiteral` under its syntax owner's resource role rather than copying it into a preparation slot (`sig:cddl:guide-failure`), (`dec:cbor:foundation-prepared-extent`); invalid byte or text spelling is `InvalidLiteral`, a valid unsupported float is `Unsupported`. Each reachable `.regexp` operand is compiled by driving `AccountedXsdPattern::prepare` and `resume_compile` on the same lane to completion, and only the completed accounted plan is retained; the budgeted `XsdPattern` route never substitutes for it, so a `.regexp` with no accounted plan route refuses as `Unsupported` (`dec:adapters:regex-plan`), (`dec:adapters:regex-route`), (`sig:adapters:predicate-guide-regex`). The compiler's syntax refusal is `InvalidPattern`; its returned operational refusal retains its original cause. No returned failure is specified for failed memory supply (`dec:cbor:foundation-supported-domain`), (`dec:execution:account-host-allocation`).

**Algorithm (One structural engine)** · `alg:cbor:selected-root-guide-engine` Move the common type/group matching dispatch out of the first-rule `root_map` route in `evaluation/mod.rs` into a crate-private plan-driven evaluator in `root.rs`, used by `root.rs` and `borrowed.rs`. It reads values only through one crate-private access trait for kind, scalar, payload, children and path, generalizing the existing `Node` trait in `borrowed.rs`; the native owned and borrowed views implement it, and so does the legacy owned `Value` while `judge_map` remains an adapter. Each rule application admits its 20-W action, then makes the native calls of (`tab:cbor:foundation-rule-access`) in that order, reusing a projection already obtained within the application and stopping at its first conclusive mismatch or terminal refusal; an alias, group or alternative dispatch makes no native call of its own (`dec:cbor:foundation-rule-access`). A one-block integer literal therefore costs 80 W: the rule action, `kind`, `scalar` and one data-natural comparison. A bound of the other sign is decided by the kind and makes no comparison. `matches_value` and `judge_map` become adapters only for their documented legacy map contract until callers migrate. The selected route carries none of the existing fixed limits: `MATCH_DEPTH_LIMIT` in `evaluation/mod.rs`, `PATTERN_DEPTH` in `evaluation/prepared.rs`, the fixed `.regexp` operation budget behind `MismatchKind::BudgetExhausted`, and the `EvalLimits` scratch and `maximum_depth` caps of `satisfies_view` give way to admissions against the one account, and they remain only on the legacy adapters until those callers migrate. A frame holds a plan node, value cursor, occurrence count and path; array frames enforce exact tuple arity, map frames retain received order and match declared key types, and scalar frames compare kinds and exact literals without converting text to bytes or numeric types. Use the same selected route and mismatch classifier for owned and borrowed values. Never sort a received map, assume an unsigned key, or treat a CBOR byte payload as an encoded child without an explicit `.cbor` position (`impl:cbor:foundation-root-reuse`), (`rule:cbor:faithful-default`), (`rule:cbor:cddl-structural-checking`).

**Algorithm (Failure and typing)** · `alg:cbor:selected-root-guide-failure` Preparation separates missing rule, invalid argument, nonproductive definition, invalid pattern or literal, unsupported construct, descriptor preparation refusal and operational stop; a descriptor refusal keeps `InvalidContract`, `Unsupported`, `EvidenceUnavailable` or `Unfinished` with its original detail and any real partial owner (`dec:constraints:descriptor-position-refusals`). Checking returns a located `Nonconforming` only after a completed disagreement; a native refusal remains in `CheckFailure::Codec` with its original account cause and partial owner. The evaluator's own stop retains its first cause, including `Exhausted` or `ActionEnded`; an owned snapshot is copied directly without a second fallible host operation (`sig:execution:account-error-interface`), (`def:cbor:native-values-failures`). Candidate incompletion and nested ambiguity stay in `CheckFailure::Selection` with their original detail, while ordinary union membership does not demand uniqueness. `codec_typing` completes required unique selections, then produces immutable routes; an invalid route graph travels as `CheckFailure::Codec(CodecFailure::InvalidTyping)` with `Nonconforming` class. Failed memory supply has no library outcome; deterministic request-layout or incompatible-backing refusals and admitted adapter failures keep their original classes (`arg:cbor:deterministic-codecs-typing-failure`), (`dec:execution:account-host-allocation`), (`dec:cbor:foundation-outcome-carriers`).

**Algorithm (Navigation)** · `alg:cbor:selected-root-guide-navigation` A checked child cursor retains the native lane-bound child cursor, selected child plan and contract. Construction and each advancement use the native provider's node, path-copy, capacity and terminal actions. An independent path copy visits steps root to leaf, admitting destination capacity before each reached slot, one 20-W copy action per 32-byte step and a 20-W terminal action; appending a child step is a separate 20-W slot action after capacity. A coordinate wider than eight octets has its own capacity and copy-block actions; the document wrapper adds only its separately prescribed rule application and checked-position access (`sig:cbor:native-values-accessors`), (`dec:cbor:native-values-cursor-binding`), (`dec:execution:foundation-action-schedule`). Map entries visit key before value in input order; tag content has its tag-child path. Each returned child owns its native path and retains the complete input origin. A retained stop of the bound lane is returned first; a substituted lane otherwise returns `Unsupported` with `account-lane` before admission, charges neither account and leaves the cursor's position and live state unchanged, so it is neither stored nor replayed as a failure (`dec:cbor:native-values-cursor-binding`), (`dec:execution:account-capability-identity`). A failed cursor lends the original `CodecFailure<'account>` until consumed through `into_failure`, after which `CheckedChildren` retains the failure as `CheckFailure::Codec` for replay without charge. Earlier completed children remain valid; no final `None` is produced by a failed cursor (`def:cbor:native-values-failures`), (`dec:cbor:native-values-path-custody`). Payloads are native views and ordered chunks, not assumed contiguous slices (`sig:cbor:native-values-accessors`).

**Algorithm (Owned selected-form copy)** · `alg:cbor:selected-root-guide-selected-form-copy` `retain_selected_form` first admits its 20-W control action, then visits b completed selections in input order and p steps across their contract paths followed by input paths, one 20-W action per selection or step. It computes `Q = 128 + 64*b + 8*p` exactly and admits one whole Q-byte resident acquisition at `20*B(Q)` W, then copies the header, selection slots and path slots in that order at `20*B(Q)` W in consecutive blocks. Its total is `20 + 20*b + 20*p + 40*B(Q)` W with one Q-byte logical request (`dec:cbor:foundation-selected-form-capacity`). The returned plain owner retains the input and contract loans; it needs no disposal-only close lease, owned-backed lane or account lifetime. A move of already retained evidence adds no request; a returned refusal exposes no complete copy and ordinary partial memory is disposed. `check_owned_form` consumes an ordinary `OwnedByteLease`, runs the common root check with the explicit association operand, copies selected-form evidence while the checked view lives, ends that temporary borrow and transfers the input into the result origin. It adds no wrapper action or second input reservation. The owned form's byte accessor lends from that owned input. Only a genuine external or semantic input duty can require owned closing, and a missing capability returns the input unconsumed; a foreign reservation proof refuses at the `reservation-lane` preflight (`dec:cbor:foundation-selected-form-transfer`), (`dec:execution:account-capability-identity`).

## Accounting and lifetime · `sec:cbor:selected-root-guide-accounting`

**Argument (One account)** · `arg:cbor:selected-root-guide-accounting` The caller selects one `Context` and obtains a serial `&Lane<'_>` through `LaneAccount::root` or `OwnedAccount::root_lane`; nested calls pass that lane. Preparation, registry lookup, checking, path construction, diagnostics, child scans and typing admit their prescribed actions against it without reset. The receiver chooses the charge coordinate, not the charge (`dec:execution:account-shared-borrow`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`). Foundation public operations admit one 20-W control action after capability preflights, before the prepared-use boundary or other actions; `check_owned_form` forwards its common check and selected-form copy without another wrapper action. `ContractIdentity::same_content`, `alternative_at` and `accepted_set_at` each pay that control action once; `same_content` then compares the two retained lengths and equal-length spans with no prepared-use action, and every prepared-position lookup, `supplier_binding` and `declared_name_type` included, pays one prepared-use action, the shared compatibility comparison and the ordered position search, whose success includes access to the selected slot (`dec:execution:foundation-action-schedule`). Reached positions, edges, bindings, rule applications and alternative candidates each cost 20 W. Independent checked-position access costs 20 W; a lookup instead uses ordered 20-W candidate actions plus key equality and a 20-W terminal miss. Data-natural comparisons cost `20*B(max(a,b))` W as one whole quote, byte/text comparisons compare lengths first then consecutive 20-W blocks through the first unequal block. Capacity c costs `20*B(c)` W as one admission; nonempty copy/move passes cost 20 W per block, scan/zero 10 W per block and validation/encoding 40 W per block. No per-limb, meter-administration, ordinary release or physical-page charge is added (`dec:execution:foundation-action-schedule`), (`tab:execution:account-primitive-charges`), (`dec:execution:account-admission-spend`). A refused admission debits nothing; admitted full charges stand. Each Foundation operation here is serial with no internal fork, and the first returned terminal refusal stops its dependent suffix. Exhaustion is the refused next admission under its bounded account; reaching its ceiling exactly does not stop work. No new productive work or resolver call starts under that refusing account, while another account is unaffected (`dec:execution:foundation-logical-order`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`). An explicitly supplied prepared input pays one 20-W prepared-use action, distinct from the operation's 20-W control action and after it, then its prescribed identity comparisons and full use trace; fresh preparation pays its full trace regardless of physical reuse (`dec:execution:account-logical-reuse`). Meter administration is finite exact arithmetic over the lane tree and admitted operands; reached syntax and backed input bound resident traversal and comparisons; an admitted regex or predicate call supplies a finite checked-input/workspace function or incremental actions; only actual close and report duties have finite declared traces over retained extents. This resident route has no source delivery, logical suspension or internal speculative branch (`tab:execution:account-finite-families`), (`dec:execution:account-finite-actions`).

**Argument (Backing and resource closure)** · `arg:cbor:selected-root-guide-backing` The native reader checks byte and text extents against actual remaining input; container capacity follows a metered traversal of backed children, never a header's claimed count. If a bounded allowance refuses the next prescribed admission before that judgment completes, the result is exhaustion rather than invented malformed content; `ActionEnded` and admitted adapter failures preserve their own causes. After backing is established, an unexpressible host request is a deterministic `RequestLayout` refusal inside its admitted action; failure to supply memory has no library outcome (`def:cbor:foundation-backed-extents`), (`dec:execution:account-host-allocation`). The retained preparation extent is `128 + 128*(Cpositions + Cedges + Cbindings)` logical bytes; scratch is `128 + 128*(Centered + Cframes)`. Replacement admits full new capacity and copies occupied 128-byte slots before disposing old plain backing; no natural-limb or ordinary close charge appears. Scratch is disposed before preparation returns and retained plain data transfers to its owner. Only a genuine supplier or adapter obligation uses its original reserved closing authority and returns an actual partial owner if settlement fails (`dec:cbor:foundation-prepared-extent`), (`dec:cbor:foundation-preparation-closing`), (`dec:execution:account-cleanup-reservation`).

## Trace and focused evidence · `sec:cbor:selected-root-guide-evidence`

**Table (Regions and assertions)** · `tab:cbor:selected-root-guide-trace` These are implementation obligations, not assertions claimed to exist in the current tree. An assertion is installed only where it directly checks the cited adopted invariant, and its deliberately broken control must make that predicate fail. A debug assertion fires only in the ordinary profile, so the release run observes the returned refusal instead (`rule:practice:assertion-labels`), (`rule:practice:invariant-adoption`).

|Region|Ground and argument|Assertion and controls|
|------|-------------------|----------------------|
|`root.rs` preparation|(`dec:cbor:foundation-supported-domain`): all reachable syntax is classified before a value is judged.|No new invariant assertion; valid selected alias and unsupported reachable control distinguish completion from refusal.|
|`root.rs` check|(`inv:execution:exhaustion-cannot-masquerade-as-completion`): only a completed walk constructs a checked token.|`debug_assert!` at the private token constructor that the walk state is `Complete`, active in the ordinary profile; a unit test in `root.rs` that calls the constructor with an unfinished walk state must panic there. A valid completed scalar is the neighbour; refusal of the next prescribed child admission before the last child is the exhaustion neighbour, which returns `Operation` without reaching the constructor in both profiles.|
|`borrowed.rs` navigation|(`sig:cbor:foundation-root-interface`), (`rule:cbor:borrowed-checked-traversal`): a child inherits its parent's origin and path.|No adopted invariant states this property, so no assertion is installed; the private child constructor takes origin and path only from its parent. `child-origin-lifetime` and the owned/borrowed agreement in `borrowed-owned-stop` observe the inherited path, and the compiler-negative case rejects a child that outlives its input or contract.|

**Table (Selected cases)** · `tab:cbor:selected-root-guide-cases` These cases carry the design's root agreement controls (`verif:cbor:foundation-root-controls`). The test-support provider is accepted at `f27d1234e240b5d4dbde31251812b050edff0367` (`docs/testing.md`, Interface contract); literal vectors come from its data-only `Vector`/`Expected`/`Field` contract, and owner-local support observes account and path events. Exact fixture identifiers and fault-site spellings are integration requests to the `pn-document` test owner, because those identifiers belong to the specified source files and fixtures; site operation names take the package's lower-case hyphenated form (`def:testing:design-vector`), (`def:testing:design-events`), (`def:testing:shared-events`). The capacity, copy and close controls below use exact logical quantities from (`verif:cbor:foundation-root-controls`) and do not infer them from host allocation.

|Case and changed path|Input and independent expectation|Observation and limit|
|---------------------|---------------------------------|---------------------|
|`selected-array-not-first`, `root.rs`|Description with an unrelated first rule and selected array rule; literal valid array and one element mismatch.|Checked root and selected form on success; located element failure on mismatch; owned/borrowed parity.|
|`scalar-and-bytes`, `root.rs`|Selected scalar, map with non-unsigned key and fixed-length byte root; exact CBOR bytes and expected paths.|No map envelope, no text/byte conversion, and original byte payload retained.|
|`productive-cycle`, `root.rs`|Nested child recursion succeeds; same-position recursive alias refuses during preparation.|No fixed recursion quota or fabricated exhaustion; accounted continuation.|
|`unsupported-reachable`, `root.rs`|Recognized unsupported control on selected rule versus same control on unused rule.|Selected preparation refuses `Unsupported`; unrelated rule does not block.|
|`invalid-reachable-operands`, `root.rs`|A reachable regex operand refused as syntax by the admitted dependency and a reachable byte or text literal refused by `decode_literal`, beside valid and unused-rule neighbours.|Preparation returns located `InvalidPattern` and `InvalidLiteral` respectively; a valid float literal remains `Unsupported`, and an operational stop before either judgment retains its class (`dec:cbor:foundation-supported-domain`).|
|`accepted-set-binding`, `root.rs`|A raw byte position and a stricter accepted-set position with grammar, edition, exclusions and admitted complete-slice supplier.|`accepted_set_at` lends no binding for raw bytes and the retained identity, exclusions, evidence, position and supplier for the stricter position; a complete-slice nonmember never becomes a checked `AcceptedBytes` (`def:documents:foundation-accepted-set-binding`).|
|`empty-registry-lookup`, `root.rs`|Resolve a predicate query for an unknown identifier through crate-private `resolve` on `AdmittedRegistry::empty()`.|One 20-W terminal miss action returns `Unknown`, with no supplier call or resident request (`dec:adapters:registry-boundary`), (`dec:execution:account-logical-lookup`).|
|`empty-registry-check`, `root.rs`|Prepare and check a built-in array rule against `AdmittedRegistry::empty()`.|The built-in rule checks normally without an extension supplier (`dec:adapters:registry-boundary`).|
|`root-definition-refusals`, `root.rs`|Selector naming an absent rule; selector with the wrong generic arity; selector binding an admitted generic argument, with a value of the bound type and one outside it.|`MissingRule` and `InvalidArgument` at preparation with no contract; the instantiated rule checks the bound argument type (`cav:cbor:foundation-capability-status`).|
|`typing-handoff`, `root.rs`|The same bytes checked under two roots that select different numeric categories, and a union position that needs one interpretation.|Distinct immutable `CodecTyping` per root; the union position uses completed unique selection, returning its branch or `CheckFailure::Selection(SelectionFailure::Ambiguous)` for overlap, with no first-branch fallback.|
|`borrowed-owned-stop`, `borrowed.rs`|Same exact source under owned and borrowed access; the next prescribed child admission exceeds the bounded allowance by one unit.|Both routes remain incomplete, return no checked token, retain exact path and first failure; the recorder confirms no later productive event under the refusing account.|
|`child-origin-lifetime`, `borrowed.rs`|Checked array child and a compiler-negative attempt to let it outlive input or contract.|Child keeps complete origin; compile failure checks lifetime rather than a runtime mock.|
|`prepared-content-identity`, `root.rs`|Prepare the same exact description twice, then change only root arguments and admitted extension bindings.|Equal contract identities for equal octets; separate plan applicability refuses changed arguments or bindings before candidate work (`dec:cbor:foundation-plan-binding`).|
|`prepared-capacity-close`, `root.rs`|First insert and doubling of each preparation sequence; pop and push a frame; succeed and refuse after retained growth.|Each 128-byte slot sequence starts at zero capacity, first requests four slots and doubles; replacement admits full new capacity and copies occupied slots at `20*B(128*n)` W. Compare retained `128 + 128*(Cpositions+Cedges+Cbindings)` and scratch `128 + 128*(Centered+Cframes)` extents; plain disposal adds no closing charge, while any actual supplier obligation keeps its own checkpoint (`dec:cbor:foundation-preparation-storage`), (`dec:cbor:foundation-prepared-extent`), (`dec:cbor:foundation-preparation-closing`).|
|`selected-form-copy`, `root.rs`|Retain completed selected-form evidence, then request a second copy with more branch and path steps and refuse one admission. Also copy private literal evidence of b = 14 selections with p = 0 and with p = 1 path steps, on either side of the first block boundary.|For b selections and p path steps, request `Q = 128 + 64*b + 8*p` bytes, charge `20 + 20*b + 20*p + 40*B(Q)` W, and expose no copied form on refusal; moving an already retained form adds no copy request. For b = 14 and p = 0 the request is 1,024 bytes and the total 340 W; for b = 14 and p = 1 they are 1,032 bytes and 400 W (`dec:cbor:foundation-selected-form-capacity`).|

**Procedure (Verification selection)** · `alg:cbor:selected-root-guide-verification` On an implementation tree, run the repository `ci/check.sh` entry and inspect its named `lint-document`, `clippy-all-features-release`, `tests`, `test-document-declarations`, `test-document-declarations-release` and `test-document-hash-support-release` steps. Then run the focused document rows of (`tab:testing:shared-support-commands`) in gate and release profiles for selected-root unit, owned/borrowed agreement and compiler-negative lifetime controls. Record actual tool revision, feature selection, exit and wall; a guide declaration supplies no build evidence (`dec:testing:design-commands`), (`rule:practice:documentation-verification`).

**Caveat (Evidence limit)** · `cav:cbor:selected-root-guide-evidence-limit` The selected cases show the named paths and broken controls, not universal recursion or backed-extent correctness. Static inspection must also rule out fixed parser depth, pattern-follow, stack, diagnostic, owned and borrowed limits on advertised routes. Real native provider and account implementation, not a copied fixture, are required before the checker can claim readiness (`dec:transport:foundation-readiness-notices`).

**Caveat (Deferred combinations)** · `cav:cbor:selected-root-guide-deferred` One further test is deferred in the form of (`def:testing:deferred-test`). Owning change: `pn-document` selected-root checking. Scenario: generated combinations of nested recursive rules, generic instantiations and array/map nesting at depths beyond the focused cases, under owned and borrowed access with bounded and unbounded allowance. At risk: (`dec:transport:foundation-readiness-notices`) and (`rule:cbor:borrowed-checked-traversal`). Failure it could reveal: a hidden depth or stack limit, or an owned/borrowed verdict or path divergence, on a combination the focused cases do not reach. Present evidence and its limit: the focused cases and the static path inspection above, which cover only the named shapes. Outside the focused floor because that floor needs one control per designed path, not combinatorial coverage. Trigger: before a selected-root readiness claim, or on any change to the plan evaluator's frame kinds; owner: the `pn-document` test owner; form: a property test over generated descriptions and values. The status entry's owner records it in the completion record when the focused paths land (`rule:practice:completion-record`).

## Integration requests · `sec:cbor:selected-root-guide-integration`

**Requirement (Document package integrator)** · `req:cbor:selected-root-guide-document-integration` `pn_document::evaluation` re-exports `RetainedTheory`, `prepare_syntax_retained`, the selected-root preparation and checking operations, `check_owned_form`, `retain_selected_form`, selected-form owners, accepted-set binding, checked views and their failure types from the crate-private `root` and retained-intake modules. The retained intake is distinct from legacy `PreparedTheory`; its owner and failure keep independent parsed-model and source lifetimes, and existing whole-description callers retain the legacy behavior (`dec:cbor:foundation-description-intake`). The common evaluator in `evaluation/root.rs` and `evaluation/borrowed.rs` reads the native access trait and applies standard controls with located mismatch or original operational refusal, not a bare Boolean. Shared integration follows (`impl:cbor:foundation-root-reuse`), (`rule:testing:shared-file-owner`).

**Requirement (Syntax package owner)** · `req:cbor:selected-root-guide-syntax-integration` If `pn-cddl-serde` must adapt a syntax call for the selected-root input, its syntax-package owner edits its own `src/` files, preserving the explicitly accounted retained resolved-syntax owner and its original source/span and resolver-resource retention. The CDDL syntax guide places its common-account adapter in `packages/document/src/cddl_account.rs`, which is outside this guide's integration surface. No new Serde dependency is needed merely to check a prepared description (`rule:cbor:runtime-descriptions`), (`sig:cbor:foundation-root-interface`).

**Requirement (Test and repository integrators)** · `req:cbor:selected-root-guide-test-integration` The `pn-document` test owner places focused selected-root cases in `root.rs` and borrowed agreement tests, with a compiler-negative child-lifetime consumer. The existing `test-support` feature forwards `pn-cbor-serde/test-support`; its recorder observes logical capacity requests, admissions, refusals and real adapter results, without an injected host allocation failure or a returned result for failed memory supply (`sig:execution:account-recorder-interface`), (`dec:execution:account-host-allocation`). Fixture owners supply data-only CBOR and CDDL vectors under (`def:testing:design-vector`), and the package's named gate steps select their applicable feature/profile graph (`dec:testing:shared-features`), (`dec:testing:design-commands`).

## Compatibility and conditions · `sec:cbor:selected-root-guide-closure`

**Argument (Compatibility)** · `arg:cbor:selected-root-guide-compatibility` The selected-root API takes an explicit selector and does not infer a root from rule order. Legacy `judge_map`, `matches_value`, `prepare_borrowed` and `satisfies_view` retain their documented map-root meanings for their callers; the common plan supplies the matching judgment for supported selected routes. A checked view retains contract and origin without renaming bytes, normalizing source or inferring a stable Rust struct. A different root can change conformance and deterministic typing for identical bytes, so plan applicability compares exact description content, root, arguments, admitted extensions and position, while value-specific selection is checked for each input (`rule:cbor:runtime-descriptions`), (`dec:cbor:foundation-plan-binding`), (`def:cbor:native-values-typing-lifetime`).

**Argument (Located contract refusals)** · `arg:cbor:selected-root-guide-failure-refinements` A zero-progress recursive revisit refuses preparation as `RootFailure::NonproductiveDefinition` (`tab:cbor:foundation-structural-domain`). A reachable pattern whose admitted regex dependency refuses its syntax is `RootFailure::InvalidPattern`, and a reachable byte or text literal whose spelling the syntax provider cannot decode is `RootFailure::InvalidLiteral`; both are located contract errors at preparation, distinct from unsupported evaluator meaning and from an instance mismatch. An operational failure before either judgment retains its original class (`dec:cbor:foundation-supported-domain`), (`def:transport:foundation-checked-outcomes`).

**Open Question (Provider joins)** · `open:cbor:selected-root-guide-joins` Unresolved: qualification of the integrated CDDL account provider and concrete generic-argument carrier. Settles with (`open:cddl:concrete-account-binding`). Unresolved: the declaration form from which a nonempty association operand's checked requirements are read. Settles with (`open:constraints:descriptor-requirements-form`). Unresolved: the module path and owner transition of the ordinary `OwnedByteLease` passed to `check_owned_form`, with the accessor by which `OwnedSelectedForm` lends its bytes. Settles with (`open:execution:account-typed-byte-lease`). An admitted regex plan keeps only its actual provider closing duty; qualification of its retained owner follows (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`). No guessed type substitutes for these joins (`crit:practice:finished-set`).

**Open Question (Readiness evidence)** · `open:cbor:selected-root-guide-readiness` The selected-root facility's supported target includes named roots, admitted generic arguments, unwrapping, ordinary and uniquely selected alternatives, the identified descriptor control and explicitly declared encoded children. A reachable construct outside an implemented route refuses as `Unsupported`; an unused rule does not impose a capability (`tab:cbor:foundation-structural-domain`), (`dec:cbor:foundation-supported-domain`). Readiness still requires evidence that advertised owned and borrowed paths have no hidden fixed depth or follow cap, retain complete origin and pass the qualifying gates; extension suppliers and typed documents keep their own qualification (`dec:transport:foundation-readiness-notices`), (`cav:cbor:foundation-capability-status`).

**Caveat (Evidence status)** · `cav:cbor:selected-root-guide-evidence-status` Guide declarations describe the selected-root contract; a readiness claim also requires implementation and qualifying gate evidence for the advertised routes (`rule:practice:development-order`), (`dec:transport:foundation-readiness-notices`).
