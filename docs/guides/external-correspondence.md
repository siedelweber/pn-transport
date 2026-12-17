# External correspondence and complete subject binding · `guide:documents:external-correspondence`

**Abstract (Boundary)** · `abst:documents:external-correspondence` `pn-document` shall check an external native slice against its declared accepted set, admit a supplier's two inverse mappings, check the resulting complete document, and retain the exact instance and mapping binding. Reconstruction shall compare that binding and check the complete reconstructed slice before exposing bytes or beginning output. Subject binding shall retain the complete instance through a selected declared reading, including when that reading projects only part of its preimage (`sig:documents:foundation-correspondence-interface`), (`dec:documents:foundation-correspondence-admission`), (`sig:composition:foundation-binding-interface`), (`rule:composition:complete-instance-subject-binding`).

## Interface contract · `sec:documents:external-correspondence-interface`

**Decision (Module and providers)** · `dec:documents:external-correspondence-module` The private `pn_document::binding::correspondence` and `pn_document::binding::subject` modules implement the declarations below; `pn_document` re-exports their public items. The public feature is `naming`, which selects the hash protocol. The productive receiver is the selected `&pn_cbor_serde::account::Lane<'_>`; a serial caller obtains it from `LaneAccount::root` or `OwnedAccount::root_lane`, and nested calls pass their selected lane (`dec:execution:account-shared-borrow`). Every public type of both listings implements `Debug`, because `pn-document` warns on `missing_debug_implementations` (`packages/document/src/lib.rs:5`) and its Clippy selection denies warnings; a hand-written implementation writes no private provider field whose type does not implement `Debug`. The selected-root guide renders `PreparedContract`, `CheckedView`, `SelectedForm`, `RetainedSelectedForm`, `ContractIdentity`, `AcceptedSetBinding` and failures at `pn_document::evaluation` (`sig:cbor:selected-root-guide-root`), (`sig:cbor:selected-root-guide-check`), (`sig:documents:selected-root-guide-accepted-set`), (`dec:cbor:foundation-selected-form-transfer`). The naming guide renders `ResolvedNameType`, `ResolvedName`, `RetainedSubject`, `NameCheck`, `FinishedReading`, `check_name` and `name_subject` at the crate root (`sig:composition:declared-names-declarations`), (`sig:composition:declared-names-reading`). The output-session guide renders `OutputSession`, `OutputSink` and `OutputWrite` at `pn_cbor_serde::observation`, with the document re-export at `pn_document::adapters::observation` (`sig:adapters:source-observation-output-session`). The admitted evaluator's complete-slice call is the predicate adapter guide's responsibility (`dec:adapters:slice-membership`), (`sig:adapters:predicate-guide-call`). `NativeBytes` and `ByteLease` use the existing crate-root re-exports; the exact reconstructed-byte return through `NativeBytes` belongs to this guide's leaves (`impl:documents:foundation-correspondence-reuse`).

**Caveat (Accepted-byte provider)** · `cav:documents:external-correspondence-accepted-join` Unresolved: the exact `AcceptedBytes` constructor, lifetime, checked-position access and failure type for raw or stricter bytes. Settles with (`def:documents:foundation-accepted-set-binding`). The accepted-byte-sets guide declares that carrier and check. The correspondence wrapper consumes the completed member token and does not create one from a supplier assertion; the member check belongs to its construction sequence (`dec:documents:foundation-correspondence-admission`). The selected-root guide already declares the prepared `AcceptedSetBinding` and its position lookup (`sig:documents:selected-root-guide-accepted-set`).

**Signature (Supplier and declaration)** · `sig:documents:external-correspondence-supplier` The supplier implements only forward and reverse mapping. `CompleteCandidate` is exact complete document bytes, not a checked view or token. The library owns its decoding, selected-root and constraint checks, and private complete-instance construction. `ReverseCandidate` is exact native bytes retained for complete-slice membership. Both candidate forms preserve the supplier's original failure separately from the account stop. The declaration fixes accepted set, contract/root/form, mapping identifier and unsigned edition, reading form identifier, the selected admission identifier and unsigned edition of each mapping operation, and both-law evidence; a fixture does not establish a whole-domain law (`dec:documents:foundation-correspondence-admission`), (`rule:documents:external-correspondence-support`), (`dec:execution:account-selected-cost-identity`). A mapping-binding mismatch is the located `OperationFailure::Nonconforming` whose `ConstraintFailure::contract` is `"mapping-binding-mismatch"`, carried by `CorrespondenceRefusal::Operation` and returned directly by `reconstruct_into` (`dec:documents:foundation-mapping-binding`). The exact candidate carrier and supplier-return spelling below are frozen Rust renderings delegated by that decision; they add no second checker or byte store (`impl:documents:foundation-correspondence-reuse`).

```rust
// packages/document/src/binding/correspondence.rs; feature "naming"
use crate::evaluation::{AcceptedSetBinding, CheckedView, ContractIdentity, PreparedContract, SelectedForm};
use crate::{ByteLease, NativeBytes};
use pn_cbor_serde::account::{Lane, OperationFailure, Stop};

pub struct CorrespondenceDeclaration<'contract> {
    pub mapping_id: &'contract [u8],
    pub mapping_edition: u64,
    pub accepted_set: Option<&'contract AcceptedSetBinding<'contract>>,
    pub contract: &'contract PreparedContract<'contract>,
    pub reading_form_id: &'contract [u8],
    pub forward_cost_id: &'contract [u8],
    pub forward_cost_edition: u64,
    pub reverse_cost_id: &'contract [u8],
    pub reverse_cost_edition: u64,
    pub whole_domain_evidence: &'contract str,
}
pub struct CompleteCandidate { bytes: ByteLease }
pub struct ReverseCandidate { bytes: NativeBytes }
pub struct ReconstructedWrite<'bytes> { bytes: &'bytes [u8], checked_extent: u64 }
impl pn_cbor_serde::observation::OutputWrite for ReconstructedWrite<'_> {
    fn logical_extent(&self) -> pn_cbor_serde::account::Count {
        pn_cbor_serde::account::Count::from_u64(self.checked_extent)
    }
}
pub enum CorrespondenceRefusal<'contract, 'account> {
    Nonmember,
    Unsupported,
    EvidenceUnavailable,
    Check(crate::evaluation::CheckFailure<'contract, 'static, 'account>),
    Operation(OperationFailure),
    Stop(Stop<'account>),
}
pub trait CorrespondenceSupplier {
    fn forward(&self, native: &[u8], lane: &Lane<'_>) -> Result<CompleteCandidate, OperationFailure>;
    fn reverse(&self, checked: &CheckedView<'_, '_>, form: &SelectedForm,
        lane: &Lane<'_>) -> Result<ReverseCandidate, OperationFailure>;
}
pub struct Correspondence<'supplier, 'contract, S: CorrespondenceSupplier> {
    supplier: &'supplier S,
    declaration: CorrespondenceDeclaration<'contract>,
}
impl<'supplier, 'contract, S: CorrespondenceSupplier> Correspondence<'supplier, 'contract, S> {
    pub fn admit<'account>(supplier: &'supplier S, declaration: CorrespondenceDeclaration<'contract>,
        lane: &Lane<'account>) -> Result<Self, CorrespondenceRefusal<'contract, 'account>>;
    pub fn declaration(&self) -> &CorrespondenceDeclaration<'contract>;
    pub fn construct<'input>(&self, native: &'input [u8],
        contract: &'contract PreparedContract<'contract>, lane: &Lane<'input>)
        -> Result<crate::CompleteInstance<'input, 'contract>, CorrespondenceRefusal<'contract, 'input>>;
    pub fn reconstruct<'input>(&self,
        complete: &crate::CompleteInstance<'input, 'contract>,
        contract: &'contract PreparedContract<'contract>, lane: &Lane<'input>)
        -> Result<NativeBytes, CorrespondenceRefusal<'contract, 'input>>;
    pub fn reconstruct_into<'input, K: core::fmt::Debug>(&self,
        complete: &crate::CompleteInstance<'input, 'contract>,
        contract: &'contract PreparedContract<'contract>,
        sink: &mut K, lane: &Lane<'input>) -> Result<(), OperationFailure>
    where for<'write> &'write mut K:
        pn_cbor_serde::observation::OutputSink<ReconstructedWrite<'write>>;
}
```

**Caveat (Supplier return and output joins)** · `cav:documents:external-correspondence-supplier-join` The supplier's admitted `forward` and `reverse` calls must use the evaluator's scoped permit or a finite atomic quote and workspace roster; a bare opaque Rust callback is not admitted (`sig:constraints:foundation-extension-accounting`), (`def:execution:account-supplied-action`). The listing fixes ownership and call roles, while the concrete admission handle is a partial freeze: Unresolved: the admitted supplier entry and permit types that bind both mapping operations to their published cost identities. Settles with (`tab:transport:foundation-production-dependencies`). Extension discovery and admission supplies admitted accounting adapters there, while (`dec:adapters:registry-boundary`) lists no mapping role. `ReconstructedWrite` stores the checked logical octet extent before output and supplies no output protocol; the existing output session owns that protocol (`dec:adapters:output-session`). Unresolved: the admitted sink-entry type passed to `OutputSession::begin`. Settles with (`tab:transport:foundation-production-dependencies`), as the output session's own joined boundary states (`arg:adapters:source-observation-joined-boundaries`). The session takes `&mut K` as its sink, so a caller implements `OutputSink<ReconstructedWrite<'_>>` for `&mut` of its own sink type, which the orphan rule admits because `&mut` is a fundamental type; no adapter type is declared. The wrapper opens the session only after completed membership, preserving the caller's sink borrow and accepted prefix on failure (`sig:documents:foundation-streaming-reconstruction`), (`def:adapters:sink-failure`).

**Signature (Complete instance and binding)** · `sig:composition:external-correspondence-subject` `CompleteInstance` is a private checked holder. Its `'input` lifetime is the common lower bound for the input loan and the borrowed account reservation; the account may outlive that loan. The runtime variants retain either a borrowed checked view or constructed complete bytes with independently retained selected form, plus the original native slice and binding tuple. The same private holder admits later typed and publication variants from their own completed evidence. `BoundSubject` borrows that holder, and its name result owns a completed naming carrier. A wrong expected name exposes no bound handle. These declarations render (`sig:composition:foundation-binding-interface`), (`dec:composition:foundation-typed-completion`), (`dec:composition:foundation-publication-binding`), (`dec:execution:account-retained-binding`) and (`sig:execution:account-retained-return-interface`).

```rust
// packages/document/src/binding/subject.rs; feature "naming"; crate-root re-exports
use crate::evaluation::{CheckedView, ContractIdentity, PreparedContract, RetainedSelectedForm};
use crate::{FinishedReading, NameCheck, ResolvedName, ResolvedNameType, RetainedSubject};
use pn_cbor_serde::account::{Lane, OperationFailure, RetainedReservation, Stop};
use super::correspondence::CorrespondenceDeclaration;

pub struct CompleteInstance<'input, 'contract> {
    backing: CompleteBacking<'input, 'contract>,
    contract: &'contract PreparedContract<'contract>,
    identity: ContractIdentity,
    hold: RetainedReservation<'input>,
}
enum CompleteBacking<'input, 'contract> {
    Borrowed { checked: CheckedView<'input, 'contract> },
    Constructed { bytes: crate::ByteLease,
        form: RetainedSelectedForm<'input, 'contract, 'input>,
        native: &'input [u8], binding: MappingBinding<'contract> },
}
struct MappingBinding<'contract> { declaration: CorrespondenceDeclaration<'contract> }
impl<'input, 'contract> CompleteInstance<'input, 'contract> {
    pub fn contract(&self) -> &PreparedContract<'contract>;
    pub fn identity(&self) -> &ContractIdentity;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'input>>;
}
pub enum Selection<'support> {
    Unnamed,
    FullExternal(&'support ResolvedNameType<'support>),
    ProjectedExternal(&'support ResolvedNameType<'support>),
    CompleteDocument(&'support ResolvedNameType<'support>),
}
pub enum BindingRefusal<'account> {
    WrongExpectedName, WrongReadingForm, ContractMismatch, Unavailable,
    Operation(OperationFailure), Stop(Stop<'account>),
}
enum BoundName<'binding, 'contract, 'account> {
    Checked(NameCheck<'binding, 'contract, 'account>),
    Generated(FinishedReading<'binding, 'contract, 'account>),
}
pub struct BoundSubject<'binding, 'input, 'contract, 'account> {
    instance: &'binding CompleteInstance<'input, 'contract>,
    name: Option<BoundName<'binding, 'contract, 'account>>,
}
pub fn bind_subject<'binding, 'input, 'contract, 'account>(
    instance: &'binding CompleteInstance<'input, 'contract>,
    selection: Selection<'binding>, expected: Option<&'binding ResolvedName<'binding, 'binding>>,
    lane: &Lane<'account>)
    -> Result<BoundSubject<'binding, 'input, 'contract, 'account>, BindingRefusal<'account>>;
impl<'binding, 'input, 'contract, 'account> BoundSubject<'binding, 'input, 'contract, 'account> {
    pub fn instance(&self) -> &'binding CompleteInstance<'input, 'contract>;
    pub fn name_check(&self) -> Option<&NameCheck<'binding, 'contract, 'account>>;
    pub fn generated(&self) -> Option<&FinishedReading<'binding, 'contract, 'account>>;
    pub fn claims_uniqueness(&self) -> Option<bool>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Caveat (Private holder and naming joins)** · `cav:composition:external-correspondence-joins` The public complete holder keeps the design's two lifetimes by tying its borrowed reservation to `'input`; a shorter lane-handle loan does not shorten that account lifetime (`sig:composition:foundation-binding-interface`), (`sig:execution:account-retained-return-interface`). Unresolved: qualification of the retained owner lifetime in the selected-form and complete holder providers. Settles with (`open:execution:account-retained-owner-lifetime`). Typed and publication providers add their completed variants without a public constructor here (`dec:composition:foundation-typed-completion`), (`dec:composition:foundation-publication-binding`). Unresolved: the complete-provider borrow and `CompleteBytes` backing that `RetainedSubject::borrow_complete` takes for this holder, the `SubjectOrigin` it receives, and where that borrowed subject lives while `NameCheck` or `FinishedReading` borrows it for `'binding`: `bind_subject` receives only the complete holder, which retains no subject, so a subject made inside the call cannot be lent for `'binding`. Settles with (`open:composition:naming-integration`). Unresolved: crate-visible accessors for a resolved name type's input form and uniqueness flag, which `ResolvedNameType` keeps in its private declaration and `bind_subject` needs for the form check and for a generated name's flag. Settles with (`open:composition:naming-integration`). The declared-names guide supplies them (`sig:composition:declared-names-subject-constructors`); this guide does not duplicate that carrier. Gap: `retain_selected_form_borrowed` returns a `RetainedSelectedForm` whose origin borrows the checked bytes, and constructed bytes are the holder's own `ByteLease`, so `CompleteBacking::Constructed` has no selected-form carrier for `'input` without a self-borrow; no labelled question names this. The owner of (`sig:composition:foundation-binding-interface`), with the selected-root owner of (`dec:cbor:foundation-selected-form-transfer`), supplies that carrier, and `construct` returns no constructed instance until it exists. Unresolved: the exact `NativeBytes` return's retained close authority under a bare return name. Settles with (`open:execution:account-owned-promotion`). The Foundation return name remains fixed, but its owned provider is not admitted; the borrowed complete-holder path needs no owned promotion (`sig:documents:foundation-correspondence-interface`), (`sig:execution:account-retained-return-interface`). Gap: the source `NativeBytes` is generic over `NativeNameRole` and builds its name eagerly (`packages/document/src/publication.rs:53`), and the adapted declaration that `ReverseCandidate` and `reconstruct` name, with its role parameter, its constructor from a retained reverse candidate and its consuming close, is not yet declared. It belongs to this guide under (`impl:documents:foundation-correspondence-reuse`) and is declared with the owned provider above.

**Table (Declaration status)** · `tab:documents:external-correspondence-status` Each declaration above has one status. A declaration described as frozen gives a required Rust surface under its cited design; a partial freeze keeps the named provider join explicit (`dec:transport:component-guide-boundary`).

|Declaration|Status and ground|
|-----------|-----------------|
|`CorrespondenceDeclaration`, `MappingBinding`, `Correspondence::declaration`|Frozen; retained tuple and zero library-assigned edition (`dec:documents:foundation-mapping-binding`), (`dec:transport:stable-identities`).|
|`CompleteCandidate`, `ReverseCandidate`, `CorrespondenceSupplier`, `Correspondence::admit`|Partial freeze; two data-producing operations and library admission are fixed, concrete admitted entry and permit await (`dec:documents:foundation-correspondence-admission`), (`tab:transport:foundation-production-dependencies`).|
|`CorrespondenceRefusal`|Partial freeze; outcome classes are fixed, exact accepted-byte and checker failure carriers await their providers (`dec:cbor:foundation-outcome-carriers`), (`def:documents:foundation-accepted-set-binding`).|
|`Correspondence::construct`|Partial freeze; membership, forward call, complete check and result are fixed; accepted-byte check carrier awaits its guide, and a constructed result awaits the selected-form carrier gap above (`dec:documents:foundation-correspondence-admission`), (`dec:cbor:foundation-selected-form-transfer`).|
|`Correspondence::reconstruct`|Partial freeze; binding comparison, reverse call, complete membership and exact-byte return are fixed, while the adapted `NativeBytes` declaration and its retained close authority wait on the owned provider (`dec:documents:foundation-correspondence-admission`), (`impl:documents:foundation-correspondence-reuse`), (`open:execution:account-owned-promotion`).|
|`ReconstructedWrite`, `Correspondence::reconstruct_into`|Partial freeze; one logical byte write, ordered phases and completed output are fixed; the admitted sink entry awaits its provider (`sig:documents:foundation-streaming-reconstruction`), (`tab:transport:foundation-production-dependencies`).|
|`CompleteInstance`, `CompleteBacking`, `CompleteInstance` accessors and close|Partial freeze; two lifetimes, private evidence and consuming close are fixed; the constructed variant's selected-form carrier is the gap above, and the retained owner's qualification evidence remains (`sig:composition:foundation-binding-interface`), (`sig:execution:account-retained-return-interface`), (`open:execution:account-retained-owner-lifetime`).|
|`Selection`, `BindingRefusal`, `BoundName`, `BoundSubject`, `bind_subject`, `BoundSubject` accessors and close|Partial freeze; declared reading, expected comparison and retained instance are fixed; the borrowed retained subject's constructor, origin and storage and the form and flag accessors await naming (`sig:composition:foundation-binding-interface`), (`open:composition:naming-integration`).|

## Checked sequence and ownership · `sec:documents:external-correspondence-sequence`

**Algorithm (Admission and construction)** · `alg:documents:external-correspondence-construct` Admit the immutable mapping declaration only with its selected raw or stricter accepted set, compatible prepared contract and form, both cost entries and whole-domain evidence. Before stable release, a library-assigned mapping edition is zero; a consumer-supplied semantic edition retains its supplied value. Construction checks native membership over the entire borrowed slice, distinguishing raw bytes from the stricter supplier's member, nonmember, unsupported, evidence-unavailable and unfinished judgments. Only completed membership permits the forward call. The forward candidate is decoded and checked through the common selected root and constraints before the private complete holder is made. The holder retains the original native slice and exact mapping binding. A failed stage exposes neither a candidate as complete nor a successful mapping, and returns untransferred caller input or an owner carrying the failure (`dec:documents:foundation-correspondence-admission`), (`def:documents:foundation-accepted-set-binding`), (`dec:adapters:slice-membership`), (`dec:execution:foundation-logical-order`), (`dec:execution:account-retained-binding`).

**Algorithm (Mapping comparison)** · `alg:documents:external-correspondence-binding` Retain and compare, in order, mapping identifier and unsigned edition; raw-versus-stricter tag, accepted-set supplier semantic identifier and edition and selected cost identity; document plan compatibility operands; reading-form identifier; and forward and reverse selected cost identities. Plan comparison uses exact contract bytes, root, arguments, admitted extensions, profile and selected branch routes with contract positions and input paths in the prescribed order. Compare identifier lengths first and then equal-length octets in fully admitted logical blocks; compare tags as scalars and editions as naturals. Stop at the first mismatch, returning located `Nonconforming` with `mapping-binding-mismatch` before the reverse supplier call. A physical cache or reused Rust address changes neither trace nor answer (`dec:documents:foundation-mapping-binding`), (`def:cbor:native-values-typing-lifetime`), (`dec:cbor:foundation-plan-binding`), (`dec:execution:account-logical-reuse`).

**Algorithm (Reconstruction)** · `alg:documents:external-correspondence-reconstruct` After binding comparison, admit the reverse supplier call and retain its complete exact bytes in the existing `NativeBytes` backing. For a stricter set, materialize the complete contiguous slice and run complete-slice membership before exposing bytes or opening output; raw bytes require no membership call. Buffered success returns `NativeBytes` only after all checks. Streaming uses that same retained backing as one logical byte write from offset zero, with consecutive blocks of at most 1,024 octets; an empty reconstruction still begins and finishes the output session. It calls begin, append and finish through the admitted `OutputSession`, with no flush. Each source or output dependency site receives the one prescribed suspension/resumption pair, including immediate readiness. Host fragments and polls do not select charges or additional pairs. Partial acceptance retains its prefix and remaining owner; a write or finish failure yields no completed reconstruction. The positive finite non-progress bound defaults to 64 and is cumulative across attempts; the limiting unsuccessful attempt yields `ActionEnded` with prepaid settlement, independently of allowance exhaustion. Successful finish and settlement precede success (`sig:documents:foundation-streaming-reconstruction`), (`dec:adapters:slice-membership`), (`dec:adapters:output-session`), (`def:adapters:sink-failure`), (`dec:adapters:finite-actions`), (`def:execution:account-action-ending`), (`dec:execution:account-logical-suspension`).

**Algorithm (Subject binding)** · `alg:composition:external-correspondence-bind` `Selection::Unnamed` retains the acquisition and complete instance without a naming call, generated digest or uniqueness claim. An external selection validates the resolved procedure's external input form and uses the exact reconstructed full preimage or its declared projection. A complete-document selection validates the deterministic-document form and uses complete declaring bytes. Each named call starts a fresh reading; an expected name uses `check_name`, and no expected name uses `name_subject`. A mismatch exposes no bound association. The single uniqueness flag comes from the resolved declaration; a false flag checks only this retained instance, while a true-flag collision of one name with different complete bytes triggers naming's release-enabled encounter assertion. Equal projected bytes never exchange complete holders (`sig:composition:foundation-binding-interface`), (`dec:composition:naming-bindings`), (`rule:composition:honour-the-uniqueness-flag`), (`rule:composition:release-enabled-uniqueness-assertion`).

**Table (Owner and ending)** · `tab:documents:external-correspondence-ownership` Retained ownership follows the account's holder, disposal and settlement rules, including an independently inspectable close failure (`dec:execution:account-retained-holder`), (`dec:execution:account-value-disposal`), (`dec:execution:account-release-signals`). A later `reconstruct`, `reconstruct_into` or `bind_subject` call passes its lane only for that call's new reservations and transfers no reservation the complete holder retains, so the holder's reservation keeps its originating account and settlement lane (`dec:execution:account-capability-identity`).

|State|Owner and close|
|-----|---------------|
|Borrowed native input|Caller retains the slice; a successful complete holder borrows it and its contract. A failed construction does not consume them.|
|Forward or reverse candidate|Wrapper owns untransferred bytes and supplier cause; failed checking retains or closes the candidate, without a complete token.|
|Complete instance|Holder keeps complete backing, selected form, contract, mapping binding and original reservation. Its consuming `close` returns the same owner on pending or failed release, and `close_failure` lends the cause.|
|Named bound subject|Borrows the exact complete holder and owns its completed `NameCheck` or `FinishedReading`; its consuming close settles that naming owner.|
|Unnamed bound subject|Borrows the complete holder; it owns no naming result and closes without a naming action.|
|Partial output|`OutputSession` owns accepted prefix, remaining input and sink for reserved close; no complete token or success follows a failed append or finish.|

**Argument (Allowance and finite work)** · `arg:documents:external-correspondence-accounting` Every prescribed root, membership, mapping, check, copy, output, hash and close action uses the selected lane, with its provider trace concatenated in serial order. The receiver chooses the charge's account coordinate, never its quantity. Reservations use published logical roles, including selected-form `R = 128 + 64*b + 8*p + 4*L` logical bytes for b selections, p path steps and L normalized limbs. The reconstructed complete slice is acquired under (`dec:cbor:native-values-materialization`), each copied extent pays (`def:execution:account-logical-materialization`), output delivers 1,024-octet logical blocks under (`dec:execution:account-logical-delivery`), and supplier output and workspace use the roles and extents of its admitted quote or permit (`sig:constraints:foundation-extension-accounting`). No charge uses native size, process state, physical cache, page or host partition. An implementation may change physical scheduling only while preserving the same prescribed action, refusal point, result, retained owner and settlement. Exact ceiling arrival is allowed; refusal of a further allowance prevents new productive work in all lanes of that account, without affecting another account (`dec:cbor:foundation-selected-form-capacity`), (`dec:execution:account-logical-quantities`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`).

## Files and integration requests · `sec:documents:external-correspondence-integration`

**Requirement (Source leaves)** · `req:documents:external-correspondence-leaves` Put the supplier admission and checked wrapper in `packages/document/src/binding/correspondence.rs`, and the private complete holder, selection and bound result in `packages/document/src/binding/subject.rs`. Put private constructor controls in those leaves and public literal controls in `packages/document/tests/external_correspondence.rs`. An owner-local neutral length-prefixed supplier fixture may live in `packages/document/src/test_support/external_correspondence.rs` under `test-support`. Reuse the selected-root checker, accepted-byte reader, admitted evaluator, native-byte utility, naming reader and output session, each at its owner (`impl:documents:foundation-correspondence-reuse`), (`rule:testing:shared-file-owner`).

**Requirement (Package integrator)** · `req:documents:external-correspondence-package` The `pn-document` package integrator adds the two private leaves to `packages/document/src/binding.rs` and public crate-root re-exports to `packages/document/src/lib.rs` under `naming`. The integrator adapts `packages/document/src/publication.rs` to this guide's adapted `NativeBytes` declaration once it is declared, so `reconstruct` returns exact `NativeBytes` through the existing utility without implicit name creation or a legacy fixed limit; its bytes and reservation keep the original owner. It adds the focused target and, when needed, the `test-support` leaf registration and manifest entry. The testing owner records the target and feature selection in `docs/testing.md` when implemented. No reverse dependency from `pn-document` to `pn-envelope` is introduced (`impl:documents:foundation-correspondence-reuse`), (`inv:architecture:dependencies-preserve-ownership-boundaries`), (`rule:testing:shared-file-owner`).

**Requirement (Other providers)** · `req:documents:external-correspondence-providers` The accepted-byte-sets guide supplies the checked token and failure; the predicate adapter guide binds its complete-slice call to the selected-root `AcceptedSetBinding`; the output-session owner supplies its admitted sink entry; the naming guide supplies the retained-subject constructor's provider borrow and the resolved form and flag accessors. This guide's builder supplies, with Accounting, the complete holder's compile, runtime and applicable Miri evidence for its borrowed retained binding, and the workspace toolchain owner admits the owned promotion provider before an owned complete result is exposed. These are provider changes at their own source owners, not new declarations here (`def:documents:foundation-accepted-set-binding`), (`open:documents:foundation-accepted-set-carrier`), (`sig:adapters:source-observation-output-session`), (`open:composition:naming-integration`), (`open:execution:account-retained-owner-lifetime`), (`verif:execution:account-retained-binding`), (`open:execution:account-owned-promotion`).

## Focused evidence · `sec:documents:external-correspondence-evidence`

**Table (Cases)** · `tab:documents:external-correspondence-cases` Independent literal expected bytes accompany each fixture; a round trip alone is insufficient (`verif:documents:foundation-correspondence-controls`), (`rule:testing:independent-expectations`).

|Case|Required assertion and broken control|
|----|-------------------------------------|
|Two laws|One compound document and literal native bytes satisfy both directions; a mapper that normalizes an alternate accepted spelling is rejected unless that spelling was excluded.|
|Malformed extent and exclusion|A short length-prefixed slice and a separately excluded stricter-set slice fail before forward mapping; unsupported evidence remains distinct from nonmembership.|
|Mapping identity|An unequal reverse cost identity refuses before reverse invocation; separately held equal declarations use the same charged comparison trace.|
|Complete-slice order|A stricter-set nonmember emits zero output bytes; a member begins output only after complete membership.|
|Output ending|Successful empty and nonempty output both finish without flush; partial append, finite non-progress ending and finish failure expose no complete result.|
|Binding and collision|Two distinct complete instances with one projected reading keep their own holders under a false flag; the true-flag encounter panics on different full bytes in debug and release.|
|Unnamed|The complete holder and origin remain, with zero naming starts.|

**Procedure (Verification selection)** · `alg:documents:external-correspondence-verification` Once provider code and the focused target exist, select its gate and release tests, the document suite and the document Clippy selection under `naming`, according to (`tab:testing:shared-support-commands`) and the repository's `ci/check.sh`. Run the actual accepted-set checker, root checker, admitted supplier and output session; an injected sink failure alone does not establish successful delivery. Restriction expectations are site-local unless several sites are covered by one stated invariant (`rule:testing:independent-expectations`).

```sh
cargo +nightly test -p pn-document --features derive,naming,test-support --test external_correspondence --offline --locked --profile gate
cargo +nightly test -p pn-document --features derive,naming,test-support --test external_correspondence --offline --locked --release
cargo +nightly test -p pn-document --features derive,naming,test-support --offline --locked --profile gate
cargo clippy -p pn-document --all-targets --no-default-features --features naming --no-deps --offline --locked --profile gate -- -D warnings
```

**Caveat (Build conditions)** · `cav:documents:external-correspondence-open` Unresolved: the accepted-byte token and checked refusal surface. Settles with (`def:documents:foundation-accepted-set-binding`). Unresolved: the admitted mapping permit and entry spelling. Settles with (`tab:transport:foundation-production-dependencies`). Unresolved: the admitted sink entry spelling. Settles with (`tab:transport:foundation-production-dependencies`). Unresolved: the retained naming handoff, its storage for `'binding`, and the form and flag accessors. Settles with (`open:composition:naming-integration`). Unresolved: the borrowed holder's qualification evidence. Settles with (`open:execution:account-retained-owner-lifetime`). Unresolved: the owned provider for `NativeBytes`' retained close authority. Settles with (`open:execution:account-owned-promotion`). The constructed variant's selected-form carrier and the adapted `NativeBytes` declaration are the gaps stated with the complete holder. These joins affect their callable paths; none authorizes a placeholder complete token or an unaccounted supplier call (`sig:documents:foundation-correspondence-interface`), (`sig:composition:foundation-binding-interface`).
