# Declared names, readings and encounters · `guide:composition:declared-names`

**Abstract (Buildable naming boundary)** · `abst:composition:declared-names` This guide renders the `pn-document` procedure, carrier, reading and encounter design in (`spec:composition:naming-design`). Implementation status belongs to (`tab:transport:implementation-gaps`) by code commit. `pn-hash` owns its independent byte protocol, `pn-cbor-serde` owns native bytes and values, and `pn-document` owns the meaning of a declared name. The boundary does not fetch a subject, decide GraphQL policy or confer authenticity (`dec:composition:naming-owners`), (`rule:practice:development-order`).

## Interface contract · `sec:composition:declared-names-interface`

**Decision (Contract status and consumers)** · `dec:composition:declared-names-contract-status` Declarations that render contracts fixed or delegated by design are frozen, including type keys, procedures, support, carriers, readings, checks, encounter, `NameMatched`, field storage, private constructors, lifetimes, module paths and account arguments (`def:composition:naming-type-key`), (`def:composition:naming-procedure`), (`dec:composition:naming-support`), (`sig:composition:naming-carriers`), (`sig:composition:naming-reading`), (`sig:composition:naming-check`), (`alg:composition:naming-encounter`), (`dec:composition:naming-result-shape`), (`dec:transport:component-guide-boundary`). The concrete account interface binds the account joins (`sec:execution:account-concrete-interface`), (`sig:execution:account-capability-interface`), (`sig:execution:account-error-interface`). No declaration here proposes a new meaning or responsibility. A partial freeze with unresolved parameter types fixes the signature's name, parameter roles and order, and result class. Every public type implements `Debug` (`dec:execution:account-public-traits`). The `pn-document` binding, typed-document and composition facilities consume the resolved type, checked subject and encounter gate; `pn-envelope` and GraphQL routes consume checked references and candidate findings through `pn-document` (`tab:composition:naming-handoffs`).

**Signature (Consumed selection and byte protocol)** · `sig:composition:declared-names-consumed` The account items are imported at `pn_cbor_serde::account`, gated on `any(serde, value)`, with `Count` at `pn_cbor_serde::account::Count` (`listing:execution:account-capability-types`), (`listing:execution:account-error-types`), (`sig:execution:account-count-interface`). Every productive port here takes `&Lane<'_>` under (`dec:execution:account-shared-borrow`). A serial caller consumes its `Context` into `LaneAccount` and lends `root()`, or selects `OwnedAccount` before borrowing and lends `root_lane()`; nested and forked calls pass the selected lane. `Context` remains the serial substrate and setup/observation surface, not an alternative productive receiver. The lane selects the accounting coordinate without changing the scheduled charge; exclusive access belongs to a mutable cursor, sink or capability (`dec:execution:account-lane-capabilities`). The two providers this guide calls take the same receiver: the selected-root guide's `PreparedContract::declared_name_type` and `CheckedView` accessors (`listing:cbor:selected-root-guide-root`), (`listing:cbor:selected-root-guide-check`) and the hash-admission guide's session and erased-handle `start` (`sig:adapters:hash-guide-session`), (`sig:adapters:hash-guide-erased`). `pn_hash::{ByteAlgorithm, ByteHashState}` are present at the `pn_hash` crate root under every feature selection, as declared below (`sig:composition:hash-guide-byte-algorithm`), (`listing:composition:naming-byte-protocol`); the separate `Hasher` trait's 32-byte result does not bound them. `CodecTyping` is at `pn_cbor_serde::profile::typing`. `ReadView<'input>` and `ValueView<'view>` are imported at `pn_cbor_serde::value::native` (`sig:cbor:native-guide-handles`). The selected-root provider declares `PreparedContract<'description>`, opaque cloneable `ContractPath` without a lifetime, and `CheckedView<'bytes, 'contract>` in its crate-private `evaluation::root` module and re-exports them from public `pn_document::evaluation`; this guide imports them at `crate::evaluation` (`listing:cbor:selected-root-guide-root`), (`sig:cbor:selected-root-guide-check`). A build uses these names only through their providers, without a copied local account, hash trait or codec view (`dec:composition:naming-hash-account`), (`dec:composition:naming-migration`).

```rust
// Frozen imports at their provider paths.
use pn_cbor_serde::account::{ClosingLease, Count, Lane, OperationFailure, PrimitiveCost, RetainedReservation, Stop};
use pn_cbor_serde::profile::typing::CodecTyping;
use pn_cbor_serde::value::native::{ReadView, ValueView};
use crate::evaluation::{CheckedView, ContractPath, PreparedContract}; // public at pn_document::evaluation
use crate::adapters::hashing::AdmittedHashAlgorithm; // borrowing handle; its public form is the hash guide's

// Present in pn_hash at the crate root, with no feature gate.
pub trait ByteAlgorithm {
    type Digest: AsRef<[u8]>;
    type Error;
    type State: ByteHashState<Digest = Self::Digest, Error = Self::Error>;
    const ID: &'static str;
    const OUTPUT_LEN: usize;
    fn start() -> Result<Self::State, Self::Error>;
}
pub trait ByteHashState {
    type Digest: AsRef<[u8]>;
    type Error;
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
    fn finish(self) -> Result<Self::Digest, Self::Error>;
}
```

**Signature (Declaration and support)** · `sig:composition:declared-names-declarations` The public `name.rs` surface behind `naming`, re-exported at the crate root, declares the complete type key, procedure and borrowed support. `Procedure` binds one reading, input form, parameters, algorithm identifier, width, vectors and uniqueness flag. `Support::prepare` borrows the caller's separate immutable procedure, admitted-algorithm and profile sequences and their backing for its lifetime, without requiring static storage or taking supplier state. An outside supplier obtains an `AdmittedHashAlgorithm` through the public fallible borrowing constructor in `pn_document::adapters::hashing` under `hash-protocol`, then lends it in the algorithm sequence; a raw `ByteAlgorithm` or identifier alone cannot enter support (`dec:composition:naming-support`), (`sig:adapters:custom-hash`), (`dec:adapters:hash-entry`). The hash-admission guide renders that public handle type and constructor; its present rendering (`sig:adapters:hash-guide-erased`) declares the handle crate-local, so until it renders the public form `Support::prepare` is built and exercised with crate-local handles and the outside-supplier route waits on that guide. The naming constructor validates syntax and declaration consistency in sequence order and searches preceding entries for duplicate identifiers before returning usable support. Invalid syntax, duplicates and inconsistent declarations return located `Nonconforming` with role and declaration position; an account stop keeps its own class, and failure leaves caller sequences and handles owned by the caller. Construction starts no hash session and creates no registry entry. Later resolution searches procedure, its algorithm, then required profile; missing or invalid support stops the dependent search, and the adapter checks each selected admission and cost identity without repeating naming lookup (`dec:composition:naming-logical-lookups`), (`dec:adapters:resolve`). Identifier equality compares exact octet lengths first and stops on unequal lengths without inspecting payload; equal lengths compare corresponding octets in admitted 1,024-octet blocks and a final shorter block, retaining the full block containing a first unequal octet (`dec:composition:naming-key-equality`), (`dec:execution:account-logical-lookup`). `resolve_type` returns a borrowed `ResolvedNameType` with its single declared flag, without hashing; unknown required support is `Unsupported`. An explicitly supplied prepared support pays the common prepared-use boundary and lookup trace, while an unprepared sequence first pays full validation regardless of physical cache or index (`dec:execution:account-logical-reuse`). Both construction and resolution take the caller's selected productive lane under (`dec:execution:account-shared-borrow`).

```rust
// Frozen: declared in src/name.rs behind feature "naming"; callers write
// pn_document::NameKind, pn_document::resolve_type and so on.
pub enum NameKind<'a> { Blob, Reproducible { profile: &'a str } }
pub struct NameType<'a> { pub procedure: &'a str, pub kind: NameKind<'a> }
pub enum InputForm { RetainedBytes, DeterministicDocument, CheckedProjection, ExternalPreimage }
pub struct Procedure<'a> {
    pub id: &'a str,
    pub input_form: InputForm,
    pub parameters: &'a [u8],
    pub algorithm_id: &'a str,
    pub output_len: usize,
    pub claims_uniqueness: bool,
    pub vectors: &'a [ProcedureVector<'a>],
}
pub struct ProcedureVector<'a> {
    pub subject: &'a [u8],
    pub preimage: &'a [u8],
    pub digest: &'a [u8],
}
// Frozen public support preparation; borrowed sequences retain declaration order.
pub struct Support<'support> {
    procedures: &'support [Procedure<'support>],
    algorithms: &'support [AdmittedHashAlgorithm<'support>],
    profiles: &'support [&'support str],
}
impl<'support> Support<'support> {
    pub fn prepare(
        procedures: &'support [Procedure<'support>],
        algorithms: &'support [AdmittedHashAlgorithm<'support>],
        profiles: &'support [&'support str],
        lane: &Lane<'_>,
    ) -> Result<Self, OperationFailure>;
}
pub struct ResolvedNameType<'support> {
    declaration: &'support Procedure<'support>,
    kind: NameKind<'support>,
    implementation: &'support AdmittedHashAlgorithm<'support>,
}
pub fn resolve_type<'support>(
    name_type: NameType<'_>, support: &'support Support<'support>, lane: &Lane<'_>,
) -> Result<ResolvedNameType<'support>, OperationFailure>;
```

**Argument (Declaration authority)** · `arg:composition:declared-names-declaration-authority` Support preparation compares identifier syntax and immutable declarations within each role sequence; an invalid identifier, duplicate or inconsistent declaration returns located `Nonconforming` with that role and declaration position, leaving caller inputs owned. Resolution then checks the selected algorithm admission and cost identity without another naming search (`dec:composition:naming-support`), (`dec:composition:naming-logical-lookups`). A fixed conflicting executable declaration follows the compiled-definition discipline. The result's single flag comes from the procedure declaration, never an encoded value or method argument. `io.github.siedelweber.pntransport.blake332` denotes the supplied exact-byte procedure using ordinary unkeyed BLAKE3's first 32 bytes and claims uniqueness. The algorithm with the same spelling occupies a separate lookup role. An outside procedure may use another fixed length, including the independent test implementation's non-32-byte output (`rule:composition:wire-name-type-declarations`), (`def:composition:naming-algorithm`).

**Signature (Wire carriers and resolution)** · `sig:composition:declared-names-carriers` The following carriers render (`sig:composition:naming-carriers`) with its lifetime lists. `parse_name` performs structural parsing only; `resolve_name` resolves support before checking width; `read_reference` is callable only by the checked document reader and therefore `pub(crate)`. A public byte string cannot construct `TypedReference`. `IdentityName` has a private constructor through `require_identity`, which rejects a known false flag as contract nonconformance. `ResolvedName` holds the resolved type and width-checked digest, and `TypedReference` additionally holds the prepared contract and path; `TypedReference::name` lends that resolved name, so a checked reference and a standalone name reach the same `check_name`. The input owner retains original carrier bytes (`tab:composition:naming-handoffs`). `OwnedName` copies the digest only through the account into admitted storage and transfers its closing obligation to an explicit consuming close. At a checked position, `read_reference` first obtains the complete `NameType` and authoritative position from the prepared contract's accounted `declared_name_type` operation, then resolves that type through naming support and checks digest width. A position without a declared type yields no `TypedReference`; a value-dependent position requires completed branch selection before lookup. The prepared contract owns this mapping, so naming adds no position map (`dec:composition:foundation-reference-type-provider`), (`dec:composition:naming-support`), (`dec:composition:naming-carriers`), (`alg:composition:naming-dispatch`), (`dec:execution:account-retained-binding`).

```rust
// Frozen: declared in src/name/carrier.rs behind feature "naming"; callers write
// pn_document::EncodedName and so on, and the crate writes crate::name::read_reference.
pub struct EncodedName<'input> { procedure: &'input str, kind: NameKind<'input>, digest: &'input [u8] }
pub struct ResolvedName<'input, 'support> {
    name_type: ResolvedNameType<'support>, digest: &'input [u8],
}
pub struct TypedReference<'input, 'contract, 'support> {
    name: ResolvedName<'input, 'support>,
    contract: &'contract PreparedContract<'contract>,
    path: ContractPath,
}
impl<'input, 'contract, 'support> TypedReference<'input, 'contract, 'support> {
    pub fn name(&self) -> &ResolvedName<'input, 'support>;
}
pub struct IdentityName<'input, 'support>(ResolvedName<'input, 'support>);
pub struct OwnedName<'account, 'support> {
    name_type: ResolvedNameType<'support>,
    digest: Vec<u8>,
    handle_storage: RetainedAuthority<'account>,
    digest_storage: RetainedAuthority<'account>,
}
impl<'input, 'support> ResolvedName<'input, 'support> {
    pub fn to_owned_name<'account>(&self, lane: &Lane<'account>)
        -> Result<OwnedName<'account, 'support>, OperationFailure>;
}
impl<'account, 'support> OwnedName<'account, 'support> {
    pub fn name(&self) -> ResolvedName<'_, 'support>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub fn parse_name<'input>(input: &'input [u8], lane: &Lane<'_>)
    -> Result<EncodedName<'input>, OperationFailure>;
pub fn resolve_name<'input, 'support>(
    encoded: EncodedName<'input>, support: &'support Support<'support>, lane: &Lane<'_>,
) -> Result<ResolvedName<'input, 'support>, OperationFailure>;
pub(crate) fn read_reference<'input, 'contract, 'support>(
    digest: &'input [u8], contract: &'contract PreparedContract<'contract>,
    path: ContractPath, support: &'support Support<'support>, lane: &Lane<'_>,
) -> Result<TypedReference<'input, 'contract, 'support>, OperationFailure>;
pub fn require_identity<'input, 'support>(
    name: ResolvedName<'input, 'support>,
) -> Result<IdentityName<'input, 'support>, IdentityRefusal<'input, 'support>>;
pub struct IdentityRefusal<'input, 'support> { pub name: ResolvedName<'input, 'support> }
```

**Argument (Wire distinction)** · `arg:composition:declared-names-wire` Standalone names encode the three-item CBOR array `[procedure, kind, digest]`; blob kind is `0`, reproducible kind is `[1, profile]`. A concrete typed reference encodes only the digest byte string, with procedure, kind/profile and expected document kind in the checked position contract. A raw byte string has no reference meaning. Library identity positions use their fixed exact-byte BLAKE3 type, and the explicit blob/reproducible branch remains part of the containing form. Structural parser errors are `Malformed`; unknown procedure, algorithm or required profile is `Unsupported` with no flag; only a resolved supported declaration can reject a wrong digest width as `Malformed`. An admitted procedure lacking cost evidence is `EvidenceUnavailable`, and a supplier returning an invalid length is `AdapterContractViolation` (`listing:transport:wire-name-cddl`), (`listing:transport:wire-library-reference-cddl`), (`rule:composition:wire-name-dispatch-and-checking`).

**Signature (Retained reading and checks)** · `sig:composition:declared-names-reading` The following reading and check render (`sig:composition:naming-reading`) and (`sig:composition:naming-check`), with the design's `ReadingInput<'input, 'contract>`. `RetainedSubject` borrows a complete instance, sealed publication or supplied complete candidate bytes with their origin and any checked view; its owned route transfers existing reservations and closing authority or admits an explicitly requested copy. Naming creates no second byte store or selected-form carrier (`dec:composition:naming-retained-handoff`). The sealed-publication route borrows the private frozen-segment view, exact length, origin and completed contract/form evidence with its attached owner and lease, including during read-back before sealing; its cursor yields initialized ranges without storage calls (`dec:composition:sealed-access-naming-backing`). `ReadingInput` borrows that complete subject and the resolved type. `PreparedContract<'description>` is covariant in `'description`; `CheckedView<'bytes, 'contract>` and `CheckedChildren<'bytes, 'contract>` are covariant in `'contract`, so contract borrows may shorten to a common use lifetime (`sig:cbor:selected-root-guide-variance`). Native `ValueView<'view>` and `Children<'view>` are covariant in their input lifetime (`sig:cbor:native-guide-handles`). `RetainedSubject` constructors and `prepare` are partial freezes for those types, while their roles, order and result classes are fixed (`tab:composition:naming-handoffs`). `prepare` admits adapter state and prepaid close before entry; `advance` reports continuation without a digest; consuming `finish` returns a digest only after complete selected reading and hash finish, while a refusal returns `ReadingFinishFailure` retaining the session and the original borrowed `Stop` as its cause (`sig:execution:account-retained-return-interface`). The session retains its closing lease and ends through consuming `close`; a finished reading retains handle and digest reservations with their closing authority. These borrowed results retain the enclosing account for `'account` independently of a shorter lane-handle borrow, including across lane completion and join (`dec:execution:account-retained-binding`). `ReadingSession`, `FinishedReading`, `NameCheck`, `CheckedSubject` and `OwnedName` each end through a consuming `close` that spends only their prepaid release. Each retained authority is held in the crate-private `RetainedAuthority`: `Held` keeps the `RetainedReservation` until close converts it with `into_close`, `Closing` keeps the `ClosingLease` that a pending or failed `try_close` returned, and `Settled` marks an authority already closed, so a close that settles one authority and not the next still returns the actual owner. A returned owner's `close_failure` borrows the retained cause through `ClosingLease::failure`, and a pending checkpoint alone reports none. After the digest's physical release its storage is the empty released-payload marker, so a returned owner lends no digest bytes and serves only `close_failure` and `close` (`sig:execution:account-retained-return-interface`), (`dec:execution:account-retained-finish`). `check_name` compares the completed digest with the expected name and returns `NameCheck` with its result, flag, subject and name type. `name_subject` omits an expected digest; `FinishedReading::digest` lends its completed digest. `NameCheck::matched` alone constructs `CheckedSubject`; mismatch retains the subject for separate findings but cannot enter an encounter. `SubjectOrigin` is declared in ungated `name.rs`, exported as `pn_document::SubjectOrigin` for the descriptor constraint boundary (`def:constraints:descriptor-truth-and-locations`).

**Signature (Retained subject constructors)** · `sig:composition:declared-names-subject-constructors` `RetainedSubject::borrow_complete`, `borrow_sealed` and `borrow_candidate` each take, in order, the corresponding complete provider borrow, `SubjectOrigin`, optional checked view and the selected lane, returning `Result<RetainedSubject<'input, 'contract>, OperationFailure>`. The sealed constructor takes the provider's private frozen-segment view and its attached owner and lease as one provider borrow, without an extra storage call (`dec:composition:sealed-access-naming-backing`). `RetainedSubject::take_complete`, `take_sealed` and `take_candidate` take, in the same order, a provider-owned complete carrier, origin, optional checked view, an explicit transfer-or-copy mode and an owned-backed lane; they return `Result<OwnedRetainedSubject<'contract>, RetainedSubjectTransferFailure<'contract>>`. The failure carrier retains the untransferred provider owner and original cause, and `OwnedRetainedSubject` retains its byte backing, origin, evidence and `OwnedClosingLease` until consuming close. `OwnedRetainedSubject::as_borrowed` lends those fields as `RetainedSubject` without copying or reacquiring them; its consuming `close` returns `Result<(), Self>` if release or settlement has not completed, and `close_failure` borrows the retained cause through `OwnedClosingLease::failure`. The owned-backed preflight returns `OwnerRequired` before admission on a borrowed-only lane (`dec:execution:account-owned-closing`), (`dec:execution:account-retained-binding`). These are partial freezes: names, provider roles, parameter order and result classes are fixed, while provider carrier parameter types, optional-view lifetimes, transfer mode's concrete type and covariance depend on the provider joins. Unresolved: the concrete `CompleteBytes` and owned provider carrier types, constructor parameter types and borrowed-to-owned lifetime evidence. Settles with (`open:composition:naming-integration`).

```rust
// Frozen: SubjectOrigin is declared in src/name.rs with no feature gate; the crate
// writes crate::name::SubjectOrigin and callers write pn_document::SubjectOrigin.
pub struct SubjectOrigin<'input> { pub binding: &'input str, pub ordinal: Count }
// Frozen: declared in src/name/reading.rs behind feature "naming"; callers write
// pn_document::RetainedSubject, pn_document::check_name and so on.
// CompleteBytes: unresolved concrete provider-backed representation.
pub struct RetainedSubject<'input, 'contract> {
    bytes: CompleteBytes<'input>,
    checked: Option<CheckedView<'input, 'contract>>,
    origin: SubjectOrigin<'input>,
}
pub struct ReadingInput<'input, 'contract> {
    pub subject: &'input RetainedSubject<'input, 'contract>,
    pub name_type: &'input ResolvedNameType<'input>,
}
// Partial freeze: provider carrier types wait on open:composition:naming-integration.
pub struct OwnedRetainedSubject<'contract> { /* byte backing, origin, evidence, OwnedClosingLease */ }
pub struct RetainedSubjectTransferFailure<'contract> { /* untransferred provider owner and cause */ }
impl<'contract> OwnedRetainedSubject<'contract> {
    pub fn as_borrowed(&self) -> RetainedSubject<'_, 'contract>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'_>>;
}
// Crate-private, declared in src/name.rs behind feature "naming".
pub(crate) enum RetainedAuthority<'account> {
    Held(RetainedReservation<'account>),
    Closing(ClosingLease<'account>),
    Settled,
}
// ReadingState: private progress owning the hash run, cursor and closing lease.
pub struct ReadingSession<'input, 'contract, 'account> { state: ReadingState<'input, 'contract, 'account> }
pub enum ReadingAdvance { More, Ready }
pub struct FinishedReading<'input, 'contract, 'account> {
    pub subject: &'input RetainedSubject<'input, 'contract>,
    pub name_type: &'input ResolvedNameType<'input>,
    digest: Vec<u8>,
    handle_storage: RetainedAuthority<'account>,
    digest_storage: RetainedAuthority<'account>,
}
impl<'input, 'contract, 'account> FinishedReading<'input, 'contract, 'account> {
    pub fn digest(&self) -> &[u8];
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub fn prepare<'input, 'contract, 'account>(
    input: ReadingInput<'input, 'contract>, lane: &Lane<'account>,
) -> Result<ReadingSession<'input, 'contract, 'account>, OperationFailure>;
impl<'input, 'contract, 'account> ReadingSession<'input, 'contract, 'account> {
    pub fn advance(&mut self, lane: &Lane<'account>) -> Result<ReadingAdvance, OperationFailure>;
    pub fn finish(self, lane: &Lane<'account>)
        -> Result<FinishedReading<'input, 'contract, 'account>, ReadingFinishFailure<'input, 'contract, 'account>>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
pub struct ReadingFinishFailure<'input, 'contract, 'account> {
    session: ReadingSession<'input, 'contract, 'account>,
    cause: Stop<'account>,
}
impl<'input, 'contract, 'account> ReadingFinishFailure<'input, 'contract, 'account> {
    pub fn into_session(self) -> ReadingSession<'input, 'contract, 'account>;
    pub fn cause(&self) -> &Stop<'account>;
}
pub enum CheckResult { Match, HashMismatch }
pub struct NameCheck<'check, 'contract, 'account> {
    result: CheckResult,
    claims_uniqueness: bool,
    subject: &'check RetainedSubject<'check, 'contract>,
    name_type: &'check ResolvedNameType<'check>,
    expected: &'check [u8], // the expected digest of the complete key
    handle_storage: RetainedAuthority<'account>,
}
pub struct CheckedSubject<'check, 'contract, 'account> { check: NameCheck<'check, 'contract, 'account> }
pub fn check_name<'check, 'contract, 'account>(
    expected: &'check ResolvedName<'check, 'check>,
    subject: &'check RetainedSubject<'check, 'contract>,
    lane: &Lane<'account>,
) -> Result<NameCheck<'check, 'contract, 'account>, OperationFailure>;
pub fn name_subject<'input, 'contract, 'account>(
    name_type: &'input ResolvedNameType<'input>,
    subject: &'input RetainedSubject<'input, 'contract>,
    lane: &Lane<'account>,
) -> Result<FinishedReading<'input, 'contract, 'account>, OperationFailure>;
impl<'check, 'contract, 'account> NameCheck<'check, 'contract, 'account> {
    pub fn result(&self) -> CheckResult;
    pub fn claims_uniqueness(&self) -> bool;
    pub fn matched(self) -> Result<CheckedSubject<'check, 'contract, 'account>, Self>;
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
impl<'check, 'contract, 'account> CheckedSubject<'check, 'contract, 'account> {
    pub fn close(self) -> Result<(), Self>;
    pub fn close_failure(&self) -> Option<Stop<'account>>;
}
```

**Signature (Encounter gate)** · `sig:composition:declared-names-encounter` This gate renders (`alg:composition:naming-encounter`). In its serial lane it compares the explicit accumulator key with `first`, then with `next`, stopping at the first inequality before any subject-byte comparison (`dec:composition:naming-encounter-key`). Each complete-key comparison visits procedure identifier, kind discriminant, profile if reproducible, then digest. Kind uses one fixed scalar comparison. Each identifier, profile or digest leaf compares exact octet lengths first, and unequal lengths stop that leaf without inspecting payload; equal lengths compare corresponding octets from offset zero in full admitted 1,024-octet blocks and a final shorter block, with two reads and one scalar comparison per octet, and equal empty leaves have only their length comparison. The block containing the first unequal octet keeps its full charge; segment boundaries and pointer equality do not change the trace. Complete retained subjects use that same length-first byte trace after keys agree (`dec:composition:naming-key-equality`). Unequal keys return located `Nonconforming` with distinct encounter-key-mismatch reason, rendered as `OperationFailure::Nonconforming` whose `ConstraintFailure::contract` is `"encounter-key-mismatch"`, retaining both checks and yielding neither encounter nor `Distinct`. The gate returns `Equal` or `Distinct` for a false declaration, and `Equal` or a release-enabled panic for a true declaration. An operational failure retains both subjects with their caller and returns no merge token. Composition's consuming `finish` publishes `CompleteRetrieval::Unique(Option<NameMatched>)` only under true or `CompleteRetrieval::Matches(CompleteSet<NameMatched>)` only under false after source enumeration and every comparison finish. `NameMatched` wraps the compared `CheckedSubject` and its acquisition occurrence without body-admission meaning; stopped enumeration retains a separate result (`dec:composition:naming-result-shape`), (`sig:composition:mechanisms-results`).

```rust
// Declared in src/name/encounter.rs behind
// feature "naming"; callers write pn_document::Encounter and pn_document::compare_encounter.
pub enum Encounter { Equal, Distinct }
pub fn compare_encounter<'check, 'contract, 'account>(
    key: &ResolvedName<'_, '_>,
    first: &CheckedSubject<'check, 'contract, 'account>,
    next: &CheckedSubject<'check, 'contract, 'account>,
    lane: &Lane<'_>,
) -> Result<Encounter, OperationFailure>;
```

**Table (Ownership and terminal behavior)** · `tab:composition:declared-names-ownership` These transitions are requirements of the interface above. `NameCheck`, and `CheckedSubject` through it, retain their 128-byte result reservation as a `RetainedReservation` under the account lifetime until an explicit consuming `close`, as `FinishedReading` and `OwnedName` retain theirs (`tab:composition:naming-handoffs`), (`dec:composition:naming-action-boundaries`). Cleanup authority is prepaid before acquisition, and the result holds the actual reservation authority rather than a detached close token (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-retained-binding`).

|Handle|Success, refusal and close|
|------|--------------------------|
|`ResolvedNameType` and `ResolvedName`|Borrow immutable support, complete key and the carrier's digest bytes. Resolution failure leaves caller input owned; unknown support grants no flag or checked name.|
|`TypedReference`|Borrows input and prepared contract and holds its contract path; private construction needs all three. No acquisition or follow begins on decode.|
|`ReadingSession`|Retains input, hash state, progress and its closing lease. `More` grants no digest. Failure or ActionEnded permits only prepaid settlement through consuming `close`; no later advance or finish can publish. A failed `finish` returns `ReadingFinishFailure` with the session and cause.|
|`FinishedReading`|Retains the digest and handle in admitted reservations with their closing authority; the account outlives them. Its owning operation transfers the obligations to an explicit consuming close after borrowers end; dropping a reservation alone records an unsettled obligation.|
|`NameCheck` and `CheckedSubject`|Completed match or mismatch retains full subject, location and its result reservation until explicit consuming close. Only match becomes `CheckedSubject`, which carries that reservation; separate body and profile findings remain separate.|
|`compare_encounter`|Borrows both complete subjects. A stopped comparison leaves the new one unmerged. Equality permits deduplication; distinct false-flag bytes remain distinct; distinct true-flag bytes panic.|
|`OwnedName`|Owns its copied digest bytes, borrows the account for its retained reservations and borrows support until its explicit consuming close. A failed copy leaves the borrowed original valid and no completed owned name.|

## Boundary and construction · `sec:composition:declared-names-boundary`

**Procedure (Source ownership)** · `alg:composition:declared-names-files` `packages/document/src/name.rs` declares ungated `SubjectOrigin`, gated declaration and support items, and private gated `mod reading; mod carrier; mod encounter;` children. It re-exports public child items with `pub use` and `read_reference` with `pub(crate) use`; the crate root keeps `mod name;` private and re-exports its public items with their gates (`req:composition:declared-names-document-integration`). `packages/document/src/name/reading.rs` owns subject retention, reading state and completed checks; `packages/document/src/name/carrier.rs` owns standalone carrier and checked typed-reference interpretation; `packages/document/src/name/encounter.rs` owns direct-byte comparison and the always-on assertion. `name.rs` also owns the legacy `NameRecipe` and `NameCell` revision. Unit cases reside in the three children, `compile_fail` doctests on `name`, integration cases in `packages/document/tests/native/naming.rs` through the existing `native` target, and owner-local reader and encounter sites in `packages/document/src/test_support/naming.rs`. Independent algorithm vectors remain with `pn-hash`. `packages/cbor-serde/src/reference.rs` serializes byte strings without semantic name resolution; its fixed-width `Ref` is not a general procedure resolver (`dec:composition:naming-owners`), (`dec:composition:naming-migration`).

**Procedure (Resolution and reading)** · `alg:composition:declared-names-construction` Parse CBOR shape and preserve exact identifier, kind/profile and digest slices, then charge and resolve procedure, algorithm and required profile in that order. Validate width only after supported resolution. Select a fresh admitted hash session, holding close authority before opening it. Exact-byte reading traverses retained bytes in increasing logical offsets without parsing or reserialization, carrying a hash block across retained segments, and an empty subject initializes and finishes without an explicit empty write; its generated preimage is one logical feed across provider segments and adapter buffers. A checked projection traverses the native checked view with an explicit stack and emits the declaration's preimage into that feed. An external full or projected reading consumes the bound correspondence's exact supplied bytes without transport framing. Logical hash writes split at 1,024-octet offsets; a source-backed read uses consecutive 1,024-octet logical pages and the admitted finite attempt bound. Physical fragments, empty receives and cache presence create no extra charged action. Check returned digest length against the declaration before creating a completed reading, then compare it with the requested digest under the same account. Each name demand starts fresh hash state, including a demand with physically retained bytes or name. An interrupted read returns no completed digest or checked subject (`alg:composition:naming-exact-reading`), (`alg:composition:naming-structured-reading`), (`alg:composition:naming-check`), (`dec:composition:naming-action-boundaries`), (`dec:execution:account-logical-delivery`).

**Argument (Separate meanings)** · `arg:composition:declared-names-evidence` A matching name is evidence for one selected reading over one retained subject. It does not repair source bytes, prove the deterministic profile, validate the expected body, prove that a resolver enumerated all candidates or authenticate the source. A received exact-byte document may match even when a separate profile check fails; a structural reading requiring a checked view cannot claim success when that view is unavailable. Reproduction from a value requires its covering profile and explicit contract/type evidence and writes a new complete document before naming; it never replaces received bytes in a check. `pn-document` passes the resulting complete instance and evidence to the binding owner, which performs form and association checks separately (`dec:composition:naming-reproduction`), (`dec:composition:naming-bindings`), (`rule:graphql:separate-answer-findings`).

**Procedure (Encounter and result formation)** · `alg:composition:declared-names-encounter` The first matching candidate becomes a retained representative only after its complete check. For each later match, compare the explicit key with `first` and then `next`, each by procedure, kind, applicable profile and digest under the complete-key trace of (`sig:composition:declared-names-encounter`); the first unequal component stops before subject bytes, after its kind comparison, its leaf length comparison or the full block containing its first unequal octet. After equal keys, compare exact lengths and then complete original bytes from offset zero in full admitted 1,024-octet blocks and a final shorter block. The block containing the first unequal byte keeps its full charge, regardless of chunk boundaries. At the first proven difference, a true declaration executes an unconditional `assert!` with fixed text and the citation (`inv:representation:a-broken-uniqueness-claim-panics`) at the assertion site, with no further productive work or diagnostic allocation. Equal bytes deduplicate; false-flag different bytes remain separate members. A comparison stopped before equality or difference is established leaves the candidate unmerged and prevents completed retrieval. Even for true, a first match does not end enumeration (`dec:composition:naming-encounter-key`), (`dec:composition:naming-key-equality`), (`def:composition:naming-encounter-scope`), (`alg:composition:naming-encounter`), (`dec:composition:naming-result-shape`).

## Accounting and failure · `sec:composition:declared-names-accounting`

**Algorithm (Serial naming account)** · `alg:composition:declared-names-account-trace` A naming invocation admits support use and resolution, retained-subject binding, reading preparation, preimage production, hash finish, output-width check, optional expected-digest comparison, result retention and temporary settlement in that order. A returned refusal stops its dependent suffix. A second invocation repeats the full reading and hash trace; explicit prepared support or a checked subject pays its prepared-use entry, identity/support comparisons, checked slot access and exit before full use. A physical cache hit grants no shorter naming occurrence (`dec:composition:naming-action-boundaries`), (`dec:composition:naming-sealed-handoff`), (`dec:execution:account-logical-reuse`). Preparation validates procedure, algorithm and profile entries in declaration order, checking each against preceding entries; resolution searches those roles serially in that order. Each default search compares `i` with `n`, accesses and compares the candidate if present, advances `i` after inequality, and finishes with the length comparison on a miss. A hit at index `j` pays `j+1` length comparisons and accesses/equalities and `j` additions; a miss over `n` entries pays `n+1` length comparisons, `n` accesses/equalities and `n` additions. Each identifier equality compares exact length, stopping on unequal lengths, then octets in full admitted 1,024-octet blocks and a final shorter block, stopping after the block containing the first unequal octet with its full charge. A complete name key compares procedure, kind by one scalar comparison, applicable profile and digest serially, stopping at the first unequal component (`dec:composition:naming-logical-lookups`), (`dec:composition:naming-key-equality`), (`dec:execution:account-logical-lookup`).

**Argument (One admitted operation)** · `arg:composition:declared-names-accounting` The same account pays support and identifier checks, retained binding, reading preparation, traversal, logical preimage emission, admitted hash calls, digest and subject comparison, result growth and prescribed closing. Quote each primitive and logical backing before action; the hash adapter's admitted block formula covers its own interior reads once, while projection, copying and result storage remain separate. Logical writes split at 1,024-octet offsets across producer buffers; source bytes arrive in consecutive logical pages with one admitted 1,024-slot transfer buffer and a finite non-progress attempt setting. A source delivery site is identified by the reading occurrence, source role and logical page offset, a fallible sink site by the feed role and logical write offset, and finish by that session's finish role; synchronous retained-memory access introduces no site. Each site is charged one suspension before readiness is tested and, when a result is available without an intervening operational stop, one resumption before consuming it, regardless of immediate readiness or physical polls (`dec:composition:naming-action-boundaries`), (`dec:execution:account-logical-delivery`), (`dec:execution:account-logical-suspension`). Result handles reserve 128 logical resident bytes each; an owned digest reserves its declared octet length and copied identifier leaves their exact octet lengths, with no payload request for borrowed leaves (`dec:composition:naming-action-boundaries`). Exact widening counts represent totals; host `usize` is used only after backing a resident span. Bounded refusal latches, while explicit unbounded selection retains counting and returned host failure. The account's `admit`, `hold_close` and `fail` return borrowed `Stop`; naming returns owned `OperationFailure` by `Stop::snapshot`, except that `ReadingFinishFailure` keeps the borrowed `Stop` beside the session it retains, and a failed snapshot returns its own `HostResourceFailure` while the account retains the first cause (`sig:execution:account-capability-interface`), (`sig:execution:account-error-interface`), (`dec:execution:account-wide-failure-storage`).

**Table (Naming action bounds)** · `tab:composition:declared-names-action-bounds` Each naming action family uses the common finite form; an absent required formula or an unbounded attempt setting fails configuration before work (`tab:execution:account-finite-families`), (`dec:composition:naming-action-boundaries`).

|Action family|Bound and ending|
|-------------|----------------|
|Support search, key and subject comparison, retained traversal|Finite functions of ordered declaration entries and checked identifier, digest or complete-subject lengths; block work follows logical offsets. A stopped prefix retains its operands and no completed comparison.|
|Source page and sink/hash delivery|Finite checked page or write extent plus an admitted positive finite non-progress attempt parameter; new content consumes extent, while empty, Pending and zero acceptance consume that one cumulative parameter. Partial content remains owned at ActionEnded.|
|Hash state, digest workspace and supplier calls|Admitted finite function of checked input and declared workspace for library-owned atomic work, or finite incremental actions; supplied finite-cost code carries its supplier's warrant. Atomic calls reserve their full ordered workspace roster and closing before backing or call; an unqualified cost route is unavailable.|
|Retained result and cleanup|Finite function of admitted handle, digest and byte extents and prepaid closing quote. Ended actions permit only reserved settlement and retain failed release as an outstanding obligation.|

**Argument (Retained closing)** · `arg:composition:declared-names-closing` Reserve finite cleanup before retaining hash state, candidate backing, digest or comparison workspace. Temporary hash and preimage workspace settles after its serial session; returned candidate and digest reservations transfer with their owner and close through an explicit consuming operation after borrowers end. A retained reservation keeps its identity, logical capacity and closing quote across borrowed or owned transfer. Its prescribed close checkpoint follows the action that precedes the close in the closing owner's serial lane, or the join that transferred the obligation into the receiving continuation; for a retained result it is the requesting owner's final close sequence, which settles reservation occurrences in reverse acquisition order by the closing traversal of (`dec:documents:admission-resource-closing`). Physical drop, eviction or early release does not move that charge. Failed close retains the lease, capacity and separate closing cause, so final account outcome and total remain outstanding (`dec:composition:naming-streaming`), (`dec:composition:naming-retained-handoff`), (`dec:execution:account-closing-transitions`), (`dec:execution:account-owned-closing`). After exhaustion, cancellation, ActionEnded, returned host, source or storage failure or adapter violation, no semantic read, fetch or result publication follows; only prepaid finite settlement may proceed, without draining, flushing or probing. Content already fixed by a completed reading may be handed over with its scoped evidence, without a completion claim; the final outcome and total are stated once settlement ends (`cav:composition:naming-failure`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`). `Cancelled`, `Source` with `SourceFailure`, and `Storage` with `StorageFailure` are common account failure classes and payloads; a returned operational cause latches the first applicable cause. `Ambiguous` remains a document-selection refusal outside the account. The true-flag conflict assertion is a panic; understated admission and wrong supplier digest length are adapter violations; a known procedure without qualified cost evidence is unavailable (`dec:execution:account-started-failure`), (`dec:cbor:foundation-outcome-carriers`), (`sig:execution:account-error-interface`), (`dec:adapters:failure`).

## Trace and focused evidence · `sec:composition:declared-names-evidence`

**Table (Assertion trace)** · `tab:composition:declared-names-trace` A test names the actual assertion location when code lands; the guide fixes its predicate and controls, not a fictional current line number (`rule:practice:assertion-labels`), (`verif:composition:naming-uniqueness-controls`).

|Region|Ground and argument|Assertion and neighbouring control|
|------|-------------------|----------------------------------|
|Support and carrier|(`alg:composition:naming-dispatch`) requires support before width.|`carrier::resolve_name` rejects an unknown procedure with no flag even for 32-byte input; a supported wrong width is malformed.|
|Reading finish|(`dec:composition:naming-hash-account`) requires one declared width and completed input.|`reading::finish` checks supplier output length and completed cursor; valid width completes, wrong length is adapter violation, a stopped cursor has no digest.|
|Encounter|(`inv:representation:a-broken-uniqueness-claim-panics`) applies at the first proven different full byte.|`encounter::compare_encounter` uses unconditional `assert!` under true in debug and release; equal bytes pass and false differing bytes form two members.|
|Result completion|(`inv:execution:exhaustion-cannot-masquerade-as-completion`) forbids promotion of a partial comparison.|Candidate accumulator's consuming finish requires terminal source enumeration and all comparisons; a one-short allowance retains a stopped candidate outside the complete set.|

**Table (Path to case)** · `tab:composition:declared-names-cases` Literal vectors belong in the shared fixture provider's `pn_transport_test_fixtures::names::vectors()` under (`sec:testing:shared-interface`). The identifiers below fix this guide's fixture selections. That provider holds the outside test algorithm's three rows, and the BLAKE3 digests are the upstream rows that `packages/hash/tests/ordinary_vectors.rs` retains; the procedure and projection selections' independent expected preimages and digests require provider rows before code evidence can be claimed. Owner-local `test_support` follows (`def:testing:shared-events`) and (`def:testing:shared-inspection`), with one-based fault ordinals and setup failures distinct from product outcomes. The recorder is the codec's `pn_cbor_serde::test_support` in (`sig:execution:account-recorder-interface`): `events` returns an owned result or `SetupFailure`, and its storage is (`dec:testing:design-recorder-storage`). This guide's sites have owner `pn-document`, operations `name-reading` and `name-encounter`, and points `hash-session`, `digest-storage` and `byte-compare` (`rule:testing:independent-expectations`).

|Case and vector ID|Path and stimulus|Expected observation and limit|
|------------------|-----------------|------------------------------|
|`name.blake332.empty`, `name.blake332.one`, `name.blake332.2048`, `name.blake332.2049`|Exact-byte procedure reading through the admitted session over retained subjects of lengths 0, 1, 2048 and 2049, in whole and irregular chunks.|Digest equals the independently sourced upstream row that `packages/hash/tests/ordinary_vectors.rs` retains, carried with the same provenance rather than computed by the product; whole/partitioned, empty-write and fresh-state protocol cases stay in `pn-hash`. Hash vectors alone do not prove a procedure preimage.|
|`name.carrier.blob`, `name.carrier.repro`, `name.carrier.bare`|`carrier::parse_name` and typed-reference reader over literal CBOR and position contract; the same byte string without a checked position contract.|Three-item carrier and byte-string reference preserve exact bytes; blob and reproducible keys differ even for equal digests; a bare byte string stays bytes and yields no `TypedReference`; no resolver call.|
|`name.carrier.outside`, `name.reading.width`|Standalone and typed-reference round trip under the outside non-32-byte procedure; a supplier returning a wrong length.|Exact bytes survive the round trip; wrong length is `AdapterContractViolation` with no digest or check. The outside procedure uses the test algorithm `org.example.test.fnv1a64` with output length 8, whose digest is the present `fnv1a64/foobar` row of `pn_transport_test_fixtures::names::vectors()`; its wrong-length neighbour declares length 9 over the same calls (`def:adapters:hash-guide-test-algorithm`).|
|`name.identity.false`, `name.identity.true`|`require_identity` over resolved false-flag and true-flag names.|False returns `IdentityRefusal` holding the name, as contract nonconformance rather than hash mismatch; true yields `IdentityName`; no second flag.|
|`name.construct.private`|`compile_fail` doctests constructing `TypedReference`, `IdentityName` and `CheckedSubject` outside the crate.|Each fails to compile, so outside bytes reach these handles only through the checked reader and completed checks.|
|`name.support.prepare`|Borrow caller-owned procedure, admitted-algorithm and profile sequences, including an outside non-32-byte handle; vary invalid syntax, duplicate identifiers and inconsistent declarations in each role.|The public constructor accepts valid borrowing support without a hash session; each defective entry returns located `Nonconforming` with role and position, preserving caller ownership; a stopped account retains its own cause (`dec:composition:naming-support`), (`sig:adapters:custom-hash`).|
|`name.dispatch.unknown`, `name.dispatch.width`|Unknown procedure/algorithm/profile with familiar width; supported procedure with wrong width.|Unsupported carries no flag and no check; supported width refusal is malformed; no fabricated default profile.|
|`name.projection.selected`, `name.projection.omitted`|Checked projection of `82 01 00` and `82 01 01`, preimage `01`, independent expected digest.|Both match a false-flag name; omitted-byte change leaves reading equal while full subjects remain distinct.|
|`name.encounter.true`, `name.encounter.equal`, `name.encounter.false`|Actual candidate gate with the projected pair, separately declared identifiers per flag; equal copies with different chunking.|Distinct true-flag full bytes panic in debug and release; equal copies do not; false returns two direct-byte members and deduplicates repetition. A synthetic projection tests assertion enforcement, not production collision resistance.|
|`name.encounter.key-mismatch`|Compare the explicit key with first and then next, varying procedure, kind/profile and digest; place an octet mismatch in the first full block and beyond it, and include unequal and equal-empty leaves.|Located `Nonconforming` with encounter-key-mismatch reason; neither `Distinct` nor a completed encounter. The full differing block is charged, no subject cursor opens after mismatch, and both checks remain retained (`dec:composition:naming-encounter-key`), (`dec:composition:naming-key-equality`).|
|`name.reading.stop`, `name.encounter.stop`|One-short admission at emission and full-byte comparison; a source page also reaches its finite non-progress attempt bound with partial content; then use explicit prepaid closing, including a failed session finish.|No completed digest, checked subject or complete set; `ReadingFinishFailure` retains its session and cause, partial content remains owned, ActionEnded stays distinct from exhaustion, and an ended action does not drain or probe (`def:execution:account-action-ending`), (`sig:execution:account-retained-return-interface`).|
|`name.reading.host`|`AllocationPlan` fails the admitted digest-storage allocation of one reading at its owner-local site and ordinal.|`HostResourceFailure` stays distinct from exhaustion and mismatch; no digest or check is published, and the prepaid close settles once.|
|`name.subject.separate`|Exact received-byte match with independent failed deterministic-profile check and wrong body case.|Name finding remains scoped to bytes and flag; no body admission witness or repaired bytes.|
|`name.subject.two-procedures`, `name.reproduction.fresh`|Exact-byte and projection procedures over one retained subject; a deterministic emission named in the operation, then read back.|Two complete keys and digests leave the subject bytes unchanged; each pass starts fresh hash state, and equal digests replace neither direct-byte comparison nor the storage contract. The emission uses `write_deterministic` of (`sig:cbor:deterministic-codecs-operations`).|
|`name.account.reuse`, `name.account.transfer`|Repeat one naming demand with physical cache empty, warm, evicted, poisoned and contended; compare full first and second traces, then borrow and transfer a complete provider subject and explicitly close the retained result.|Equal logical questions have equal charges and completed totals across cache states; custody and transfer preserve one reservation identity, and a failed close leaves final accounting outstanding (`dec:composition:naming-action-boundaries`), (`dec:composition:naming-retained-handoff`), (`dec:execution:account-closing-transitions`).|

**Procedure (Verification selection)** · `alg:composition:declared-names-verification` The current verification entry remains the operative locator until its successor cutover. Under it, the affected `ci/check.sh` steps are `lint-hash-bare`, `lint-hash-backend`, `test-hash-options`, `lint-document-naming`, `lint-document-native`, `test-document-native`, `test-document-native-release`, `test-document-naming` and `test-document-naming-doc`, run from the repository root as that entry defines them; the shared support commands add the exact `pn-document` gate and release selections in (`tab:testing:shared-support-commands`) after their provider features land. Supplied BLAKE3 naming cases select both `naming` and `blake3` in gate and release, while outside-hasher cases can select `naming` without the supplied backend (`dec:composition:naming-blake3-feature`). The release control must actually select the module containing the unconditional assertion; the current native release battery enables `hash-protocol`, not `naming`, so the document owner requests the corresponding `naming` selection in the shared entry before claiming release evidence. Run the independent test hasher with a non-32-byte declared output and wrong-length control through the admitted adapter; retain the ordinary BLAKE3 vector oracle. A mocked source proves only the supplied condition. Backend counter, carry, allocation and cleanup qualification, and real retained-source access remain separate evidence gates (`verif:composition:naming-entry`), (`verif:composition:naming-algorithm-vectors`), (`open:composition:naming-qualification`).

## Integration requests · `sec:composition:declared-names-integration`

**Requirement (Document package integrator)** · `req:composition:declared-names-document-integration` `packages/document/src/lib.rs` keeps `mod name;` private and re-exports `SubjectOrigin` without a gate. Under `#[cfg(feature = "naming")]` it re-exports `NameKind`, `NameType`, `InputForm`, `Procedure`, `ProcedureVector`, `Support`, `ResolvedNameType`, `resolve_type`, `EncodedName`, `ResolvedName`, `TypedReference`, `IdentityName`, `IdentityRefusal`, `OwnedName`, `parse_name`, `resolve_name`, `require_identity`, `RetainedSubject`, `OwnedRetainedSubject`, `RetainedSubjectTransferFailure`, `ReadingInput`, `ReadingSession`, `ReadingAdvance`, `FinishedReading`, `ReadingFinishFailure`, `prepare`, `CheckResult`, `NameCheck`, `CheckedSubject`, `check_name`, `name_subject`, `Encounter` and `compare_encounter`. These are crate-root caller paths; `Name<R>` does not imply a complete declared type. `packages/document/Cargo.toml` keeps `hash-protocol = ["dep:pn-hash"]` and `naming = ["hash-protocol"]`; its non-default `blake3 = ["hash-protocol", "pn-hash/blake3"]` forwarding belongs to the hash adapter. Supplied BLAKE3 naming selects both `naming` and `blake3`; `hash-protocol` alone remains backend-independent (`dec:composition:naming-blake3-feature`), (`impl:adapters:production`), (`req:composition:hash-guide-document`). The shared `packages/document/src/test_support/mod.rs` declares `#[cfg(feature = "naming")] pub mod naming;`, and `packages/document/tests/native.rs` declares `#[cfg(feature = "naming")] mod naming;` for the owning leaves (`alg:composition:declared-names-files`). Document call adapters outside `name.rs` preserve their fixed 32-byte semantics until they explicitly use the new route; `name.rs` owns its legacy `NameRecipe` and `NameCell` revision. The export joins follow (`sec:composition:declared-names-interface`) without a duplicate account or hasher (`dec:composition:naming-migration`), (`impl:composition:naming-procedure-change`).

**Requirement (Codec package integrator)** · `req:composition:declared-names-codec-integration` `packages/cbor-serde/src/reference.rs` and its Serde glue retain byte-string carriage without semantic selection of a fixed reference procedure on the general checked-reference path. A separately identified legacy fixed-width route serves only existing callers that require it; the `pn-document` checked position contract supplies procedure and kind. Codec tests show bare bytes remain bytes and the checked document reader attaches the contract. The exact Rust call-site substitution joins the native and admission guide sections (`dec:composition:naming-carriers`), (`dec:composition:naming-migration`), (`dec:composition:foundation-reference-type-provider`).

**Open Question (Document account receiver join)** · `open:composition:declared-names-document-account-join` Document admission calls naming with the lane it holds under (`dec:execution:account-shared-borrow`): struct naming, contract operations and runtime preparation lend that lane to naming's support, resolution, reading and check ports, and naming selects no account of its own (`sig:documents:admission-name-trait`), (`sig:documents:admission-contract-operations`), (`sig:documents:admission-runtime`). Unresolved: the concrete document-admission signatures that pass that lane, where the design's interfaces still name a `context`. Settles with (`open:documents:admission-runtime-integration`).

**Requirement (Hash and adapter owners)** · `req:composition:declared-names-hash-integration` `pn-hash` owns the `ByteAlgorithm`/`ByteHashState` contract, ordinary BLAKE3 adapter and independent vectors without account or document imports. The `pn-document` adapter owns admitted hash-session start/write/finish/close, output-length checks, the immutable erased admitted-algorithm handle with its public fallible borrowing constructor (`sig:adapters:custom-hash`) and a non-32-byte outside implementation at its test boundary. Naming support borrows that handle for each selected algorithm and starts a session through it, without a competing erased bridge (`dec:adapters:hash-entry`). The adapter owns `pn-document` `blake3` feature forwarding (`dec:composition:naming-blake3-feature`), (`impl:adapters:production`). The root dependencies select source/backend and features; `pn-hash` has no dependency on `pn-document` (`sig:composition:naming-byte-protocol`), (`dec:adapters:hash-wrapper`), (`dec:composition:naming-hash-account`).

**Requirement (Testing and entry owners)** · `req:composition:declared-names-testing-integration` The shared fixture owner adds immutable `names::vectors()` rows for the IDs and literal bytes selected in (`tab:composition:declared-names-cases`), with procedure identifier, profile/contract, independent preimage and expected digest/flag fields represented by its accepted vector shape. The document test-support owner adds named reader and encounter sites through its owner-local `test_support` vocabulary. The verification-entry owner adds `naming` to the actual release selection that runs the assertion controls, keeps gate and release as distinct commands, and records the selected argv and result against the code tree. The guide/status integrator adds this document to the Markdown battery, records its guide and later code commitments separately, and carries the deferred entries of (`cav:composition:declared-names-backlog`) into the completion record (`sec:testing:shared-interface`), (`verif:composition:naming-entry`), (`rule:practice:completion-record`).

**Requirement (Composition and binding owners)** · `req:composition:declared-names-consumer-integration` Binding, sealed-document, candidate and retrieval facilities join `CompleteInstance`, `BoundSubject`, cache, `NameMatched`, `CandidateAccumulator`, `CompleteSet` and `StoppedRetrieval` to the checked-subject and encounter handoff. The constructor borrows a complete instance, sealed publication or complete candidate with origin and checked evidence; owned transfer carries its reservation and close obligation, and `NameMatched` preserves the checked subject and acquisition occurrence (`dec:composition:naming-retained-handoff`), (`dec:composition:sealed-access-naming-backing`), (`dec:composition:naming-result-shape`). A candidate stopped before direct-byte comparison may retain its name finding but does not enter a matched set as if compared. `Following::advance` and `supply` keep one-use ticket and source completion separate from naming; naming adds no fetch. Unresolved: the concrete consuming lifetimes, cache bindings and transfer signatures across these facilities. Settles with (`open:composition:naming-integration`).

## Compatibility, open conditions and examination · `sec:composition:declared-names-close`

**Argument (Compatibility)** · `arg:composition:declared-names-compatibility` Role-typed 32-byte words and codec reference adapters do not stand for a complete procedure identifier, kind/profile, flag and arbitrary fixed output width. The declared route distinguishes carrier parsing, unsupported and malformed support, false-flag match sets, release-enabled panic for encountered conflicting true-flag bytes, and account charges (`dec:composition:naming-migration`), (`dec:composition:naming-result-shape`). Library-owned identity positions use their declared exact-byte BLAKE3 meaning. Before stable, every edition the library assigns is zero, and an edition-0 form changes without a new edition (`inv:compatibility:each-library-identifier-keeps-one-meaning`). From the stable release, changing a procedure at such a position takes a new form edition, and changing a library procedure's reading, framing, hash, width or flag takes a new identifier (`dec:transport:stable-identities`), (`dec:composition:naming-library-positions`), (`def:composition:naming-procedure`).

**Open Question (Provider joins)** · `open:composition:declared-names-providers` The prepared contract supplies the complete `NameType` and authoritative position through `declared_name_type`; naming support resolves that key and its flag (`dec:composition:foundation-reference-type-provider`). The sealed-publication provider supplies complete immutable frozen segments, exact length, origin and checked form/contract evidence through its retained-input view with owner and closing lease (`dec:composition:sealed-access-naming-backing`). An outside algorithm enters support as the admitted borrowing handle from the public constructor in `pn_document::adapters::hashing`, which the hash-admission guide renders; support preparation borrows that handle in its algorithm sequence (`sig:adapters:custom-hash`), (`dec:composition:naming-support`). The provider parameter types and lifetime join are recorded by (`sig:composition:declared-names-subject-constructors`).

**Open Question (Backend and retained access)** · `open:composition:declared-names-evidence` The selected BLAKE3 backend, each offered procedure reading, allocation and cleanup, and non-32-byte outside adapter path require qualification before their routes are offered (`open:composition:naming-qualification`). The stable complete-byte handoff is fixed by (`dec:composition:sealed-access-naming-backing`); its concrete borrowed and owned lifetime evidence remains with (`open:composition:naming-integration`). The consuming lifetime and cache join is recorded by (`req:composition:declared-names-consumer-integration`). The completed-result element is fixed by (`dec:composition:naming-result-shape`). Missing qualification leaves only the affected route unavailable and introduces no private size limit (`open:composition:naming-qualification`).

**Caveat (Further evidence)** · `cav:composition:declared-names-backlog` Two deferred `pn-document` naming tests lie outside the focused floor, which requires each distinct path and boundary once rather than partition or volume enumeration. First, randomized chunk partitions of both compared subjects in `compare_encounter` and of exact-byte reading input, at risk under (`inv:representation:a-broken-uniqueness-claim-panics`): a partition-sensitive comparison could report a false difference and panic under a true flag, or miss deduplication under false. Present evidence is the equal-copy case with different chunking and the `pn-hash` partition vectors, which cover chosen boundaries, not every partition; the trigger is a new retained-source or chunk cursor implementation or any partition-related failure, and the name owner adds the property test. Second, sustained retention of many candidates under one key, at risk under (`dec:composition:naming-streaming`): backing or close holds could grow beyond the admitted charges. Present evidence is the one-short stop and prepaid-close cases on single comparisons; the trigger is a retrieval workload with large candidate sets, and the composition and retrieval owners measure it. The required assertion, vector, stop and close controls above are not deferred (`def:testing:deferred-test`), (`rule:testing:focused-floor`).

**Procedure (Examination)** · `alg:composition:declared-names-examination` Examine this guide independently against the Names design, accepted provider sections, full wire aliases, ownership table and selected evidence under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). A later code review examines the actual assertion in both debug and release, literal procedure vectors, adapter qualification and account/retention transitions on its code commit. The whole-tree result joins the affected packages and the operative verification entry; a passing guide is not implementation evidence (`def:practice:document-stages`), (`rule:practice:development-order`).
