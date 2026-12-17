# Typed stable and file documents · `guide:documents:stable-documents`

## Boundary · `sec:documents:stable-guide-boundary`

**Requirement (Specified change)** · `req:documents:stable-guide-boundary` This guide specifies the typed stable runtime in `pn-document` and the blob and media forms in `pn-envelope`; it does not assert that their code exists. It renders (`spec:documents:typed-admission-design`), (`rule:documents:typed-stable-documents`), (`sig:documents:admission-runtime`) and (`sig:documents:foundation-file-interface`) against the native values, CDDL, selected-root and naming guide interfaces. Code status belongs to (`tab:transport:implementation-gaps`). A stable value carries private immutable fields, an exact edition and a runtime-issued witness; the schema is an explicit CDDL model, never inferred from Rust fields. `pn-envelope` depends on `pn-document`, so the generic runtime imports no envelope form. The file forms use the generic runtime and the standalone framing helper supplied by the contract-document facility (`dec:documents:admission-owners`), (`def:documents:stable-type-attachment`).

**Argument (Meaning and supported form)** · `arg:documents:stable-guide-form` Namespace, edition, kind, form and body occupy standalone keys 0 through 4; media alone requires key 5. The blob kind is `io.github.siedelweber.pntransport.blob` and the media kind is `io.github.siedelweber.pntransport.media`, each under that same namespace, edition `[0,0,0]` and form `[1, "io.github.siedelweber.pntransport.det"]` before stable. Their byte-string bodies retain exact file bytes, including empty and non-text bytes. Blob has no media declaration, and media takes an explicit checked declaration without inspecting its body. The declaration-bearing document and a bare hash of its payload are different subjects (`def:documents:admission-declarations`), (`dec:transport:stable-identities`), (`rule:documents:wire-blob-kind-dispatch`), (`rule:documents:wire-media-kind-dispatch`).

## Interface contract · `sec:documents:stable-guide-interface`

**Signature (Consumed foundations)** · `sig:documents:stable-guide-consumed` `pn_cbor_serde::account::{Context, Lane, Count, Stop, RetainedReservation, ClosingLease, OwnedClosingLease}` comes from the Accounting design (`listing:execution:account-capability-types`), (`listing:execution:account-retained-types`), rendered by the account guide (`sec:execution:allowance-guide-interface`). Every productive port takes the caller's selected `&Lane<'_>`; a serial caller obtains it from `LaneAccount::root` or `OwnedAccount::root_lane`, and nested or forked work receives the selected lane (`dec:execution:account-shared-borrow`). Native values, builders, sinks and completion tokens are fixed by (`sig:cbor:native-values-handles`), (`sig:cbor:native-values-operations`), rendered by (`sig:cbor:native-guide-handles`), (`sig:cbor:native-guide-operations`). `CodecTyping`, `ProfileView`, `check_deterministic` and `write_deterministic` follow (`dec:cbor:native-values-typing-plan`) and (`listing:cbor:native-values-operations`), rendered by (`sig:cbor:deterministic-codecs-typing`), (`sig:cbor:deterministic-codecs-operations`); this guide copies no provider failure declaration. The CDDL model, retained text, read/write and equality operations follow (`dec:cddl:typed-document-interface`) and (`sig:cddl:syntax-account-port`), rendered by (`sig:cddl:guide-model`), (`sig:cddl:guide-text`) and (`sig:cddl:guide-format`). Its common binding uses the selected lane (`dec:cddl:syntax-account-binding`). A retained CDDL model requires owned closing, whose provider qualification remains open: Unresolved: retained CDDL model construction on an owned-backed lane. Settles with (`open:execution:account-owned-promotion`). Unresolved: the Rust rendering of the `pn-document` adapter that maps the selected lane to the CDDL port, with its qualified read, write, original-failure and retained-close paths. Settles with (`open:cddl:concrete-account-binding`).

**Signature (Consumed document evidence)** · `sig:documents:stable-guide-document-inputs` `pn_document::evaluation::{PreparedContract, RootSelector, CheckedView, CheckFailure, AdmittedRegistry, prepare, check}` follows the selected-root design (`sig:cbor:foundation-root-interface`), rendered by (`sig:cbor:selected-root-guide-root`) and (`sig:cbor:selected-root-guide-check`); `prepare` keeps `description, selector, extensions, lane` in that order. `pn_document::evaluation::{PreparedTheory, prepare_syntax_retained}` is rendered by (`sig:cbor:selected-root-guide-description`); a prepared contract borrows its theory, so the definition retains the theory for the prepared borrow. `CheckedView::codec_typing` keeps contract refusal outside the codec. The resolved name type and retained reading follow (`sig:composition:naming-reading`), rendered by (`sig:composition:declared-names-declarations`) and (`sig:composition:declared-names-reading`); the value's three-parameter naming method is supplied by the cache and naming facility under (`sig:documents:admission-name-trait`). This runtime declares no naming result or cache state. Unresolved: the constructor of naming's retained subject from complete bytes, origin and checked view. Settles with (`open:composition:naming-integration`).

**Signature (Provider guide joins)** · `sig:documents:stable-guide-provider-joins` Unresolved: the exact Rust form of the standalone framing helper used by blob and media, to which the contract operations delegate standalone spelling (`sig:documents:admission-contract-operations`). Settles with (`open:documents:admission-runtime-integration`). The contract-documents guide declares it in private `pn_envelope::standalone`; the public file forms remain at the `pn-envelope` crate root. Unresolved: the Rust carrier of the position's raw or stricter accepted byte set and its check, whose meaning is (`def:documents:foundation-accepted-set-binding`). Settles with (`open:documents:foundation-accepted-set-carrier`). The accepted-byte-sets guide declares the check used at construction and reading. Typed child and reference leaf reading uses `LeafView` and `read_leaf` as (`sig:composition:mechanisms-leaf-view`) fixes them, rendered by the composition-candidates guide; the typed runtime retains child bytes and the reference discriminator without fetching (`dec:documents:admission-children`).

**Signature (Definition and editions)** · `sig:documents:stable-guide-definition` These items are declared at `pn_document::typed` with `naming`. A definition binds an explicit CDDL model and exact source for each supported edition, a selected entry and field routes; its table selects exact triples, with no nearby fallback (`def:documents:stable-type-attachment`), (`dec:documents:admission-edition-selection`). Library-assigned editions and form versions are zero before stable; a caller may explicitly supply other descriptors only within the selected revision (`dec:transport:stable-identities`), (`dec:transport:separate-reuse`). `Count` has no infallible `Clone` (`dec:execution:account-public-traits`); copying an `Edition` or `FieldRoute` calls the fallible `Count::try_clone` within a copy admitted on the selected lane, which latches a host failure there under the enclosing phase (`sig:execution:account-count-interface`). `SchemaMaterial` retains `PreparedTheory` beside the model and exact source. A definition and its descriptors are parameterized by the syntax provider `P` and carry the value type only as `PhantomData<fn() -> T>`: a field of type `T::Syntax` would make them invariant in `T`, and since a sealed value borrows the definition and prepared state for its own `'support`, a borrow for that whole lifetime would then forbid their consuming close. Entry points name the provider as `T::Syntax`. The `syntax` argument of each schema constructor is the `pn-document` adapter over the same selected `lane` (`sig:cddl:guide-account-core`). The schema constructors and `DocumentDefinition::new` require an owned-backed selected lane before acquiring retained owned state; their failures retain untransferred inputs and any partial close, and consuming close returns its actual failure owner. The CDDL model needs the owned syntax provider and refusal carrier fixed by (`dec:cddl:syntax-account-binding`); the selected lane is passed through that port. Unresolved: qualification of the retained CDDL model provider. Settles with (`open:execution:account-owned-promotion`).

```rust
// pn_document::typed::definition, re-exported from pn_document::typed; feature "naming"
use pn_cbor_serde::account::Count;
use pn_cbor_serde::account::OwnedClosingLease;
use pn_cddl_serde::{Cddl, CddlOperationFailure, IntoModelFailure, ParsedCddl,
    SyntaxContext, UnclosedSyntax};
use crate::evaluation::{AdmittedRegistry, PreparedTheory, RootSelector};
use crate::Support;

#[derive(Debug, PartialEq, Eq)]
pub struct Edition { pub major: Count, pub minor: Count, pub patch: Count }
#[derive(Debug, PartialEq, Eq)]
pub struct FieldRoute { pub field: &'static str, pub contract_path: Vec<Count>, pub optional: bool }
#[derive(Debug)]
pub struct EditionDescriptor<P: SyntaxContext + ?Sized> {
    pub edition: Edition,
    pub schema: SchemaMaterial<Cddl<P>>,
    pub selector: RootSelector,
    pub routes: Vec<FieldRoute>,
    pub addition_to_previous: Option<Vec<FieldRoute>>,
}
#[derive(Clone, Copy, Debug)]
pub struct DocumentSupport<'support> {
    pub extensions: &'support AdmittedRegistry,
    pub naming: &'support Support<'support>,
}
#[derive(Debug)]
pub struct SchemaMaterial<M> {
    model: M,
    exact_source: Vec<u8>,
    theory: PreparedTheory,
    close: OwnedClosingLease,
}
impl<M> SchemaMaterial<M> {
    pub fn model(&self) -> &M;
    pub fn exact_source(&self) -> &[u8];
    pub(super) fn theory(&self) -> &PreparedTheory;
}
// Partial freeze: retained syntax constructors await the qualified owned provider.
#[derive(Debug)]
pub enum SchemaMaterialCause<'source, 'account, P: SyntaxContext + ?Sized> {
    Document(DocumentFailure<'account>),
    Syntax(CddlOperationFailure<'account, P>),
    IntoModel(IntoModelFailure<'source, P>),
}
#[derive(Debug)]
pub enum SchemaCloseCause<'view, 'account, P: SyntaxContext + ?Sized> {
    Document(pn_cbor_serde::account::Stop<'account>),
    Syntax(&'view <P::Close as pn_cddl_serde::SyntaxClose>::Failure),
}
#[derive(Debug)]
pub struct SchemaMaterialFailure<'source, 'account, P: SyntaxContext + ?Sized> {
    cause: SchemaMaterialCause<'source, 'account, P>,
    authored: Option<Cddl<P>>,
    received: Option<ParsedCddl<'source, P>>,
    source: Option<Vec<u8>>,
    unclosed: Option<UnclosedSyntax<P>>,
}
#[derive(Debug)]
pub struct SchemaMaterialCloseFailure<P: SyntaxContext + ?Sized> {
    model: Option<Cddl<P>>,
    unclosed: Option<UnclosedSyntax<P>>,
    exact_source: Vec<u8>,
    theory: PreparedTheory,
    close: OwnedClosingLease,
}
impl<P: SyntaxContext + ?Sized> SchemaMaterialCloseFailure<P> {
    pub fn close_failure(&self) -> Option<SchemaCloseCause<'_, '_, P>>;
}
impl<'source, 'account, P: SyntaxContext + ?Sized>
    SchemaMaterialFailure<'source, 'account, P> {
    pub fn cause(&self) -> &SchemaMaterialCause<'source, 'account, P>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<SchemaCloseCause<'_, '_, P>>;
}
impl<P: SyntaxContext + ?Sized> SchemaMaterial<Cddl<P>> {
    pub fn authored<'account>(model: Cddl<P>, syntax: &P,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, SchemaMaterialFailure<'static, 'account, P>>;
    pub fn received<'source, 'account>(parsed: ParsedCddl<'source, P>, syntax: &P,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, SchemaMaterialFailure<'source, 'account, P>>;
    pub fn agreed<'account>(model: Cddl<P>, exact_source: Vec<u8>, syntax: &P,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, SchemaMaterialFailure<'static, 'account, P>>;
    pub fn close(self) -> Result<(), SchemaMaterialCloseFailure<P>>;
}
#[derive(Debug)]
pub struct DocumentDefinition<P: SyntaxContext + ?Sized, T> {
    pub kind: &'static str,
    pub namespace: &'static str,
    pub editions: Vec<EditionDescriptor<P>>,
    identity: DefinitionIdentity,
    close: OwnedClosingLease,
    marker: core::marker::PhantomData<fn() -> T>,
}
#[derive(Debug)]
pub struct DefinitionBuildFailure<'account, P: SyntaxContext + ?Sized> {
    cause: DocumentFailure<'account>,
    editions: Vec<EditionDescriptor<P>>,
    failed_schema: Option<SchemaMaterialCloseFailure<P>>,
    close: Option<OwnedClosingLease>,
}
impl<'account, P: SyntaxContext + ?Sized> DefinitionBuildFailure<'account, P> {
    pub fn cause(&self) -> &DocumentCause<'account>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<DefinitionCloseCause<'_, P>>;
}
#[derive(Debug)]
pub struct DefinitionCloseFailure<P: SyntaxContext + ?Sized> {
    remaining: Vec<EditionDescriptor<P>>,
    failed_schema: Option<SchemaMaterialCloseFailure<P>>,
    close: OwnedClosingLease,
}
#[derive(Debug)]
pub enum DefinitionCloseCause<'view, P: SyntaxContext + ?Sized> {
    Document(pn_cbor_serde::account::Stop<'view>),
    Schema(SchemaCloseCause<'view, 'view, P>),
}
impl<P: SyntaxContext + ?Sized> DefinitionCloseFailure<P> {
    pub fn close_failure(&self) -> Option<DefinitionCloseCause<'_, P>>;
}
impl<P: SyntaxContext + ?Sized, T> DocumentDefinition<P, T> {
    pub fn new<'account>(kind: &'static str, namespace: &'static str,
        editions: Vec<EditionDescriptor<P>>, lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, DefinitionBuildFailure<'account, P>>;
    pub fn identity(&self) -> &DefinitionIdentity;
    pub fn close(self) -> Result<(), DefinitionCloseFailure<P>>;
}
```

**Argument (Definition authority)** · `arg:documents:stable-guide-definition` `SchemaMaterial::authored` keeps an authored model with completed `write_document` serialization, and `SchemaMaterial::received` keeps a received `ParsedCddl` model with its retained exact source. `SchemaMaterial::agreed` parses its supplied source and compares logical syntax through `Cddl::try_equal`; disagreement refuses, and neither side replaces the other (`alg:documents:admission-model-source`). Each constructor resolves the model through the CDDL resolver lookup and keeps the theory from `prepare_syntax_retained`, so an unused unrelated rule does not become mandatory (`sig:cddl:guide-resolver-lookup`), (`sig:cbor:selected-root-guide-description`). Every occurrence requiring a library-fixed schema pays full source/model agreement, selected-root preparation and support binding unless the caller supplied that exact prepared operand; a physical compiled plan does not select a cheaper trace (`dec:documents:admission-fixed-schemas`), (`rule:practice:compiled-definitions`), (`dec:execution:account-logical-reuse`). An earlier minor descriptor remains in a later reader's explicit table, and a new major is a distinct Rust struct (`dec:documents:admission-versioned-types`). The addition map admits only optional new positions and unchanged existing meanings (`dec:documents:admission-edition-selection`).

**Signature (Manual binding protocol)** · `sig:documents:stable-guide-adapter` This protocol is in `pn_document::typed::definition`, publicly re-exported from `pn_document::typed`. Its field cursor and builder are productive operations on the selected lane. `DocumentAdapter<'support>` is implemented by the sealed value, which borrows immutable naming support for that lifetime while its retained accounting authority is owned. `AdmissionWitness<'support>` contains runtime-issued operational state: a borrow of the exact definition's identity, selected edition and form, codec typing, naming support and original owned closing authorities. The definition identity is the address of the live definition's private token under that borrow; it is not issued from process-wide state. The form identity retains the selected plan's exact coordinate as a `Count`, copied only under the selected lane when needed. The adapter installs that state in `finish` and lends it from `witness`; it never constructs it. A field cursor yields a route and native event without recursively invoking serialization. `project` reads a draft for construction; `fields` reads only a sealed value. A checked builder accepts checked fields and produces a candidate. No ordinary Serde implementation confers admission (`def:documents:admission-binding-protocol`), (`sig:documents:admission-runtime`), (`dec:execution:account-retained-binding`), (`cav:documents:admission-manual-laws`).

```rust
// pn_document::typed::definition, re-exported from pn_document::typed; feature "naming"
use pn_cbor_serde::account::{Count, Lane, OwnedClosingLease, Stop};
use pn_cbor_serde::profile::typing::CodecTyping;
use pn_cbor_serde::value::native::ValueEvent;
use pn_cddl_serde::SyntaxContext;
use crate::evaluation::{CheckedView, PreparedContract};

#[derive(Debug)]
pub struct AdmissionWitness<'support> { definition: &'support DefinitionIdentity, edition: Edition,
    form: FormIdentity, typing: CodecTyping, support: DocumentSupport<'support>,
    contract: &'support PreparedContract<'support>,
    close: Vec<OwnedClosingLease> }
impl<'support> AdmissionWitness<'support> {
    pub(super) fn issue(definition: &'support DefinitionIdentity, edition: Edition,
        form: FormIdentity, typing: CodecTyping, support: DocumentSupport<'support>,
        contract: &'support PreparedContract<'support>, close: Vec<OwnedClosingLease>) -> Self;
    pub fn definition(&self) -> &DefinitionIdentity;
    pub fn edition(&self) -> &Edition;
    pub fn form(&self) -> &FormIdentity;
    pub(super) fn typing(&self) -> &CodecTyping;
    pub(super) fn support(&self) -> &DocumentSupport<'support>;
    pub(super) fn contract(&self) -> &'support PreparedContract<'support>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[derive(Debug)]
pub struct DefinitionIdentity { private: u8 }
#[derive(Debug)]
pub struct FormIdentity { private: Count }
#[derive(Debug)]
pub struct ProjectedField<'field> { pub route: &'static str, pub event: ValueEvent<'field> }
pub trait FieldCursor<'field, 'account>: core::fmt::Debug {
    fn next(&mut self, lane: &Lane<'account>)
        -> Result<Option<ProjectedField<'field>>, DocumentFailure<'account>>;
    fn close(self) -> Result<(), Self> where Self: Sized;
    fn close_failure(&self) -> Option<Stop<'account>>;
}
pub trait CheckedFieldBuilder<'bytes, 'contract, 'account>: core::fmt::Debug {
    type Candidate;
    fn push(&mut self, route: &FieldRoute, field: CheckedView<'bytes, 'contract>,
        lane: &Lane<'account>) -> Result<(), DocumentFailure<'account>>;
    fn finish(self, lane: &Lane<'account>)
        -> Result<Self::Candidate, DocumentFailure<'account>>;
    fn close(self) -> Result<(), Self> where Self: Sized;
    fn close_failure(&self) -> Option<Stop<'account>>;
}
pub trait DocumentAdapter<'support>: Sized + core::fmt::Debug {
    type Syntax: SyntaxContext + ?Sized;
    type Draft;
    type Candidate;
    type Cursor<'field, 'account>: FieldCursor<'field, 'account> where Self: 'field;
    type Builder<'bytes, 'contract, 'account>:
        CheckedFieldBuilder<'bytes, 'contract, 'account, Candidate = Self::Candidate>;
    fn project<'field, 'account>(draft: &'field Self::Draft, edition: &Edition,
        lane: &Lane<'account>) -> Result<Self::Cursor<'field, 'account>, DocumentFailure<'account>>
        where Self: 'field;
    fn fields<'field, 'account>(document: &'field Self,
        lane: &Lane<'account>) -> Result<Self::Cursor<'field, 'account>, DocumentFailure<'account>>;
    fn builder<'bytes, 'contract, 'account>(edition: &Edition,
        lane: &Lane<'account>)
        -> Result<Self::Builder<'bytes, 'contract, 'account>, DocumentFailure<'account>>;
    fn finish(candidate: Self::Candidate, witness: AdmissionWitness<'support>) -> Self;
    fn witness(&self) -> &AdmissionWitness<'support>;
}
```

**Argument (Witness and failure ownership)** · `arg:documents:stable-guide-witness` Only `admission.rs` constructs `AdmissionWitness`; its private fields bind definition, received or authored edition and selected form, retain the selected contract and immutable naming support, and own the `CodecTyping` and original closing authority, so `write` uses the retained edition and typing without a prepared-definition parameter (`dec:documents:admission-writing`), (`def:cbor:native-values-typing-lifetime`). The runtime consumes a draft; on refusal it returns no T, no witness and no completed bytes, while the prepared definition remains with its caller. A failed cursor or builder carries its already acquired partial owner and settles only prepaid cleanup. `finish` only moves the checked candidate and witness into private immutable storage; it performs no fallible or productive action and cannot reject after witness issuance. The runtime verifies the witness's subject and parity result at its private constructor, with a controlled substitution exercising the debug assertion (`verif:documents:admission-witness-assertion`), (`def:documents:admission-sealed-instance`).

**Signature (Prepared state and input)** · `sig:documents:stable-guide-prepared` These public declarations are at `pn_document::typed`. `RetainedInput` owns complete immutable content and its original borrowed reservations; construction from caller-owned bytes returns those bytes on refusal before custody transfer. Stored segments are nonempty, and an empty input has no segment. Its chunk cursor admits by logical 1,024-octet block from input origin, not by stored segment; extra nonempty pieces within an admitted block add no charge, and their count is bounded by that block's octets. `PreparedDocument` retains the exact definition, edition contracts, admitted registry and immutable naming support, with borrowed closing authority. `DocumentView` borrows the complete input and prepared contract while owning its own witness and cursor reservations. The loan of each Lane handle ends when its productive call returns; these owners hold the account lifetime, not that handle (`sig:documents:admission-runtime`), (`dec:documents:admission-resource-closing`), (`dec:execution:account-retained-binding`), (`dec:execution:account-logical-delivery`).

```rust
// pn_document::typed::{definition,admission,read}; re-exported at pn_document::typed; feature "naming"
use pn_cbor_serde::account::{ClosingLease, Count, Lane, RetainedReservation, Stop};
use pn_cddl_serde::SyntaxContext;
use crate::evaluation::{PreparedContract, CheckedView};

#[derive(Debug)]
pub struct RetainedInput<'account> { segments: Vec<Vec<u8>>, octets: Count,
    retained: Vec<RetainedReservation<'account>> }
#[derive(Debug)]
pub struct InputChunks<'input, 'account> { input: &'input [Vec<u8>], position: Count,
    segment_index: usize, segment_offset: usize, close: ClosingLease<'account> }
impl<'input, 'account> InputChunks<'input, 'account> {
    pub fn next(&mut self, lane: &Lane<'account>)
        -> Result<Option<&'input [u8]>, DocumentFailure<'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
impl<'account> RetainedInput<'account> {
    pub fn from_bytes(bytes: Vec<u8>, lane: &Lane<'account>)
        -> Result<Self, InputFailure<'account>>;
    pub fn octets(&self) -> &Count;
    pub fn chunks(&self, lane: &Lane<'account>)
        -> Result<InputChunks<'_, 'account>, DocumentFailure<'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
#[derive(Debug)]
pub struct PreparedDocument<'definition, 'support, 'account,
    P: SyntaxContext + ?Sized, T> {
    definition: &'definition DocumentDefinition<P, T>,
    support: DocumentSupport<'support>,
    editions: Vec<PreparedEdition<'definition, P>>,
    close: ClosingLease<'account>,
}
#[derive(Debug)]
struct PreparedEdition<'definition, P: SyntaxContext + ?Sized> {
    edition: &'definition EditionDescriptor<P>,
    contract: PreparedContract<'definition> }
impl<'definition, 'support, 'account, P: SyntaxContext + ?Sized, T>
    PreparedDocument<'definition, 'support, 'account, P, T> {
    pub fn definition(&self) -> &'definition DocumentDefinition<P, T>;
    pub fn identity(&self) -> &DefinitionIdentity;
    pub fn support(&self) -> &DocumentSupport<'support>;
    pub fn supports(&self, edition: &Edition, lane: &Lane<'account>)
        -> Result<bool, DocumentFailure<'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
#[derive(Debug)]
pub struct DocumentView<'input, 'contract, 'support, 'account,
    T: DocumentAdapter<'support>> {
    input: &'input RetainedInput<'account>,
    checked: CheckedView<'input, 'contract>,
    definition: &'contract DefinitionIdentity,
    edition: Edition,
    form: FormIdentity,
    witness_close: RetainedReservation<'account>,
    cursor_close: ClosingLease<'account>,
    marker: core::marker::PhantomData<fn() -> T>,
}
impl<'input, 'contract, 'support, 'account, T: DocumentAdapter<'support>>
    DocumentView<'input, 'contract, 'support, 'account, T> {
    pub fn input(&self) -> &'input RetainedInput<'account>;
    pub fn checked(&self) -> &CheckedView<'input, 'contract>;
    pub fn definition(&self) -> &'contract DefinitionIdentity;
    pub fn edition(&self) -> &Edition;
    pub fn form(&self) -> &FormIdentity;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Signature (Runtime operations)** · `sig:documents:stable-guide-operations` These functions are called at `pn_document::typed`; the crate-root `pn_document::prepare` belongs to naming. `DocumentSupport` binds both required support inputs, and `prepare` selects disabled cache retention. `construct`, `read_owned` and `deterministic_bytes` return owners without an account lifetime; each requires an owned-backed selected lane before acquisition and preserves `OwnerRequired` on a borrowed-only lane. `read_view` and `prepare` return borrowed account-bound owners. `read_owned` selects custody transfer or an explicit copy as an input; a refused transfer returns the original owner. `write` retains its caller's sink and accepted prefix on failure and returns `Written` only after complete output. `prepare_with_cache` takes an explicit immutable plan; `close_cache` borrows the sealed value exclusively and spends retained prepaid authority without a productive lane receiver. Unresolved: concrete `CachePlan`, `CacheClosed` and `CacheCloseFailure` declarations for these two entries, carrying the plan and slots of (`def:documents:admission-cache-keys`). Settles with (`open:documents:admission-runtime-integration`). The document naming caches guide, which owns `pn_document::typed::cache`, has not yet declared those carrier types and owes them (`listing:documents:admission-runtime`), (`dec:documents:admission-resource-closing`), (`dec:execution:account-owned-closing`), (`dec:documents:admission-writing`).

```rust
// pn_document::typed::{admission,read,write}; public through pn_document::typed; feature "naming"
use pn_cbor_serde::account::Lane;
use pn_cbor_serde::encode::native::{CodecSink, Written};
use crate::publication::ByteLease;
use crate::typed::cache::{CacheCloseFailure, CacheClosed, CachePlan};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputCustody { Transfer, Copy }
pub fn prepare<'support, 'account, T: DocumentAdapter<'support>>(
    definition: &'support DocumentDefinition<T::Syntax, T>,
    support: DocumentSupport<'support>, lane: &Lane<'account>,
) -> Result<PreparedDocument<'support, 'support, 'account, T::Syntax, T>,
    DocumentFailure<'account>>;
// Partial freeze: CachePlan is supplied by pn_document::typed::cache.
pub fn prepare_with_cache<'support, 'account, T: DocumentAdapter<'support>>(
    definition: &'support DocumentDefinition<T::Syntax, T>,
    support: DocumentSupport<'support>, cache_plan: &CachePlan<'support>,
    lane: &Lane<'account>,
) -> Result<PreparedDocument<'support, 'support, 'account, T::Syntax, T>,
    DocumentFailure<'account>>;
pub fn construct<'support, 'account, T: DocumentAdapter<'support>>(
    draft: T::Draft, edition: &Edition,
    prepared: &'support PreparedDocument<'support, 'support, 'account, T::Syntax, T>,
    lane: &Lane<'account>,
) -> Result<T, DocumentFailure<'account>>;
pub fn read_view<'input, 'contract, 'support, 'account, T: DocumentAdapter<'support>>(
    input: &'input RetainedInput<'account>,
    prepared: &'contract PreparedDocument<'_, 'support, 'account, T::Syntax, T>,
    lane: &Lane<'account>,
) -> Result<DocumentView<'input, 'contract, 'support, 'account, T>, DocumentFailure<'account>>;
pub fn read_owned<'support, 'account, T: DocumentAdapter<'support>>(
    input: RetainedInput<'account>, custody: InputCustody,
    prepared: &'support PreparedDocument<'support, 'support, 'account, T::Syntax, T>,
    lane: &Lane<'account>,
) -> Result<T, ReadOwnedFailure<'account>>;
pub fn write<'support, 'account, T: DocumentAdapter<'support>>(
    document: &T, output: &mut CodecSink<'_>, lane: &Lane<'account>,
) -> Result<Written, DocumentFailure<'account>>;
pub fn deterministic_bytes<'support, 'account, T: DocumentAdapter<'support>>(
    document: &T, lane: &Lane<'account>,
) -> Result<ByteLease, DocumentFailure<'account>>;
// Partial freeze: CacheClosed and CacheCloseFailure are supplied by pn_document::typed::cache.
pub fn close_cache<'support, T: DocumentAdapter<'support>>(
    document: &mut T,
) -> Result<CacheClosed, CacheCloseFailure>;
```

**Signature (Completed byte lease)** · `sig:documents:stable-guide-byte-lease` The existing `pn_document::ByteLease` is revised in private `publication.rs` and remains re-exported at the crate root. It owns complete immutable nonempty segments and their original owned closing authority. Its cursor exposes ordered pieces with a selected lane on each advance; it admits once per logical 1,024-octet block, with no second charge for a piece split by storage within that block. Each piece is nonempty, so physical piece traversal within a block is bounded by its admitted octets. No contiguous-document borrow is promised. A consuming close retains the lease on pending or failed settlement, and `close_failure` borrows the recorded cause without allocating (`dec:documents:admission-writing`), (`dec:documents:admission-resource-lifetimes`), (`sig:execution:account-retained-return-interface`), (`rule:execution:bounded-logical-work-units`).

```rust
// pn_document::publication; module private, ByteLease re-exported as pn_document::ByteLease
use pn_cbor_serde::account::{Count, Lane, OwnedClosingLease, Stop};
#[cfg(feature = "naming")]
use crate::typed::DocumentFailure;
#[derive(Debug)]
pub struct ByteLease { segments: Vec<Vec<u8>>, close: OwnedClosingLease }
#[cfg(feature = "naming")]
#[derive(Debug)]
pub struct ByteLeaseChunks<'lease, 'account> { lease: &'lease ByteLease, position: Count,
    segment_index: usize, segment_offset: usize,
    close: pn_cbor_serde::account::ClosingLease<'account> }
impl ByteLease {
    #[cfg(feature = "naming")]
    pub fn chunks<'account>(&self, lane: &Lane<'account>)
        -> Result<ByteLeaseChunks<'_, 'account>, DocumentFailure<'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[cfg(feature = "naming")]
impl<'lease, 'account> ByteLeaseChunks<'lease, 'account> {
    pub fn next(&mut self, lane: &Lane<'account>)
        -> Result<Option<&'lease [u8]>, DocumentFailure<'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Signature (Failure classes)** · `sig:documents:stable-guide-failure` The carrier is at `pn_document::typed`. `DocumentCause::Operational` borrows the account's retained stop; it does not allocate a detached snapshot. The stop distinguishes exhaustion, ActionEnded, cancellation, adapter violation and returned host, source or storage failure without replacing their first cause. A retained structural path is an independently admitted `ValuePath::try_copy_in` result made before a stop; absence reports only the already available fixed location. A failure that acquired resources retains its partial owner, path and closing authority, and a failed close returns the actual owner. `InputFailure` returns the untransferred bytes; `ReadOwnedFailure` returns untransferred input. An absent close cause means settlement is pending, not successful. A carrier's `close_failure` borrows from the carrier itself because its owned closing authority lends its cause only for that borrow; an owner holding only borrowed authority returns `Stop<'account>`. `RetainedReservation` has no failure accessor, so an owner holding one keeps the closing `Stop` returned by its release permit beside it and lends that (`listing:execution:account-retained-types`), (`dec:execution:account-release-signals`). Every accessor below is nonallocating (`def:documents:admission-failures`), (`def:cbor:native-values-retained-context`), (`sig:execution:account-retained-return-interface`), (`dec:execution:account-retained-binding`).

```rust
// pn_document::typed; feature "naming"
use pn_cbor_serde::account::{Count, OwnedClosingLease, RetainedReservation, Stop};
use pn_cbor_serde::value::native::ValuePath;
#[derive(Debug)]
pub enum DocumentCause<'account> {
    Malformed { offset: Option<Count> },
    Nonconforming { path: Option<ValuePath<'account>> },
    Ambiguous { path: Option<ValuePath<'account>> },
    Unsupported { capability: &'static str },
    EvidenceUnavailable { capability: &'static str },
    Operational(Stop<'account>),
}
#[derive(Debug)]
pub struct DocumentFailure<'account> {
    cause: DocumentCause<'account>,
    partial_bytes: Vec<Vec<u8>>,
    borrowed_close: Vec<RetainedReservation<'account>>,
    owned_close: Vec<OwnedClosingLease>,
}
impl<'account> DocumentFailure<'account> {
    pub fn cause(&self) -> &DocumentCause<'account>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[derive(Debug)]
pub struct InputFailure<'account> {
    cause: DocumentFailure<'account>, bytes: Option<Vec<u8>>,
}
impl<'account> InputFailure<'account> {
    pub fn cause(&self) -> &DocumentCause<'account>;
    pub fn into_bytes(self) -> Result<Vec<u8>, Self>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
#[derive(Debug)]
pub struct ReadOwnedFailure<'account> {
    cause: DocumentFailure<'account>, input: Option<RetainedInput<'account>>,
}
impl<'account> ReadOwnedFailure<'account> {
    pub fn cause(&self) -> &DocumentCause<'account>;
    pub fn into_input(self) -> Result<RetainedInput<'account>, Self>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
```

**Argument (Failure and close)** · `arg:documents:stable-guide-failure` `Malformed` covers incomplete or multiply rooted bytes, invalid standalone layout and invalid media syntax; `Nonconforming` covers an exact declaration, profile, route or contract mismatch; `Ambiguous` covers more than one completed selection. `Unsupported` names a missing capability, including `owned-closing`, `account-lane` and `reservation-lane`, while `EvidenceUnavailable` names recognized but unqualified support. An owned-result entry checks its selected lane for owned closing before acquiring resources; a foreign account or reservation refuses before productive admission, preserving original custody, and an existing bound stop takes precedence. Exactly reaching a ceiling remains allowed; a refused allowance stops productive work and resolver calls only under that account, in every lane, without affecting work under another account. Every acquired scratch page, candidate and retained input has prepaid finite closing. Closing and ordinary drop use only that reservation; drop alone is no certificate of settlement (`dec:execution:account-capability-identity`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`), (`dec:execution:account-retained-finish`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Table (Declaration status)** · `tab:documents:stable-guide-status` Each declaration above has one status. Public types implement `Debug`; formatting is diagnostic outside productive work unless a caller separately admits it. The simple `InputCustody` choice also implements `Clone`, `Copy`, `PartialEq` and `Eq`. A frozen rendering follows a fixed design contract; a partial freeze names the remaining provider type or evidence condition (`dec:transport:component-guide-boundary`), (`rule:testing:lint-contract`), (`dec:execution:account-public-traits`).

|Declarations|Status and settling question|
|------------|----------------------------|
|`Edition`, `FieldRoute`, `EditionDescriptor`, `DocumentSupport`|Frozen under (`def:documents:stable-type-attachment`), (`dec:documents:admission-edition-selection`) and (`sig:documents:admission-runtime`)|
|`DocumentDefinition`, `DefinitionBuildFailure`, `DefinitionCloseFailure`, `DefinitionCloseCause` and their methods|Partial freeze: consuming definition close is specified here; the CDDL owned close carrier of (`dec:cddl:syntax-account-binding`) awaits its provider under (`open:cddl:concrete-account-binding`)|
|`SchemaMaterial`, `SchemaMaterialCause`, `SchemaMaterialFailure`, `SchemaCloseCause`, `SchemaMaterialCloseFailure` and their constructors, accessors and close methods|Partial freeze: the CDDL owned-result provider and the `pn-document` adapter await (`open:cddl:concrete-account-binding`) and (`open:execution:account-owned-promotion`); the CDDL refusal carrier for an owned result is unsettled in the CDDL design (`cav:cddl:guide-contract-state`)|
|`AdmissionWitness`, `DefinitionIdentity`, `FormIdentity`, `ProjectedField`, `FieldCursor`, `CheckedFieldBuilder`, `DocumentAdapter` and their listed accessors and methods|Frozen under (`def:documents:admission-binding-protocol`), (`sig:documents:admission-runtime`) and (`dec:execution:account-retained-binding`)|
|`RetainedInput`, `InputChunks`, `PreparedDocument`, `DocumentView`, their constructors, accessors and close methods|Frozen borrowed retention under (`dec:documents:admission-resource-closing`) and (`sig:execution:account-retained-return-interface`)|
|`InputCustody`, `prepare`, `construct`, `read_view`, `read_owned`, `write`, `deterministic_bytes`|Frozen under (`listing:documents:admission-runtime`), (`dec:documents:admission-resource-closing`) and (`dec:execution:account-shared-borrow`); owned success waits for (`open:execution:account-owned-promotion`)|
|`prepare_with_cache`, `close_cache`|Partial freeze: entry roles, order and return classes are fixed by (`listing:documents:admission-runtime`); carrier types for (`def:documents:admission-cache-keys`) await (`open:documents:admission-runtime-integration`)|
|The revised `pn_document::ByteLease`, `ByteLeaseChunks`, their ordered access and consuming close|Frozen under (`dec:documents:admission-writing`), (`dec:documents:admission-resource-lifetimes`) and (`dec:execution:account-retained-binding`)|
|`DocumentCause`, `DocumentFailure`, `InputFailure`, `ReadOwnedFailure`, their accessors and close methods|Partial freeze: failure classes, borrowed stop and returned owner are fixed by (`def:documents:admission-failures`) and (`sig:execution:account-retained-return-interface`); a selected-root partial owner borrowing input or contract still needs a concrete failure lifetime binding under (`open:documents:admission-runtime-integration`)|
|`BlobDocumentV0`, `MediaDocumentV0`, `BlobView`, `MediaView` and their methods|Frozen under (`def:documents:admission-file-types`), (`sig:documents:foundation-file-interface`) and (`dec:transport:stable-identities`)|

**Signature (File forms)** · `sig:documents:stable-guide-files` `BlobDocumentV0<'support>` is implemented in private `pn_envelope::blob`, `MediaDocumentV0<'support>` in private `pn_envelope::media`; callers use crate-root re-exports. Both own immutable bodies and the witness's owned closing authority while borrowing immutable naming support for `'support`. Their `from_bytes` constructors return untransferred bytes on refusal; `from_input` selects custody explicitly and returns untransferred input on refusal. Borrowed views expose exact declarations and body without creating a second admitted owner. The media declaration is explicit and never inferred from body bytes (`def:documents:admission-file-types`), (`sig:documents:foundation-file-interface`), (`dec:execution:account-retained-binding`).

```rust
// pn_envelope::{blob,media}; modules private, root re-exports behind feature "naming"
// Private alias in each leaf; signatures expand it.
type Prepared<'support, 'account, T> = pn_document::typed::PreparedDocument<'support, 'support,
    'account, <T as pn_document::typed::DocumentAdapter<'support>>::Syntax, T>;
#[derive(Debug)]
pub struct BlobDocumentV0<'support> { body: Vec<u8>,
    witness: pn_document::typed::AdmissionWitness<'support> }
#[derive(Debug)]
pub struct MediaDocumentV0<'support> { body: Vec<u8>, media_type: String,
    witness: pn_document::typed::AdmissionWitness<'support> }
#[derive(Debug)]
pub struct BlobView<'a, 'support> { document: &'a BlobDocumentV0<'support> }
#[derive(Debug)]
pub struct MediaView<'a, 'support> { document: &'a MediaDocumentV0<'support> }
impl<'support> BlobDocumentV0<'support> {
    pub fn from_bytes<'account>(bytes: Vec<u8>,
        prepared: &'support Prepared<'support, 'account, Self>,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, pn_document::typed::InputFailure<'account>>;
    pub fn from_input<'account>(input: pn_document::typed::RetainedInput<'account>,
        custody: pn_document::typed::InputCustody,
        prepared: &'support Prepared<'support, 'account, Self>,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, pn_document::typed::ReadOwnedFailure<'account>>;
    pub fn view(&self) -> BlobView<'_, 'support>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
}
impl<'support> MediaDocumentV0<'support> {
    pub fn from_bytes<'account>(bytes: Vec<u8>, media_type: &str,
        prepared: &'support Prepared<'support, 'account, Self>,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, pn_document::typed::InputFailure<'account>>;
    pub fn from_input<'account>(input: pn_document::typed::RetainedInput<'account>,
        custody: pn_document::typed::InputCustody,
        prepared: &'support Prepared<'support, 'account, Self>,
        lane: &pn_cbor_serde::account::Lane<'account>)
        -> Result<Self, pn_document::typed::ReadOwnedFailure<'account>>;
    pub fn view(&self) -> MediaView<'_, 'support>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<pn_cbor_serde::account::Stop<'_>>;
}
impl BlobView<'_, '_> {
    pub fn namespace(&self) -> &'static str;
    pub fn kind(&self) -> &'static str;
    pub fn edition(&self) -> &pn_document::typed::Edition;
    pub fn form(&self) -> &pn_document::typed::FormIdentity;
    pub fn body(&self) -> &[u8];
}
impl MediaView<'_, '_> {
    pub fn namespace(&self) -> &'static str;
    pub fn kind(&self) -> &'static str;
    pub fn edition(&self) -> &pn_document::typed::Edition;
    pub fn form(&self) -> &pn_document::typed::FormIdentity;
    pub fn body(&self) -> &[u8];
    pub fn media_type(&self) -> &str;
}
```

**Argument (File declaration checks)** · `arg:documents:stable-guide-media` The media string is a single-line ASCII carrier. Type, subtype and parameter names are 1–127 characters, start alphanumeric and then use the admitted restricted alphabet; names compare case-insensitively and duplicate parameter names refuse. The parser retains original case, quoting, spacing and parameter order; quoted values and escapes are checked without rewriting. It refuses CR, LF, invalid controls, wildcard names, continuations and extended-name syntax. An initial qualified checker admits parameter-free `text/plain`, parameter-free `application/octet-stream`, and `text/plain` with one `charset` of `US-ASCII` or `UTF-8`, case-insensitively. A recognized declaration lacking qualified checker evidence returns `EvidenceUnavailable`; an unknown checker returns `Unsupported`. The body remains opaque regardless of declaration (`dec:documents:admission-media-syntax`), (`def:documents:admission-media-parameters`), (`dec:documents:admission-media-initial`), (`open:documents:admission-media-evidence`).

## Implementation and accounting · `sec:documents:stable-guide-implementation`

**Procedure (Definition and preparation)** · `alg:documents:stable-guide-preparation` `typed/definition.rs` validates exact kind and namespace literals, edition triples, selected roots and field routes. It prepares each edition through the selected-root evaluator over the `PreparedTheory` its `SchemaMaterial` retains, borrowed for `'definition`, with a copy of the edition's selector and `&AdmittedRegistry` as the evaluator's third parameter, and keeps the selected `CodecTyping` as codec-owned route data, not a CDDL callback. It checks each new minor descriptor against an explicit addition map, rejects altered old routes and required new fields, and retains the previous descriptor. Preparation may keep immutable plans only for the same source, root, extensions and selected routes; reuse does not change the prescribed charge (`dec:documents:admission-schema-preparation`), (`dec:documents:admission-edition-selection`), (`dec:execution:account-logical-reuse`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`). Gap: an accounted copy of `RootSelector`. The selected-root `prepare` consumes its selector by value while `prepare` here borrows the definition that retains it, and the selected-root checking guide declares no copy for the selector, whose argument carrier awaits (`open:cddl:concrete-account-binding`); no open question asks for the copy, so the selected-root checking guide owes it (`sig:cbor:selected-root-guide-root`).

**Procedure (Construction and strict reading)** · `alg:documents:stable-guide-pipeline` `typed/admission.rs` consumes a draft into private fields, validates its edition and field routes, completes alternative selection before honoring an enum arm, and writes once with the native deterministic writer to a private segmented output. `typed/read.rs` validates one complete original root, exact declarations, selected contract and constraints, then calls the check-only deterministic profile reader on those original bytes. It builds checked fields and re-emits the candidate through `typed/write.rs` to a comparison sink; exact chunk-by-chunk equality and complete consumption precede the witness. The same strict path checks construction's private bytes. No result is sealed from an earlier draft, a digest equality or a repaired input. Present null stays distinct from absent optional fields; an earlier minor keeps its received edition on a later write (`alg:documents:admission-construction`), (`alg:documents:admission-strict-read`), (`def:documents:admission-presence-choices`), (`inv:representation:a-reader-checks-bytes-and-never-rewrites-them`).

**Procedure (Output and retention)** · `alg:documents:stable-guide-output` `typed/write.rs` projects only sealed fields through `DocumentAdapter::fields`, builds their native value and uses `write_deterministic` with the codec typing the witness retains; `Written` follows only complete output. The four typed leaves reach each other's private state only through `pub(super)` accessors. `deterministic_bytes` uses `SegmentedOutput`, transfers completed immutable bytes into `pn_document::ByteLease` with their original owned closing authority, and charges the full writer and result materialization on every demand. Construction and reading release their private parity bytes at the prescribed checkpoint after issuing the witness; explicit cache retention is a separate input to preparation and does not change this charge. The returned lease closes explicitly after its borrowers end, using its retained reservation; physical last-reference timing selects no accounting transition (`dec:documents:admission-writing`), (`dec:documents:admission-cache-account`), (`dec:documents:admission-resource-closing`), (`dec:execution:account-retained-binding`).

**Procedure (Accounted sequence)** · `alg:documents:stable-guide-account` Each productive entry uses its selected `&Lane<'_>` through syntax, evaluator, codec, projection, comparison, naming and cache access. Preparation enters the exact supplied definition, checks its edition and routes in table order, prepares each selected root, and retains the registry and naming support. Supplying the exact `PreparedDocument` pays the prepared-use boundary: 4 W structural entry, the prescribed lookup and comparison, 1 W slot access and 1 W exit, plus administration; physical plan reuse alone pays full preparation. Construction enters the draft, selects an exact edition, projects each field occurrence, validates routes and alternatives, emits private bytes and strictly reads those bytes before issuing a witness. Strict reading checks the original complete root, declarations, contract and deterministic profile, builds checked fields, emits a candidate to a comparison sink, compares exact octets across logical chunk boundaries, and checks remaining input before issuing a witness. Writing and `deterministic_bytes` traverse the sealed fields on every demand; the latter also pays result materialization. A failure stops the dependent suffix and leaves only prepaid close (`dec:documents:admission-check-order`), (`alg:documents:admission-strict-read`), (`dec:documents:admission-schema-preparation`), (`dec:documents:admission-writing`), (`dec:execution:account-logical-reuse`).

**Procedure (Document quantities and lookup)** · `alg:documents:stable-guide-quantities` Each retained witness, runtime-state header, prepared-description header, support handle, cache entry and comparison cursor reserves one 128-logical-byte resident record; a retained chunk cursor uses that same cursor role. A prepared description adds one such record per supported definition entry and field binding. Document-owned byte storage reserves successive 1,024-octet logical blocks with one 32-byte link each: a known final extent reserves its exact short block, an unknown output reserves a full block before its first octet, and empty output reserves none. A transferred provider buffer keeps its original reservation and is not priced as a new document block. A requested copy pays its logical materialization separately. An in-memory comparison reserves two 128-byte cursors without copying its subject. Variable field values, `CodecTyping`, syntax, selected forms and descriptor plans retain their providers' separate quantities and close quotes. Edition dispatch searches declaration order, comparing major, minor and patch in sequence by exact-natural comparisons; identifier keys compare length and then octets by naming's logical equality trace. Media duplicate-parameter search visits preceding parameters in source order, comparing lengths and then ASCII-folded octets with two reads, two folds and one scalar comparison per octet. These are prescribed logical searches regardless of any physical index (`dec:documents:admission-resource-lifetimes`), (`dec:documents:admission-logical-lookups`), (`def:execution:account-logical-materialization`), (`dec:composition:naming-key-equality`).

**Procedure (Logical units and close)** · `alg:documents:stable-guide-close-trace` Each local resource entry reserves a structural entry, checked slot access, logical release and exit before acquisition: 38 base W plus administration and counter growth. For R acquired local resources, the prepaid close starts at R and visits them in reverse acquisition order with R+1 exact-natural zero comparisons, R exact-natural decrements and 5+38R base W, plus each primitive's administration; delegated provider close quotes are added once. A one-resource close therefore has 43 base W, two comparisons and one decrement; an empty local close has 5 base W and one comparison. Every release is signalled once; an already recorded outcome is completed at its checkpoint without a second physical signal. A failed or pending close returns the actual owner, retained capacity and separate cause; an ended close does not retry. Logical 1,024-octet blocks, exact counter limbs and retained extents determine charges, independent of host delivery partitions, page layout, physical caches or process state. Each source dependency has an operation occurrence, role and logical offset, with finite delivery attempts; synchronous resident access has no suspension site. Each input-controlled traversal advances by an admitted finite unit and uses iterative continuation storage. A wrapper concatenates the provider's prescribed primitive sequence and adds only its own stated work. An implementation may save physical work only while charging as if the prescribed logical actions took place in their stated order (`dec:documents:admission-resource-closing`), (`dec:execution:account-release-signals`), (`dec:execution:account-logical-delivery`), (`dec:execution:account-logical-suspension`), (`def:execution:account-delivery-attempts`), (`dec:execution:allowance-guide-sequence-scope`), (`dec:execution:account-logical-layout`), (`prin:execution:make-accounting-fair-and-predictable`), (`rule:execution:counted-library-work`), (`rule:execution:bounded-logical-work-units`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Argument (Lifetime and close)** · `arg:documents:stable-guide-lifetime` `DocumentView` keeps the complete original input and selected contract live and owns only its separately reserved witness and cursor records. `read_owned` takes the supplied custody mode and either transfers existing reservations or admits an explicit copy; neither mode may borrow from a discarded view. `RetainedInput`, `PreparedDocument` and `DocumentView` retain borrowed reservations for `'account`. A sealed T, `ByteLease` and retained CDDL model hold owned closing authority and require the owned-backed lane; their application borrows remain independent of the Lane handle. If a candidate retains native codec values, their original holder and reservation records transfer with them; disposal traverses their values and then holder records under the provider's finite trace, without a document-owned duplicate scan. Each explicit consuming close is the owner's logical checkpoint after dependent borrows end. Ordinary drop performs only prepaid finite disposal and records its outcome; it does not certify settlement (`dec:documents:admission-resource-closing`), (`dec:execution:account-retained-binding`), (`dec:execution:account-retained-holder`), (`dec:execution:account-value-disposal`), (`dec:execution:account-retained-finish`), (`sig:execution:account-retained-return-interface`).

**Table (Returned owners)** · `tab:documents:stable-guide-owners` Each operation's account receiver is the selected lane. `close` is consuming and returns the same owner when settlement is pending or fails; the caller can inspect `close_failure` without allocating (`sig:execution:account-retained-return-interface`), (`dec:documents:admission-resource-closing`).

|Result|Retained ownership and borrows|Closing point|
|------|------------------------------|-------------|
|`SchemaMaterial`|Owned CDDL model, exact source and prepared theory; model retains its syntax provider's owned close|Close the model and source after all prepared contracts borrowing the theory end|
|`DocumentDefinition`|Owns edition descriptors and their schema owners with one original owned close|Explicit close after every prepared state and sealed value borrowing it ends|
|Schema and definition build or close failures|Retain untransferred model, parsed source or descriptors and any actual unclosed provider owner with its separate cause|Build failures expose consuming close; a terminal close failure retains its owner and cause without retry|
|`RetainedInput`|Owned complete bytes and original `RetainedReservation<'account>` values; borrows the account|Explicit close after input views end|
|`InputChunks` and `ByteLeaseChunks`|Borrow their immutable byte owner and the account; own their cursor record and borrowed close|Explicit close after their last logical piece and before their byte owner closes|
|`PreparedDocument`|Borrows definition, extension registry and naming support; owns prepared entries and borrowed close|Explicit close after dependent views and sealed values end|
|`DocumentView`|Borrows complete input and selected prepared contract; owns witness and cursor reservations under `'account`|Explicit close before input or prepared state closes|
|Sealed T, including blob and media|Owns immutable fields, witness and original `OwnedClosingLease`; borrows selected prepared contract and naming support for `'support`|Explicit close after document views and naming calls end|
|`ByteLease`|Owns immutable completed segments and their original owned close|Explicit close after byte and name borrows end|
|`InputFailure`, `ReadOwnedFailure`, `DocumentFailure`|Retain original cause, untransferred input where applicable, and any acquired partial reservations|Consuming close returns the carrier on pending or failed settlement|
|`Written`|Completion token with no document-owned retained payload; the caller owns the output sink separately|No document close for the token|
|`CacheClosed`|The cache facility supplies its concrete result carrier; the sealed value's cache capacity has settled|Its provider fixes any remaining result ownership|

## Files and integration requests · `sec:documents:stable-guide-integration`

**Procedure (Exclusive leaves)** · `alg:documents:stable-guide-files` The implementation introduces `packages/document/src/typed.rs`, `packages/document/src/typed/{definition,admission,read,write}.rs`, `packages/document/tests/stable_documents.rs`, `packages/envelope/src/{blob,media}.rs`, and `packages/envelope/tests/stable_documents.rs`. The document leaves own definition validation, witness construction, strict read and parity write respectively. The envelope leaves own fixed explicit CDDL definitions, blob/media fields and declaration checking. Blob and media call the contract facility's exact standalone framing helper in `packages/envelope/src/standalone.rs`. The cache facility's module and initialization edits to `typed.rs`, `typed/admission.rs` and `typed/read.rs` are applied by the document package owner (`dec:documents:admission-owners`), (`rule:testing:shared-file-owner`).

**Requirement (Document package integration)** · `req:documents:stable-guide-document-integration` The `pn-document` package owner adds `pub mod typed;` behind `naming` in `packages/document/src/lib.rs`, without crate-root re-export of `typed::{prepare, construct, read_view, read_owned, write, deterministic_bytes}`; the crate root exports naming's `prepare`. Keep `mod binding;`, `mod name;` and `mod publication;` private, re-exporting `ByteLeaseChunks` beside the existing `ByteLease` under `naming`. In `packages/document/src/publication.rs`, revise `ByteLease` to the completed byte lease signature above and remove its `AsRef<[u8]>` bound; a consumer adapts to the revised library interface in its own code. An internal constructor accepts only completed emission. Add focused owner-local test support sites and the test target to the package manifest; restriction expectations are site-local unless several sites express one stated invariant. The root owner applies an actual lock change caused by the manifest (`dec:documents:admission-writing`), (`dec:execution:account-retained-binding`), (`rule:testing:shared-file-owner`), (`rule:testing:lint-contract`).

**Requirement (Envelope package integration)** · `req:documents:stable-guide-envelope-integration` The `pn-envelope` package owner adds private `mod blob; mod media;` and crate-root re-exports `BlobDocumentV0`, `BlobView`, `MediaDocumentV0` and `MediaView` behind its `naming` feature in `packages/envelope/src/lib.rs`, which selects `pn-document/naming`; the focused test enables that feature. It wires the test and owner-local support module in its shared roots and manifest. The forms call the exact standalone helper supplied by contract-document admission. An edit needed in that helper is applied by its envelope file owner. The root owner updates the workspace lock only for an actual manifest change (`dec:documents:admission-owners`), (`rule:testing:shared-file-owner`).

**Requirement (Repository integration)** · `req:documents:stable-guide-repository-integration` The testing index owner adds focused document and envelope test entries with the corresponding code. The package owners add the literal vector IDs and site-local test support described below. The verification owner supplies the measured entry for both packages, including default and `test-support` selections. No new runner or policy file is needed (`rule:testing:test-file-index`), (`dec:transport:component-guide-boundary`).

## Trace and focused evidence · `sec:documents:stable-guide-evidence`

**Table (Assertions and neighbours)** · `tab:documents:stable-guide-trace` The trace applies (`rule:practice:assertion-labels`) and (`verif:documents:admission-controls`).

|Region|Ground and argument|Assertion or refusal|Valid neighbour and broken control|
|------|-------------------|--------------------|----------------------------------|
|`typed/definition.rs`|(`dec:documents:admission-edition-selection`): one exact edition table and explicit optional addition map|Each fixed-schema use pays source/model agreement and selected-root preparation unless its exact prepared operand is supplied; public preparation refuses bad additions in release|Optional new field; changed old route|
|`typed/admission.rs`|(`def:documents:admission-sealed-instance`): only parity of this candidate earns a witness|Private witness debug assertion of same definition, edition, selected form and subject (`verif:documents:admission-witness-assertion`)|Checked candidate; substituted subject|
|`typed/read.rs`|(`alg:documents:admission-strict-read`): check original bytes and compare a fresh emission|Release refusal on any byte difference or trailing byte|Exact emission; over-wide head or lost field|
|`typed/write.rs`|(`dec:documents:admission-writing`): completion follows all output|No `Written` on a failed sink|Complete sink; accepted prefix then refusal|
|`envelope/{blob,media}.rs`|(`def:documents:admission-file-types`): key 5 belongs only to media|Release refusal on blob key 5 and absent, null or invalid media text|Exact opaque body; altered declaration|

**Table (Minimal cases)** · `tab:documents:stable-guide-cases` Literal expected bytes come from independent fixed vectors, not the output being tested (`rule:testing:independent-expectations`). Owner-local `Site` operations are `prepare-stable`, `construct-stable`, `read-stable`, `write-stable`, `read-blob` and `read-media`, with one-based fault ordinals (`def:testing:shared-events`).

|Case and path|Literal vector and expected result|Fault site and boundary|
|-------------|----------------------------------|-----------------------|
|Private enum and optional fields, `typed/admission.rs`|`stable-enum-v0`: checked construction and exact bytes; `stable-ambiguous-v0`: `Ambiguous` without T|`construct-stable` field selection 1; prepaid candidate close|
|Earlier minor, `typed/read.rs`|`stable-minor-earlier`: absent new field and exact earlier re-emission; `stable-minor-null`: present null remains present|`read-stable` edition dispatch 1; retained original input|
|Strict parity, `typed/read.rs`|`stable-overwide`, `stable-wrong-category`, `stable-duplicate-key`, `stable-trailing`, `stable-dropped-field`: refusal and no witness|`read-stable` parity block 1 or first mismatch; no repaired output|
|Blob body, `envelope/blob.rs`|`blob-empty`, `blob-binary`: exact body; `blob-key-five`: refusal|`read-blob` declaration 5; no type inference|
|Media declaration, `envelope/media.rs`|`media-case-quoted`: exact spelling; `media-missing`, `media-null`, `media-duplicate`: refusal; `media-unknown-checker`: unsupported|`read-media` declaration 5; no body decoder|
|Account and borrow, typed leaves|`stable-exact-limit`: completes at its ceiling; `stable-one-short`: allowance refusal before the next action; `compile_fail` doctests in `typed.rs` for private mutation, witness construction and an escaping view|`write-stable` parity block 1; retained lease closes|

**Verification (Commands and limits)** · `verif:documents:stable-guide-cases` The implementation gate selects `cargo test -p pn-document --features naming --test stable_documents`, `cargo test -p pn-envelope --features naming --test stable_documents`, and each package's unit and `test-support` targets through the repository's measured verification entry, plus format, Clippy and release-profile controls under that entry. The substituted-subject witness control reaches the crate-private constructor, so it is a `#[cfg(test)]` module of `typed/admission.rs`, not a case in the integration test file. A normal unit run cannot prove real backing admission, allocator failure, long-lived retained closure or arbitrary CDDL equivalence; the named controls verify their concrete cases. The package owner supplies the final target and feature argv when those targets exist, and records measured tool, profile and exit evidence under (`sig:testing:design-measure`), (`cav:practice:mock-evidence`). No local compiler result is claimed by this guide.

## Interpretation and open joins · `sec:documents:stable-guide-open`

**Argument (Exact identity)** · `arg:documents:stable-guide-compatibility` An unsupported edition refuses rather than selecting a nearby descriptor. Within a supplied table, a reader that accepts an earlier minor keeps that received edition and writes it exactly; a different major uses a distinct struct and a new checked construction (`dec:documents:admission-versioned-types`). Media spelling remains part of the complete document value, so different accepted case or quoting produces different bytes and may produce different names. Before stable, every library-assigned edition and form version is zero and no pinned revision carries a compatibility or change-notice promise (`dec:documents:admission-edition-selection`), (`dec:documents:admission-media-syntax`), (`dec:transport:stable-identities`), (`dec:transport:separate-reuse`).

**Open Question (Provider joins)** · `open:documents:stable-guide-joins` Unresolved: qualification of the owned closing provider needed by sealed values, `ByteLease` and retained CDDL models. Settles with (`open:execution:account-owned-promotion`). Unresolved: the exact Rust form of the standalone framing helper. Settles with (`open:documents:admission-runtime-integration`). Unresolved: the Rust carrier of the position's accepted-byte check. Settles with (`open:documents:foundation-accepted-set-carrier`). Unresolved: the integrated CDDL provider and the `pn-document` adapter used by schema construction. Settles with (`open:cddl:concrete-account-binding`). Unresolved: the constructor of naming's retained subject from sealed complete bytes and their origin. Settles with (`open:composition:naming-integration`). Gap: a checked borrowed view over a `RetainedInput` of several admitted segments. (`sig:documents:admission-runtime`) lets retained input hold admitted segments, while selected-root checking reads one `ValueView` (`sig:cbor:selected-root-guide-check`) and (`alg:cbor:native-values-incremental-input`) gives the borrowed decoder one contiguous source and assembles independently owned chunks only by owned materialization; no open question holds this join, which rests with the Document admission design. `RetainedInput::from_bytes`, the one constructor declared here, retains at most one segment, so it is unaffected; a constructor transferring several provider segments waits on that decision. Unresolved: cache plan and cache result carrier used by `prepare_with_cache` and `close_cache`. Settles with (`open:documents:admission-runtime-integration`). Unresolved: a partial checked owner that borrows input or contract during a consuming `read_owned` refusal. Settles with (`open:documents:admission-runtime-integration`). Its concrete failure lifetime is part of this typed runtime. Media checkers beyond the admitted initial set await qualification under (`open:documents:admission-media-evidence`). The named providers declare their own joins; these typed entries reuse them without a parallel carrier.
