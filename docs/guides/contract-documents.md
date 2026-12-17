# Exact CDDL and query admission · `guide:documents:contract-documents`

**Abstract (Exact contract carriers)** · `abst:documents:contract-guide-scope` This guide specifies the CDDL document, CDDL query, exact contract reading and one supplied-candidate agreement required by [Typed document admission](../design/transport-document-admission.md) (`dec:documents:admission-production`) and [Transport documents](../design/transport-documents.md) (`rule:documents:two-deterministic-contract-kinds`). It specifies code to be built against `b62b3e629a100095542cfa3beab52416677aac4c`; the implementation status belongs to (`tab:transport:implementation-gaps`). A contract source remains its original bytes, while a model authored for publication obtains new bytes from native CDDL Serde. Neither route infers a schema from Rust fields or chooses a different CDDL rule to fit a value (`rule:documents:exact-cddl-text-body`), (`alg:documents:admission-cddl-head`).

## Interface contract · `sec:documents:contract-guide-interface`

**Decision (Ownership and status)** · `dec:documents:contract-guide-boundary` `pn-envelope` owns the two outer carriers and standalone framing; `pn-document` owns head, selected-root and candidate judgments and the reusable fixed CDDL-document definition (`dec:documents:admission-owners`). Each declaration below states its frozen or partial status at its listing; no declaration decides an open question of meaning. In particular, `pn_document::contracts` never imports `pn-envelope`, and callers of the private `pn-envelope` modules use crate-root re-exports. Every productive operation receives the caller's selected shared `&Lane<'_>`; a serial caller obtains it from `LaneAccount::root` or `OwnedAccount::root_lane`, and nested or forked calls pass that lane (`dec:execution:account-shared-borrow`). Every public type in these listings implements `Debug`, because both packages warn on `missing_debug_implementations` under the warnings-denied workspace lints (`rule:testing:lint-contract`); the derives rely on the `Debug` that the account, native, selected-root and naming providers give their public types (`dec:execution:account-public-traits`), (`sig:cbor:native-guide-handles`), (`sig:cbor:selected-root-guide-root`).

**Signature (Consumed syntax and root)** · `sig:documents:contract-guide-consumed-syntax` Native CDDL Serde supplies `pn_cddl_serde::{Cddl, ParsedCddl, CddlText, CddlTextStyle, Span, NodeId, Rule, RuleBody, Literal, DecodedLiteral, CddlFailure, SyntaxContext, read_document, write_document, decode_literal, RuleTable}` through (`dec:cddl:typed-entry-points`), (`dec:cddl:flat-syntax-model`), (`dec:cddl:syntax-account-binding`), rendered in (`sig:cddl:guide-model`), (`sig:cddl:guide-text`), (`sig:cddl:guide-format`), (`sig:cddl:guide-failure`) and (`sig:cddl:guide-resolver-lookup`). `ParsedCddl::source_bytes`, `ParsedCddl::rule_span`, `ParsedCddl::model`, `Cddl::comments`, `Cddl::rules`, `Cddl::node` and `RuleTable::lookup` distinguish source positions from logical syntax; `write_document(model, CddlTextStyle::CddlTextV0, lane)` alone creates publication text. Unresolved: the syntax provider's concrete binding to the selected lane, owned close and failure transfer is qualified. Settles with (`open:cddl:concrete-account-binding`). The CDDL guide declares that binding. `pn-cddl-serde` does not import the common account and `pn-cbor-serde` does not import syntax, so neither can implement `SyntaxContext` for `Lane`, and `pn-document` cannot implement a foreign trait for a foreign type; the model's provider parameter is therefore the `pn-document` adapter over the selected lane, whose place the listings below mark without naming it (`sig:cddl:guide-account-core`). The selected-root guide supplies `pn_document::evaluation::{AdmittedRegistry, RootSelector, PreparedContract, CheckedView, prepare, check, PreparedTheory, prepare_syntax_retained}` under (`sig:cbor:foundation-root-interface`), (`dec:cbor:foundation-selected-form-transfer`), rendered in (`sig:cbor:selected-root-guide-description`), (`listing:cbor:selected-root-guide-root`), (`listing:cbor:selected-root-guide-check`). `RootSelector` explicitly names the first value rule, with no generic arguments for the fixed library contract definitions; an authored generic entry retains its admitted arguments.

**Signature (Consumed bytes, names and account)** · `sig:documents:contract-guide-consumed-reading` `pn_cbor_serde::value::native::{ReadView, ValueView, CodecFailure, NativeBuilder, NativeValue, ValueEvent}`, `pn_cbor_serde::decode::native::read_faithful` and `pn_cbor_serde::encode::native::{CodecSink, Written, SegmentedOutput}` supply complete native input, construction and output under (`sig:cbor:foundation-root-interface`), (`dec:cbor:native-values-payload-storage`), rendered in (`sig:cbor:native-guide-handles`), (`listing:cbor:native-guide-operations`). `pn_cbor_serde::profile::{NativeProfile, check_deterministic, write_deterministic}` and `pn_cbor_serde::profile::typing::CodecTyping` check and write `.det` under (`rule:cbor:declared-reproducibility`), (`dec:cbor:native-values-typing-plan`), rendered in (`sig:cbor:deterministic-codecs-operations`), (`sig:cbor:deterministic-codecs-typing`). `pn_document::{NameKind, NameType, ResolvedNameType, ResolvedName, Support, TypedReference, RetainedSubject, NameCheck, CheckResult, check_name, name_subject, compare_encounter}` come from (`dec:composition:naming-support`), (`sig:composition:naming-carriers`), (`sig:composition:naming-reading`), (`sig:composition:naming-check`), (`alg:composition:naming-encounter`), rendered in (`sig:composition:declared-names-declarations`), (`sig:composition:declared-names-carriers`), (`sig:composition:declared-names-reading`), (`sig:composition:declared-names-subject-constructors`) and (`sig:composition:declared-names-encounter`). The fixed query reference is the library BLAKE3-32 reproducible name type under `io.github.siedelweber.pntransport.det` with uniqueness true (`rule:documents:library-form-reference-algorithm`), (`rule:documents:wire-query-agreement-checks`). `pn_cbor_serde::account::{Lane, Count, RetainedReservation, Stop, OperationFailure, request_allocation}` supplies the shared selected receiver, borrowed retained authority and allocation hook under (`dec:execution:account-shared-borrow`), (`dec:execution:account-retained-binding`), (`dec:execution:account-external-sites`), (`sig:execution:account-error-interface`), rendered in (`sig:execution:allowance-guide-selection`), (`sig:execution:allowance-guide-retained-interface`), (`sig:execution:allowance-guide-failure-fixed`) and (`sig:execution:allowance-guide-external-allocation`). `read_query_request` uses naming's crate-private `read_reference`; it obtains the complete declared `NameType` and position through `PreparedContract::declared_name_type` under (`dec:composition:foundation-reference-type-provider`). Unresolved: the concrete provider carriers accepted by `RetainedSubject::borrow_candidate` and `borrow_complete`, and their checked-view lifetimes, are qualified. Settles with (`open:composition:naming-integration`). The declared-names guide declares that constructor. `SegmentedOutput` retains owned closing authority and requires an owned-backed selected lane before output growth (`dec:execution:account-owned-closing`), (`sig:cbor:native-guide-operations`). Unresolved: that owned provider's toolchain feature and qualification are admitted. Settles with (`open:execution:account-owned-promotion`).

**Signature (Exact source and head)** · `sig:documents:contract-guide-head` The following public declarations are in `pn_document::contracts`. `ContractSource` borrows the complete source and retains its parsed head and first-rule identity, without claiming selected evaluator support. Its private constructor completes native CDDL reading and head checks; `ContractHead` exposes read-only fields. `ContractVersion` is the exact three-component contract version, independent of the CDDL document's outer edition. `ContractFailure` distinguishes malformed syntax or directives, nonconformance, unsupported preparation, `OwnerRequired` as a missing ownership capability (`dec:execution:account-owned-closing`), a capability mismatch with its static identifier (`dec:execution:account-capability-identity`), missing evidence, ambiguity, codec failure, a provider's owned failure and the account's borrowed stop, without a successful token. A failure from a productive operation retains its original account cause and any acquired but unclosed owner (`sig:execution:account-retained-return-interface`). A failure returned by a provider keeps its own carrier where its lifetime permits: `RootFailure` as `Root`, `CodecFailure` as `Codec`, and an `OperationFailure` returned by naming or carried by `CheckFailure::Operation` as `Provider`. A `CheckFailure` borrows the prepared contract, which a fixed definition prepared within the operation does not outlive, so it is returned by class at the current stage: `Nonconforming` and a nonconforming or plan-mismatch selection as `Nonconforming`, `Unsupported` and an unsupported selection cause as `Unsupported`, an ambiguous or nested-ambiguous selection as `Ambiguous`, missing evidence as `EvidenceUnavailable`, `OwnerRequired` as `OwnerRequired`, a native refusal as `Codec` and a borrowed stop as `Operation`, each offset present only where one is already available. This keeps the distinct causes of (`def:documents:admission-failures`) without retaining a diagnosis that borrows a finished preparation (`sig:cbor:selected-root-guide-root`), (`listing:cbor:selected-root-guide-check`). Head text holds its original `RetainedReservation<'account>` until close releases the string, records that physical outcome with `record_release` and converts the reservation through `into_close` for `try_close` (`dec:execution:account-retained-finish`), (`dec:execution:account-release-signals`); a returned `ClosingLease<'account>` occupies the matching closing field, and `None` in both fields means that text's obligation settled. A returned partially closed owner marks each released string absent, so its accessor returns `None`; an active head returns `Some`. This preserves a capacity-bearing authority across partial close. The head's account borrow is independent of the shorter lane-handle loan (`dec:execution:account-retained-binding`). The head, source and failure lifetime and close shape are frozen; CDDL failure transfer is a partial freeze (`open:cddl:concrete-account-binding`); directive and failure classes follow (`dec:documents:admission-directive-lexemes`), (`def:documents:admission-failures`).

**Listing (Exact source declarations)** · `listing:documents:contract-guide-head`

```rust
// pn_document::contracts; public module, with private constructors and fields.
use pn_cbor_serde::account::{ClosingLease, Lane, OperationFailure, RetainedReservation, Stop};
use pn_cbor_serde::value::native::CodecFailure;
use crate::evaluation::RootFailure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContractVersion { major: u64, minor: u64, patch: u64 }
impl ContractVersion {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self;
    pub fn components(&self) -> [u64; 3];
}
// Frozen borrowed retained form; the reservations stay with the returned head.
#[derive(Debug)]
pub struct ContractHead<'account> {
    namespace: Option<String>,
    version: ContractVersion,
    entry: Option<String>,
    namespace_held: Option<RetainedReservation<'account>>,
    namespace_closing: Option<ClosingLease<'account>>,
    entry_held: Option<RetainedReservation<'account>>,
    entry_closing: Option<ClosingLease<'account>>,
}
impl<'account> ContractHead<'account> {
    pub fn namespace(&self) -> Option<&str>;
    pub fn version(&self) -> ContractVersion;
    pub fn entry(&self) -> Option<&str>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
#[derive(Debug)]
pub struct ContractSource<'source, 'account> {
    bytes: &'source [u8], head: ContractHead<'account>,
}
impl<'source, 'account> ContractSource<'source, 'account> {
    pub fn bytes(&self) -> &'source [u8];
    pub fn head(&self) -> &ContractHead<'account>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractStage { Source, Head, Entry, Declaration, Profile, Reference, Agreement, Preparation }
#[derive(Debug)]
pub enum ContractFailure<'account> {
    Malformed { stage: ContractStage, offset: Option<usize> },
    Nonconforming { stage: ContractStage, offset: Option<usize> },
    Ambiguous { stage: ContractStage, offset: Option<usize> },
    Unsupported { stage: ContractStage, offset: Option<usize> },
    UnsupportedCapability { stage: ContractStage, capability: &'static str },
    OwnerRequired { stage: ContractStage },
    EvidenceUnavailable { stage: ContractStage },
    Root(RootFailure),
    Codec(CodecFailure),
    Provider(OperationFailure),
    Operation(Stop<'account>),
    UnclosedHead { head: ContractHead<'account>, cause: Stop<'account> },
}
impl<'account> ContractFailure<'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
// Partial freeze: the concrete CDDL provider's failure transfer is open.
pub fn read_contract_source<'source, 'account>(
    exact_source: &'source [u8], lane: &Lane<'account>,
) -> Result<ContractSource<'source, 'account>, ContractFailure<'account>>;
```

**Argument (Source reading)** · `arg:documents:contract-guide-head` `read_contract_source` reads all source bytes as UTF-8 through `read_document`, uses actual `Comment` records and source spans, and returns only after the entire model is syntactically complete. The scanner recognizes reserved names only after ASCII spaces at the beginning of a comment body; it refuses a reserved prefix with malformed arguments, duplicate or late reserved directives, and missing or out-of-order required directives. `@pn-envelope` has the sole argument `0`; `@pn-namespace` has one CDDL text literal decoded by native literal decoding and checked by the wire label grammar; `@pn-version` has exactly three unsigned decimal components without leading zero except zero, checked against the wire component domain before conversion. Ordinary comments between the three required directives remain ordinary, including apparent directives inside text literals. LF, CRLF, whitespace and every comment remain in `ContractSource::bytes` unchanged. The first authored rule must have a value body; rule lookup resolves dependencies but does not choose another entry or claim evaluator support for controls. A `ContractSource` is admission of a carrier's contract text, not a `CheckedContract` (`rule:documents:wire-cddl-head-reading`), (`dec:documents:admission-contract-layers`).

**Signature (Prepared contract)** · `sig:documents:contract-guide-preparation` `CheckedContract` adds completed selected-root preparation to the same exact source. It borrows the prepared description and owns the selected-root `PreparedContract`, retaining the source borrow and its borrowed closing authority. The preparation entry requires exact model/source agreement by accounted logical model equality before `evaluation::prepare`; an unrelated theory cannot produce a checked handle. The description's model is read through `PreparedTheory::ast`, whose model type follows the concrete CDDL binding. The handle, accessors and selected lane receiver are frozen; the CDDL provider binding and its failure transfer are partial freezes (`alg:documents:admission-model-source`), (`dec:documents:admission-schema-preparation`), (`dec:documents:admission-contract-layers`), (`dec:execution:account-retained-binding`).

**Listing (Prepared contract declarations)** · `listing:documents:contract-guide-preparation`

```rust
// pn_document::contracts; public module, continuing the imports of the listing above.
use crate::evaluation::{AdmittedRegistry, PreparedContract, PreparedTheory, RootSelector};

// Frozen borrowed retention through ContractSource.
#[derive(Debug)]
pub struct CheckedContract<'source, 'description, 'account> {
    source: ContractSource<'source, 'account>,
    selected: PreparedContract<'description>,
}
impl<'source, 'description, 'account> CheckedContract<'source, 'description, 'account> {
    pub fn source(&self) -> &ContractSource<'source, 'account>;
    pub fn prepared(&self) -> &PreparedContract<'description>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
// Partial freeze: the CDDL provider binding behind PreparedTheory::ast and the
// source reparse remains open; the parameter roles, order and result class are fixed.
pub fn prepare_contract<'source, 'description, 'account>(
    source: ContractSource<'source, 'account>,
    description: &'description PreparedTheory,
    selector: RootSelector,
    extensions: &AdmittedRegistry,
    lane: &Lane<'account>,
) -> Result<CheckedContract<'source, 'description, 'account>, ContractFailure<'account>>;
```

**Argument (Preparation boundary)** · `arg:documents:contract-guide-preparation` `prepare_contract` reparses or borrows the source model, compares it with the model retained by the supplied description using CDDL's accounted `try_equal` over logical syntax including literals and comment anchors, and refuses disagreement without replacing source bytes. It checks that `selector.rule` is the head's first value entry; generic arguments remain the selected-root carrier. Only then does it call `evaluation::prepare(description, selector, extensions, lane)`. A reachable unsupported extension returns unsupported preparation; an admitted CDDL carrier remains usable as exact text. Each operation occurrence requiring a library-fixed definition pays full source/model agreement, selected-root preparation and support binding in that order unless the caller explicitly supplies the immutable prepared input. An embedded or cached plan changes no prescribed charge (`dec:documents:admission-fixed-schemas`), (`dec:execution:account-logical-reuse`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Signature (Reusable CDDL definition)** · `sig:documents:contract-guide-fixed-definition` The public `pn_document::contracts` handoff below gives both `pn-document` agreement and `pn-envelope` carrier construction the same fixed CDDL-document definition. It owns a freshly authored explicit model with its native syntax close and borrows an independent exact-source fixture; its entry names the whole standalone form. Its constructor performs the required source/model agreement through the selected lane, and its caller completes selected-root preparation and support binding for that operation unless it explicitly supplies a matching immutable prepared input (`dec:documents:admission-owners`), (`dec:documents:admission-fixed-schemas`). Its name, field roles and return ownership are frozen; the concrete `SyntaxContext` parameter is a partial freeze (`open:cddl:concrete-account-binding`).

**Listing (Reusable definition declarations)** · `listing:documents:contract-guide-fixed-definition`

```rust
// pn_document::contracts; public handoff to pn-envelope.
// Partial freeze: the provider parameter is the pn-document syntax adapter over the
// selected lane; the lifetime list follows that adapter.
#[derive(Debug)]
pub struct FixedCddlDocumentDefinition<'account> {
    model: pn_cddl_serde::Cddl</* pn-document syntax adapter over Lane<'account> */>,
    exact_source: &'static [u8],
    entry: &'static str,
}
impl<'account> FixedCddlDocumentDefinition<'account> {
    pub fn model(&self) -> &pn_cddl_serde::Cddl</* the same adapter */>;
    pub fn exact_source(&self) -> &'static [u8];
    pub fn entry(&self) -> &'static str;
    pub fn close(self) -> Result<(), pn_cddl_serde::UnclosedSyntax</* the same adapter */>>;
}
// Partial freeze at the concrete CDDL syntax provider.
pub fn fixed_cddl_document_definition<'account>(
    lane: &Lane<'account>,
) -> Result<FixedCddlDocumentDefinition<'account>, ContractFailure<'account>>;
```

**Signature (Standalone framing)** · `sig:documents:contract-guide-standalone` `crate::standalone` in `pn-envelope` supplies the common five-key frame. The module stays private; in-crate callers use `crate::standalone`, while the concrete carriers are re-exported at `pn_envelope` root. `StandaloneSpec` carries kind, namespace, outer edition and form; `StandaloneView` lends complete original bytes and checked body. The writer takes one `CodecTyping` for the whole deterministic item, frame and body, from the fixed schema's selected routes; the faithful form needs none (`dec:cbor:native-values-typing-plan`). It returns owned complete bytes only after the selected writer completes. The reader checks the original complete item and declarations before returning a borrowed view. `SegmentedOutput` retains its native provider's owned closing authority; output growth therefore requires an owned-backed selected lane. The declarations are frozen in role and spelling, while the output provider's qualified close and failure carrier remain a partial freeze (`def:documents:wire-standalone-form`), (`rule:documents:wire-declaration-dispatch`), (`dec:execution:account-owned-closing`), (`sig:execution:account-retained-return-interface`).

**Listing (Standalone helpers)** · `listing:documents:contract-guide-standalone`

```rust
// pn_envelope::standalone; private module, crate-visible helpers.
use pn_cbor_serde::account::{Lane, Stop};
use pn_cbor_serde::encode::native::SegmentedOutput;
use pn_cbor_serde::profile::typing::CodecTyping;
use pn_cbor_serde::value::native::ValueView;
use pn_document::evaluation::PreparedContract;

pub(crate) struct StandaloneSpec<'spec> {
    pub(crate) kind: &'spec str,
    pub(crate) namespace: &'spec str,
    pub(crate) edition: [u64; 3],
    pub(crate) form: StandaloneForm<'spec>,
}
pub(crate) enum StandaloneForm<'spec> { Faithful, Deterministic(&'spec str) }
pub(crate) struct StandaloneView<'input, 'contract> {
    complete: &'input [u8],
    body: ValueView<'input>,
    contract: &'contract PreparedContract<'contract>,
}
impl<'input, 'contract> StandaloneView<'input, 'contract> {
    pub(crate) fn complete(&self) -> &'input [u8];
    pub(crate) fn body(&self) -> ValueView<'input>;
    pub(crate) fn contract(&self) -> &'contract PreparedContract<'contract>;
}
// Partial freeze at the native segmented-owner account lifetime.
pub(crate) fn write_standalone<'account>(
    spec: StandaloneSpec<'_>, body: ValueView<'_>, typing: Option<&CodecTyping>,
    lane: &Lane<'account>,
) -> Result<SegmentedOutput, ContractCarrierFailure<'account>>;
pub(crate) fn read_standalone<'input, 'contract, 'account>(
    complete: &'input [u8], spec: StandaloneSpec<'_>,
    contract: &'contract PreparedContract<'contract>, lane: &Lane<'account>,
) -> Result<StandaloneView<'input, 'contract>, ContractCarrierFailure<'account>>;
#[derive(Debug)]
pub enum ContractCarrierFailure<'account> {
    Contract(pn_document::contracts::ContractFailure<'account>),
    Codec(pn_cbor_serde::value::native::CodecFailure),
    OwnerRequired,
    Operation(Stop<'account>),
    UnclosedOutput { output: SegmentedOutput, cause: Option<Stop<'account>> },
}
impl<'account> ContractCarrierFailure<'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Argument (Framing and ownership)** · `arg:documents:contract-guide-standalone` The five ordered integer keys carry namespace, outer edition, kind, form and body. A fixed CDDL or query carrier uses its literal kind and namespace, `[0,0,0]` and `[1, "io.github.siedelweber.pntransport.det"]`; a faithful bundle uses form `0`. The helper selects faithful writing for `Faithful` with `None`, or deterministic writing for `Deterministic` with `Some`; a mismatch refuses before output. Native value construction and the selected codec writer supply the spelling. A received form is read as one complete native value and selected-root checked against its explicit schema; deterministic form also checks `.det` on original bytes. A failed write yields no completed carrier; any retained prefix and its native closing authority remain together in the failure until consuming close. A failed read retains caller input and returns no view; a selected-root refusal reaches `ContractCarrierFailure::Contract` by the class carriage stated in (`sig:documents:contract-guide-head`). `StandaloneView` borrows input and prepared contract (`def:documents:wire-standalone-form`), (`rule:documents:wire-declaration-dispatch`), (`inv:representation:a-reader-checks-bytes-and-never-rewrites-them`), (`sig:execution:account-retained-return-interface`).

**Signature (Concrete carriers)** · `sig:documents:contract-guide-carriers` The following public `pn_envelope` crate-root types have private fields and checked constructors; their implementation modules are `crate::cddl_document` and `crate::cddl_query`. The CDDL carrier is ungated; the query carrier is behind `naming`, and its `for_contract` constructor additionally requires `blake3`. `CddlDocumentV0::from_model` takes an explicit CDDL model, prints `CddlTextV0` once and admits those exact bytes; `from_source` preserves received source. `CddlQueryV0::request` takes namespace, version and a typed library CDDL reference without fetching it. `for_contract` derives metadata and the fixed exact-byte BLAKE3-32 reference from a supplied complete CDDL document under explicit naming support. The borrowed account lifetime on the head and query namespace is frozen by (`dec:execution:account-retained-binding`), while the output owner is native `SegmentedOutput` with owned closing authority. The carrier identities and body shapes follow (`def:documents:admission-contract-structs`), (`rule:documents:cddl-query-contents`). The model's concrete syntax provider is a partial freeze (`open:cddl:concrete-account-binding`); the native output's owned provider and close result need qualification (`open:execution:account-owned-promotion`), (`open:execution:account-retained-owner-lifetime`). The sealed runtime-issued witness is a separate provider join under (`def:documents:admission-sealed-instance`); these private fields alone do not claim that generic typed admission is complete.

**Listing (Carrier declarations)** · `listing:documents:contract-guide-carriers`

```rust
// crate::cddl_document (ungated) and crate::cddl_query (feature = "naming");
// re-exported at pn_envelope root under the same selections.
// Both modules:
use pn_cbor_serde::account::{ClosingLease, Lane, RetainedReservation, Stop};
use pn_cbor_serde::encode::native::SegmentedOutput;
use crate::standalone::ContractCarrierFailure;
// crate::cddl_document:
use pn_document::contracts::ContractHead;
// crate::cddl_query:
use pn_document::contracts::ContractVersion;
use pn_document::TypedReference;

#[derive(Debug)]
pub struct CddlDocumentV0<'account> {
    complete: Option<SegmentedOutput>,
    // Octet range of the exact source, the byte-string body inside `complete`.
    source: core::ops::Range<usize>,
    head: Option<ContractHead<'account>>,
}
impl<'account> CddlDocumentV0<'account> {
    // Partial freeze: the pn-document syntax adapter over the selected lane is open.
    pub fn from_model(
        model: &pn_cddl_serde::Cddl</* pn-document syntax adapter over Lane<'account> */>,
        lane: &Lane<'account>,
    ) -> Result<Self, ContractCarrierFailure<'account>>;
    pub fn from_source(
        exact_source: &[u8], lane: &Lane<'account>,
    ) -> Result<Self, ContractCarrierFailure<'account>>;
    pub fn head(&self) -> Option<&ContractHead<'account>>;
    pub fn source_segments(&self) -> Option<impl Iterator<Item = &[u8]> + '_>;
    pub fn segments(&self) -> Option<impl Iterator<Item = &[u8]> + '_>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
#[derive(Debug)]
pub struct CddlQueryV0<'account> {
    complete: Option<SegmentedOutput>,
    namespace: Option<String>,
    namespace_held: Option<RetainedReservation<'account>>,
    namespace_closing: Option<ClosingLease<'account>>,
    version: ContractVersion,
    reference_digest: Option<[u8; 32]>,
    digest_held: Option<RetainedReservation<'account>>,
    digest_closing: Option<ClosingLease<'account>>,
}
impl<'account> CddlQueryV0<'account> {
    pub fn request(
        namespace: &str, version: ContractVersion,
        library_cddl_reference: &TypedReference<'_, '_, '_>,
        lane: &Lane<'account>,
    ) -> Result<Self, ContractCarrierFailure<'account>>;
    #[cfg(feature = "blake3")]
    pub fn for_contract(
        contract: &crate::cddl_document::CddlDocumentV0<'_>,
        support: &pn_document::Support<'_>, lane: &Lane<'account>,
    ) -> Result<Self, ContractCarrierFailure<'account>>;
    pub fn namespace(&self) -> Option<&str>;
    pub fn version(&self) -> ContractVersion;
    pub fn reference_digest(&self) -> Option<&[u8; 32]>;
    pub fn segments(&self) -> Option<impl Iterator<Item = &[u8]> + '_>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Argument (Carrier construction)** · `arg:documents:contract-guide-carriers` A source constructor validates complete source and head before copying its exact bytes as the byte-string body. The carrier keeps the exact source once, as that body inside its complete standalone bytes, and records the body's octet range; `source_segments` lends the native segments clipped to that range, without a second copy or a normalization pass. The native writer offers no route that fills a `SegmentedOutput` with raw octets, so a separate source owner could not be built from the declared providers. Model construction prints once through native CDDL Serde and then validates those bytes as a source; it does not normalize a received source. Fixed schema model and independent source fixtures are checked under (`dec:documents:admission-fixed-schemas`) and (`rule:practice:compiled-definitions`), with full source/model, selected-root and support-binding charge for each required operation unless the caller supplies the matching immutable prepared input. The query contains only namespace, version and the digest-only typed reference, with no SDL type-name member; its owned digest leaf reserves exactly 32 logical octets and retains its original close authority separately from the native complete-output owner (`dec:documents:admission-resource-lifetimes`). A returned partially closed carrier marks each released output or leaf absent, while an active carrier returns `Some` from every payload accessor. `request` checks that the supplied reference's declared procedure, kind, profile, width and uniqueness are precisely the fixed library CDDL reference, not merely that the digest occupies 32 bytes. `for_contract` reads the supplied contract's head and names its complete deterministic standalone bytes; the internal naming origin identifies this already constructed in-memory carrier, and asserts no external acquisition; its binding spelling and ordinal are fixed with naming's constructor parameters (`open:composition:naming-integration`). It does not hash the CDDL text body alone or fetch another contract. Both constructors preserve their caller's input on failure and issue no partial sealed carrier (`def:documents:wire-cddl-document-form`), (`def:documents:wire-cddl-query-form`), (`alg:documents:admission-query-agreement`).

**Signature (Supplied-candidate agreement)** · `sig:documents:contract-guide-agreement` `ContractRequest` is a checked query projection with a `TypedReference` from naming and no retrieval callback. `read_query_request` obtains it through crate-private `read_reference`, whose complete name type comes from the prepared contract's declared position (`dec:composition:foundation-reference-type-provider`). `agree_supplied` receives complete candidate bytes, their `SubjectOrigin`, the query and naming support. It checks the name over the actual candidate, then kind, outer edition, deterministic form and head metadata in the design's serial order. `ContractFindings` records only completed predicates for that candidate and origin: `None` means the predicate did not complete, including a suffix skipped after refusal. A completed name mismatch remains recorded while the metadata checks proceed in their prescribed order; a failed metadata stage stops its dependent suffix (`dec:documents:admission-check-order`), (`inv:evidence:findings-stay-specific-to-their-evidence`). A positive agreement borrows the original candidate and retains its head's borrowed account authority; it claims neither authenticity nor evaluator support. The agreement carrier and the findings' predicate fields are frozen; the naming constructor and failed retained-close handoff are partial freezes pending provider qualification (`open:composition:naming-integration`), (`open:execution:account-retained-owner-lifetime`). `SubjectOrigin` carries a `Count` and has no infallible `Clone` (`dec:execution:account-public-traits`), while `borrow_candidate` keeps the origin inside the subject it returns (`sig:composition:declared-names-subject-constructors`); how the supplied origin also reaches the findings is therefore a partial freeze of the findings' `origin` field and of `agree_supplied`'s origin parameter, settled with that constructor's parameter types.

**Listing (Agreement declarations)** · `listing:documents:contract-guide-agreement`

```rust
// pn_document::contracts; behind feature "naming" only for name-dependent entry.
use crate::{Support, TypedReference};

#[derive(Debug)]
pub struct ContractRequest<'query, 'contract, 'support> {
    namespace: &'query str,
    version: ContractVersion,
    reference: TypedReference<'query, 'contract, 'support>,
}
impl<'query, 'contract, 'support> ContractRequest<'query, 'contract, 'support> {
    pub fn new<'account>(
        namespace: &'query str, version: ContractVersion,
        reference: TypedReference<'query, 'contract, 'support>, lane: &Lane<'account>,
    ) -> Result<Self, ContractFailure<'account>>;
    pub fn namespace(&self) -> &'query str;
    pub fn version(&self) -> ContractVersion;
    pub fn reference(&self) -> &TypedReference<'query, 'contract, 'support>;
}
pub fn read_query_request<'query, 'contract, 'support, 'account>(
    query: &'query crate::evaluation::CheckedView<'query, 'contract>,
    support: &'support Support<'support>, lane: &Lane<'account>,
) -> Result<ContractRequest<'query, 'contract, 'support>, ContractFailure<'account>>;
// Predicate fields frozen; the origin's holder waits on naming's constructor parameters.
#[derive(Debug)]
pub struct ContractFindings<'candidate> {
    candidate: &'candidate [u8],
    origin: crate::SubjectOrigin<'candidate>,
    name_match: Option<bool>,
    kind_match: Option<bool>,
    edition_match: Option<bool>,
    form_match: Option<bool>,
    namespace_match: Option<bool>,
    version_components: [Option<bool>; 3],
}
impl<'candidate> ContractFindings<'candidate> {
    pub fn candidate_bytes(&self) -> &'candidate [u8];
    pub fn origin(&self) -> &crate::SubjectOrigin<'candidate>;
    pub fn name_match(&self) -> Option<bool>;
    pub fn kind_match(&self) -> Option<bool>;
    pub fn edition_match(&self) -> Option<bool>;
    pub fn form_match(&self) -> Option<bool>;
    pub fn namespace_match(&self) -> Option<bool>;
    pub fn version_components(&self) -> [Option<bool>; 3];
}
#[derive(Debug)]
pub struct ContractAgreementFailure<'candidate, 'account> {
    findings: ContractFindings<'candidate>,
    cause: ContractFailure<'account>,
}
impl<'candidate, 'account> ContractAgreementFailure<'candidate, 'account> {
    pub fn findings(&self) -> &ContractFindings<'candidate>;
    pub fn cause(&self) -> &ContractFailure<'account>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
// Frozen borrowed retention through ContractHead.
#[derive(Debug)]
pub struct ContractAgreement<'query, 'candidate, 'account> {
    candidate: &'candidate [u8],
    requested_namespace: &'query str,
    head: ContractHead<'account>,
    claims_uniqueness: bool,
}
impl<'query, 'candidate, 'account> ContractAgreement<'query, 'candidate, 'account> {
    pub fn candidate_bytes(&self) -> &'candidate [u8];
    pub fn requested_namespace(&self) -> &'query str;
    pub fn head(&self) -> &ContractHead<'account>;
    pub fn claims_uniqueness(&self) -> bool;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
// Partial freeze: naming's provider carrier and retained failure handoff remain open.
pub fn agree_supplied<'query, 'candidate, 'contract, 'support, 'account>(
    query: ContractRequest<'query, 'contract, 'support>,
    candidate: &'candidate [u8], origin: crate::SubjectOrigin<'candidate>,
    support: &Support<'support>, lane: &Lane<'account>,
) -> Result<ContractAgreement<'query, 'candidate, 'account>, ContractAgreementFailure<'candidate, 'account>>;
```

**Argument (Agreement stages)** · `arg:documents:contract-guide-agreement` `ContractRequest::new` checks namespace label and fixed reference type through the selected lane. `agree_supplied` borrows the complete candidate and its origin through naming's `borrow_candidate`, resolves the fixed library name type and calls `check_name` on those actual bytes. It retains a completed name mismatch as a candidate-specific finding, then checks candidate kind, outer `[0,0,0]`, `.det` form and exact source head namespace/version in order. A failed kind ends before edition, a failed edition before form, and a failed form before head parsing; namespace is compared before version, whose components are compared in order (`dec:documents:admission-check-order`). The complete candidate is checked under the reusable fixed CDDL-document definition in `pn-document`, which holds explicit CDDL model, independent exact-source fixture and selected entry (`dec:documents:admission-owners`), (`dec:documents:admission-fixed-schemas`). No matching name replaces a missing metadata check; no current or logically equivalent contract replaces supplied bytes. The agreement borrows the original candidate only after all required findings are positive. A separate enumerating caller uses the naming encounter gate for a second candidate; its true-flag distinct-byte assertion remains active in release (`rule:documents:wire-query-agreement-checks`), (`rule:composition:release-enabled-uniqueness-assertion`), (`inv:evidence:findings-stay-specific-to-their-evidence`).

**Table (Declaration status)** · `tab:documents:contract-guide-status` Each declaration has one status under its design binding (`dec:transport:component-guide-boundary`), (`def:practice:document-stages`).

|Declaration|Status|Ground or remaining join|
|-----------|------|------------------------|
|`ContractVersion`, `ContractStage`|Frozen|(`alg:documents:admission-cddl-head`), (`rule:documents:wire-cddl-head-reading`)|
|`ContractHead`, `ContractSource`, `ContractAgreement` and their close/accessor methods|Frozen borrowed retention; CDDL failure transfer is separate|(`dec:execution:account-retained-binding`), (`sig:execution:account-retained-return-interface`)|
|`CheckedContract` and its close/accessor methods|Partial freeze at selected plan's consuming close; borrowed source retention fixed|(`dec:cbor:foundation-preparation-closing`), (`listing:cbor:selected-root-guide-root`), (`sig:execution:account-retained-return-interface`)|
|`ContractFailure` and its close/accessor methods|Partial freeze at CDDL partial-owner transfer; provider and check-failure carriage fixed|(`open:cddl:concrete-account-binding`), (`def:documents:admission-failures`), (`dec:execution:account-capability-identity`)|
|`read_contract_source`, `prepare_contract`|Partial freeze at concrete CDDL provider and retained failure transfer; selected lane fixed|(`open:cddl:concrete-account-binding`), (`dec:execution:account-shared-borrow`)|
|`FixedCddlDocumentDefinition` and accessors|Partial freeze: model/source/entry owner and native close result fixed; concrete syntax type open|(`dec:documents:admission-owners`), (`open:cddl:concrete-account-binding`)|
|`fixed_cddl_document_definition`|Partial freeze at concrete CDDL syntax provider; source/model agreement fixed|(`dec:documents:admission-fixed-schemas`), (`open:cddl:concrete-account-binding`)|
|`StandaloneSpec`, `StandaloneForm`, `StandaloneView` and accessors|Frozen|(`def:documents:wire-standalone-form`), (`rule:documents:wire-declaration-dispatch`)|
|`ContractCarrierFailure`, `write_standalone`, `read_standalone`|Partial freeze at native output failed-close accessor and qualified owned provider|(`sig:execution:account-retained-return-interface`), (`open:execution:account-owned-promotion`)|
|`CddlDocumentV0`, `CddlQueryV0` and accessors|Partial freeze at typed admission witness field and any lifetime that field adds to the carrier; borrowed head/namespace and output owners fixed|(`def:documents:admission-sealed-instance`), (`open:documents:admission-runtime-integration`), (`dec:execution:account-retained-binding`)|
|`from_source`, `request`|Frozen selected receiver and return form; execution waits on qualified providers|(`sig:documents:admission-contract-operations`), (`dec:execution:account-retained-binding`)|
|`from_model`|Partial freeze at concrete CDDL provider parameter|(`open:cddl:concrete-account-binding`)|
|`for_contract`|Partial freeze at naming's complete-candidate carrier, the origin it supplies and owned output qualification|(`open:composition:naming-integration`), (`open:execution:account-owned-promotion`)|
|`ContractRequest`, `read_query_request` and accessors|Frozen|(`dec:composition:foundation-reference-type-provider`), (`alg:documents:admission-query-agreement`)|
|`ContractFindings` and accessors|Frozen candidate-specific completed-predicate form; partial freeze at the origin field|(`dec:documents:admission-check-order`), (`open:composition:naming-integration`)|
|`ContractAgreementFailure` and accessors|Partial freeze at naming's failed retained-close handoff|(`sig:execution:account-retained-return-interface`), (`open:composition:naming-integration`)|
|`agree_supplied`|Partial freeze at naming's candidate constructor and failed-close handoff|(`open:composition:naming-integration`), (`open:execution:account-retained-owner-lifetime`)|

## Implementation and evidence · `sec:documents:contract-guide-implementation`

**Algorithm (Exact intake and dispatch)** · `alg:documents:contract-guide-intake` The reusable fixed CDDL-document definition is held by `pn-document`; the query definition belongs beside its concrete `pn-envelope` type. Each has an explicit CDDL model and independently authored exact-source fixture. Build the map with the native builder and deterministic writer using selected typing. On read, perform one complete faithful read, locate declarations in source order, prepare the required fixed definition, run selected-root checking and check `.det` on original input. For CDDL, borrow body bytes and run `read_contract_source`; for query, read the three-element body and its typed reference under the checked query position. Source namespace and version are facts of source text; document kind, namespace, edition and form are separately checked. Reachable unsupported controls may permit exact-text carrier admission but prevent `CheckedContract` until preparation succeeds (`dec:documents:admission-owners`), (`dec:documents:admission-fixed-schemas`), (`dec:documents:admission-contract-layers`), (`rule:documents:distinct-declaration-roles`), (`rule:cbor:writer-and-reader-duties`).

**Algorithm (One account and finite work)** · `alg:documents:contract-guide-account` Carry the caller's selected shared `&Lane<'_>` through CDDL parsing, directives, selected-root preparation, deterministic reading and writing, naming and comparisons; a serial root selects it once from `LaneAccount` or `OwnedAccount` (`alg:documents:admission-accounting`), (`dec:execution:account-shared-borrow`). A logical scan follows source octets and syntax entries. Candidate hashing feeds complete bytes in prescribed contiguous logical 1,024-octet blocks from offset zero, regardless of native segments or host delivery. Only a separately requested logical write changes hash dispatch; an explicitly requested empty write still pays its dispatch, while an empty host fragment adds no logical write (`alg:execution:account-hash-blocks`), (`dec:execution:account-logical-delivery`). This guide's owned identifier leaves reserve exact octet extents; borrowed leaves reserve no payload copy. Native segmented bytes and CDDL syntax keep their providers' reservation classes and close quotes (`dec:documents:admission-resource-lifetimes`). Each allocation this change owns, including namespace and entry text, uses `request_allocation(lane, phase, point, requested, request)` after reserving its finite release (`dec:execution:account-external-sites`), (`sig:execution:allowance-guide-external-allocation`). Every operation occurrence requiring a fixed library definition pays its complete source/model, root and support-binding trace unless explicitly supplied immutable prepared input matches; physical cache state has no effect (`dec:documents:admission-fixed-schemas`), (`dec:execution:account-logical-reuse`). A port that takes a returned head or source by value checks its original reservations with `RetainedReservation::belongs_to` against the selected lane, including their receiving settlement lane after join, before admission and before consuming the input; a mismatch is `ContractFailure::UnsupportedCapability { stage, capability: "reservation-lane" }`, adds no charge or latch and leaves both accounts and custody unchanged (`dec:execution:account-capability-identity`), (`listing:execution:account-capability-types`). A port requiring an owned CDDL model or native `SegmentedOutput` first checks for owned-backed closing authority; `OwnerRequired` is Unsupported before acquisition and adds no charge, unless an earlier account stop takes precedence (`dec:execution:account-owned-closing`). Admission precedes logical blocks and retained growth; an allowance refusal affects that account and its lanes, while another account remains independent. Reaching a ceiling exactly is permitted; a refused request latches its scoped cause, and no further productive work starts under that allowance, leaving only closing already admitted under it and the statement of its exhaustion (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`). Each action is finite over its declared operand, and repetition that awaits external progress uses finite admitted attempts rather than an unbounded retry (`rule:execution:bounded-logical-work-units`), (`rule:execution:finite-repetition-per-action`), (`dec:execution:account-finite-actions`), (`dec:execution:account-cleanup-reservation`).

**Table (Ownership and refusal)** · `tab:documents:contract-guide-ownership` A completed carrier and an agreement are constructor-only results; a failure never turns a prefix or a partial name check into one (`def:transport:foundation-checked-outcomes`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

|Boundary|Success|Refusal or stop|Close and drop|
|--------|-------|---------------|--------------|
|Source/head read|Borrows unchanged complete source; head owns text and account-borrowed close leases|Caller keeps source; partial head and original cause remain in a failed owner|Consuming `close` releases head text and settles its leases; failed close returns the same owner|
|Prepared contract|Borrows source, account and description; owns selected preparation|Refusal closes the moved head and returns the original cause; a failed head close returns `UnclosedHead` with the head and its closing cause as the outcome|Consuming `close` settles source-owned leases after dependent borrows end|
|Model authoring|Produces exact printed text and a complete carrier with native owned output|Caller keeps model; partial printed text or output remains with its failure owner|Carrier `close` settles head and native output; ordinary Drop proves no completed close|
|Standalone read/write|Read returns borrowed view; write returns native owned output|Read keeps caller input; failed write retains any acquired prefix and its authority|Output `try_close` consumes or returns its actual owner; no productive allowance funds disposal|
|Query construction|Owns complete query bytes and namespace; borrows enclosing account for namespace close|Caller keeps reference or contract; partial output stays in failure owner|Consuming `close` settles namespace and native output, with failed owner returned|
|Supplied agreement|Borrows actual candidate bytes and owns borrowed head close authority|Caller keeps candidate; completed findings retain that subject and stage|Temporary naming owners close at their prescribed checkpoint; failed close retains its owner|

**Table (Focused cases)** · `tab:documents:contract-guide-cases` These are exact independent controls for (`tab:documents:admission-controls`), (`verif:documents:two-deterministic-contract-kinds-conformance`) and (`rule:testing:independent-expectations`). Their vector bytes are literal data; product output is never the oracle for itself.

|Case and changed path|Input and independent expectation|Boundary observed|
|---------------------|---------------------------------|-----------------|
|`contract-source-exact`, `cddl_document.rs`, `contracts.rs`|Two valid sources differing only in spaces or LF/CRLF retain distinct exact body bytes and complete names; compare with literal CDDL and CBOR bytes|Source is never printer-replaced|
|`contract-head-order`, `contracts.rs`|Missing, duplicate, malformed and late reserved directives refuse; intervening ordinary comments pass; directive-looking text inside a literal is not a comment|Located head refusal, source unchanged|
|`contract-entry`, `contracts.rs`|First group rule refuses, first value rule passes, explicit alternate rule does not replace it; unsupported reachable control leaves admission possible but preparation unsupported|Distinct carrier and evaluator stages|
|`contract-query-shape`, `cddl_query.rs`|Literal three-element body and fixed 32-byte typed reference pass; absent type-name field; wrong type, flag, kind or profile refuses even at equal digest width|No fabricated reference meaning|
|`contract-supplied`, `contracts.rs`|A correct name with wrong head refuses at its ordered metadata stage; a wrong digest with correct head records name mismatch and completed metadata checks; wrong kind leaves edition and later findings absent; a match retains original bytes|Findings remain attached to candidate and stage, with absent suffix checks unclaimed|
|`contract-bound-substitution`, `contracts.rs`|Differently spaced but logically equal CDDL text cannot replace the named bytes; compare a second matching candidate at the encounter gate|No equivalent-source substitution; true-flag conflict panics in both profiles|
|`contract-account-close`, both packages|Exact-limit succeeds and one-short refuses only the attempted allowance across source, write, hash and comparison blocks; controlled failed allocation and sink prefix|No completion token after a refused allowance, first cause retained, prepaid close settles; a separate account remains available|

**Verification (Commands and limits)** · `verif:documents:contract-guide-selection` The package owners select focused `pn-document` and `pn-envelope` tests with non-default `naming`, `blake3` and `test-support` where those interfaces are used, plus required existing package tests and repository verification (`rule:practice:documentation-verification`), (`def:testing:shared-events`). `contracts.rs` unit controls reach crate-private preparation and naming joins; public carrier cases belong in `packages/envelope/tests/contract_documents.rs`. Reused literal vectors belong in the data-only fixture crate and derive independently from the product. The cases witness exact bytes, refusals, ownership and close at their stated boundaries. The complete package build still needs qualified syntax, native owned output and naming candidate carriers (`open:cddl:concrete-account-binding`), (`open:execution:account-owned-promotion`), (`open:composition:naming-integration`). Restriction expectations are narrow at their actual sites; one expectation covers several sites only where one cited invariant governs all of them (`rule:testing:lint-contract`), (`dec:testing:tools-allow-disposition`).

**Table (Planned build selections)** · `tab:documents:contract-guide-gates` These are commands from the repository root for the implemented change, not results of this guide-only landing. The package integration writer verifies the resolved feature graph and lock before selecting them; offline qualification uses already admitted dependencies (`dec:testing:shared-features`), (`rule:practice:documentation-verification`).

|Purpose|Root-relative command|Expected evidence|
|-------|---------------------|-----------------|
|Document gate|`cargo +nightly test -p pn-document --features derive,naming,blake3,test-support --offline --locked --profile gate`|Complete unit and integration test exits, including exact contract and account controls|
|Document release|`cargo +nightly test -p pn-document --features derive,naming,blake3,test-support --offline --locked --release`|Release assertions and same refusal classes|
|Envelope gate|`cargo +nightly test -p pn-envelope --no-default-features --features derive,naming,blake3,test-support --offline --locked --profile gate`|Public carrier bytes, query agreement and unchanged exact source|
|Envelope release|`cargo +nightly test -p pn-envelope --no-default-features --features derive,naming,blake3,test-support --offline --locked --release`|Release uniqueness and exact-byte controls|
|Repository entry|`ci/check.sh`|The current entry's selected whole-change checks, after provider code exists|

**Table (Assertion trace)** · `tab:documents:contract-guide-assertions` Assertions are placed at the actual fixed-definition or private completion boundary; public input checks remain unconditional (`rule:practice:compiled-definitions`), (`rule:practice:assertion-labels`).

|Region|Reason and assertion|Valid neighbour and broken control|
|------|--------------------|----------------------------------|
|Fixed CDDL/query model and source fixtures|A compiled-definition assertion compares the independently authored model and source under (`dec:documents:admission-fixed-schemas`); every operation requiring preparation pays the prescribed trace unless supplied immutable prepared input qualifies|Matching fixed pair passes; deliberately altered source/model pair reaches the labelled definition assertion|
|Agreement constructor|Assert that the completed name check, supplied candidate bytes, checked CDDL carrier and head facts refer to the same retained subject (`inv:documents:reading-declarations-remain-attached-to-their-object`)|Matching candidate passes; substituted candidate after name check reaches the private assertion|
|Naming encounter call|The naming provider's always-on assertion rejects distinct complete bytes under a true-flag name (`inv:representation:a-broken-uniqueness-claim-panics`)|Equal bytes pass; distinct bytes under the same declared true-flag name panic in debug and release|

## Integration requests · `sec:documents:contract-guide-integration`

**Requirement (Envelope package integration)** · `req:documents:contract-guide-envelope-integration` The `pn-envelope` package integration writer adds `mod standalone; mod cddl_document;` and ungated `pub use standalone::ContractCarrierFailure; pub use cddl_document::CddlDocumentV0;` in `packages/envelope/src/lib.rs`. It adds `#[cfg(feature = "naming")] mod cddl_query;` and `#[cfg(feature = "naming")] pub use cddl_query::CddlQueryV0;`, keeping those modules private. If `read_standalone`, `StandaloneView` or `StandaloneForm::Faithful` has no production caller, use a fulfilled, site-local `#[cfg_attr(not(test), expect(dead_code, reason = "shared standalone form awaits its declared caller"))]` on each unused declaration; remove it when used (`rule:testing:lint-contract`), (`dec:testing:tools-allow-disposition`). In `packages/envelope/Cargo.toml`, keep `default = []` and `naming = ["pn-document/naming"]`; add `blake3 = ["naming", "pn-document/blake3"]` under `[features]` after the lower feature exists. The existing normal `pn-document`, native `value,alloc` and CDDL dependencies remain lower edges. Add `tests/contract_documents.rs` for public exact-byte and query controls; the support root is under non-default `test-support`, with `test-support = ["pn-document/test-support", "pn-cbor-serde/test-support"]` when those lower features exist, plus its `contract_documents` module line, whose site operation spellings are `write-standalone`, `read-standalone` and `build-contract-query` (`def:testing:shared-events`). The selected envelope gate and release tests use `--no-default-features --features derive,naming,blake3,test-support`. Root lock changes go to the root integrator. Blob, media and bundle changes consume `crate::standalone` through the same file owner (`dec:documents:admission-owners`), (`rule:testing:shared-file-owner`).

**Requirement (Document package integration)** · `req:documents:contract-guide-document-integration` The `pn-document` package integration writer adds `pub mod contracts;` in `packages/document/src/lib.rs`, retaining private `name`, `binding` and `publication`; `contracts.rs` holds the explicit fixed CDDL-document model builder, independent exact-source fixture, selected entry and public `fixed_cddl_document_definition` handoff for `pn-envelope` under (`dec:documents:admission-owners`); the name-dependent agreement declarations in `contracts.rs` use `#[cfg(feature = "naming")]`, while source admission and preparation remain available without naming. In `packages/document/Cargo.toml`, keep the CDDL, native-value and account dependency selections and the existing `naming` feature meaning, and use the non-default `blake3` feature that the admitted hash adapter change adds (`req:adapters:hash-guide-document`); add only needed test-support or fixture dependency lines if absent. In `packages/document/src/test_support/mod.rs`, register the owner-local `contract_documents` support leaf under non-default `test-support`, with site operation spellings `read-contract`, `prepare-contract` and `agree-contract`; add the focused `contracts.rs` unit controls where private constructors are visible. A later change that adds extension discovery may need an edit in `contracts.rs`; its builder makes that edit and the document package integration writer applies it. Shared test and README changes go through the document package writer (`dec:documents:admission-owners`), (`rule:testing:shared-file-owner`).

**Requirement (Shared records)** · `req:documents:contract-guide-shared-integration` The root integrator applies root manifest and lock updates only if the package dependency or feature selection changes the resolved graph. The fixture maintainer registers any independent literal vectors in the shared fixture root, while the package owners create their exclusive vector leaves only for actual reused data. The testing-guide owner adds the focused test-file index entry when the tests exist; the status owner records guide acceptance and later implementation by their respective commit ids. No guide-only landing claims a test file or behavior already exists (`rule:testing:test-file-index`), (`rule:practice:documentation-verification`).

**Argument (Pinned form and consumers)** · `arg:documents:contract-guide-compatibility` Before stable release, a consumer pins the library revision whose zero-edition form it reads; the library promises neither compatibility with another revision nor change notice (`dec:transport:stable-identities`), (`dec:transport:separate-reuse`). The current five-key standalone declaration gives key 2 the kind role (`def:documents:wire-standalone-form`). A received contract's whitespace changes its exact complete-document preimage even if its logical model compares equal (`rule:documents:exact-cddl-text-body`). Typed stable, scalar and served-view facilities consume exact query bytes and agreement evidence through these boundaries; candidate enumeration remains composition's responsibility, and populated extension discovery remains the registry provider's responsibility (`dec:documents:admission-carrier-consumers`), (`cav:documents:admission-query-retrieval`).

## Open conditions · `sec:documents:contract-guide-open`

**Open Question (Provider joins)** · `open:documents:contract-guide-joins` Unresolved: the concrete CDDL syntax provider binds the selected lane, owned close and original failure to `ContractFailure` without losing a partial owner. Settles with (`open:cddl:concrete-account-binding`). Gap: the selected-root `PreparedContract<'description>` declares no consuming close, account lifetime or partial-plan failure owner (`listing:cbor:selected-root-guide-root`), although its prepared reservations transfer with it to the owner's final close (`dec:cbor:foundation-preparation-closing`); `CheckedContract::close` and preparation refusal need that close, which the selected-root checking guide owns. Unresolved: naming's `borrow_candidate` accepts supplied candidate bytes and `borrow_complete` accepts the constructed segmented CDDL carrier, each with its origin and checked view, whether that origin is moved or borrowed, which decides how `ContractFindings` holds it, and that a failed retained close can be returned with its original subject and cause. Settles with (`open:composition:naming-integration`). Unresolved: the selected fallible owned provider for native segmented output is admitted and qualified on the workspace compiler. Settles with (`open:execution:account-owned-promotion`). Gap: native `SegmentedOutput` lists `try_close` without a borrowed accessor for the closing cause of the owner it returns, which (`sig:execution:account-retained-return-interface`) requires; the native values guide owns that accessor and records the underlying carrier conflict in (`sig:cbor:native-guide-operations`). Unresolved: the stable typed runtime's admission witness has a concrete carrier field and constructor handoff in these two contract types, as (`def:documents:admission-sealed-instance`) requires. Settles with (`open:documents:admission-runtime-integration`). The stable-documents guide declares that witness; this guide declares no substitute. Unresolved: the returned head, output, naming result and failure owners qualify their borrowed or owned closing paths. Settles with (`open:execution:account-retained-owner-lifetime`). These qualifications preserve the design's selected lane and original account ownership (`dec:execution:account-retained-binding`), (`dec:execution:account-shared-borrow`).

**Caveat (Evidence limit)** · `cav:documents:contract-guide-evidence-limit` Additional randomized mixtures of ordinary comments, escaped literals and line endings are useful if the directive scanner changes: they could reveal a reserved-token misclassification beyond the required exact vectors, but the listed malformed, late and literal-neighbour controls cover the distinct current paths. Their owner is the `pn-document` package; the trigger is a scanner grammar change or a failed focused control, and the intended form is a seeded property test recorded under (`def:testing:deferred-test`). Backend qualification for BLAKE3 and detached CDDL syntax operation remains with their providers, not with this guide's literal controls (`open:adapters:backend-qualification`), (`open:cddl:concrete-account-binding`).
