# Declared names, readings and encounters · `guide:composition:declared-names`

**Abstract (Buildable naming boundary)** · `abst:composition:declared-names` This guide specifies the `pn-document` procedure, carrier, reading and encounter change designed in (`spec:composition:naming-design`) at source commit `eb441d267b2d21c3c3714518b5a44a129341c499`. It specifies code to be delivered, not behavior already present in that tree; implementation status belongs to (`tab:transport:implementation-gaps`) by code commit. `pn-hash` owns its independent byte protocol, `pn-cbor-serde` owns native bytes and values, and `pn-document` owns the meaning of a declared name. The boundary does not fetch a subject, decide GraphQL policy or confer authenticity (`dec:composition:naming-owners`), (`rule:practice:development-order`).

## Interface contract · `sec:composition:declared-names-interface`

**Decision (Contract status and consumers)** · `dec:composition:declared-names-contract-status` Every declaration in this section is frozen at acceptance unless its text marks it unresolved. The frozen declarations render contracts the Names design fixes, namely the type key in (`def:composition:naming-type-key`), the procedure in (`def:composition:naming-procedure`), support in (`dec:composition:naming-support`), the carriers in (`sig:composition:naming-carriers`), the reading in (`sig:composition:naming-reading`), the check in (`sig:composition:naming-check`), the encounter in (`alg:composition:naming-encounter`) with its refusal of unequal keys in (`dec:composition:naming-encounter-key`), and the completed result's `NameMatched` wrapper in (`dec:composition:naming-result-shape`), or the field storage, private constructors, lifetimes, module paths and account arguments that the design leaves to this guide (`dec:transport:component-guide-boundary`). Account joins are frozen by the Accounting design's concrete interface (`sec:execution:account-concrete-interface`), (`sig:execution:account-capability-interface`), (`sig:execution:account-error-interface`). No declaration is proposed. Each open join is written as "Unresolved:" and what is open, then "Settles with" and the citation of each label that settles it; the frozen text around it binds as written and only the named spelling waits for that label. A partial freeze of a signature whose parameter types are unresolved covers its name, parameter roles and order, and result class. Every public type implements `Debug` (`dec:execution:account-public-traits`), and the crate warns on missing `Debug` implementations under a workspace that denies warnings. The `pn-document` binding, typed-document and composition facilities consume the resolved type, checked subject and encounter gate; `pn-envelope` and GraphQL routes consume checked references and candidate findings through `pn-document` (`tab:composition:naming-handoffs`), (`rule:practice:development-order`).

**Signature (Consumed selection and byte protocol)** · `sig:composition:declared-names-consumed` The account items are imported at `pn_cbor_serde::account`, gated on `any(serde, value)`, with `Count` at `pn_cbor_serde::account::Count` (`listing:execution:account-capability-types`), (`listing:execution:account-error-types`), (`sig:execution:account-count-interface`). Every productive account receiver is `&Context`; exclusive access belongs to a mutable cursor, sink or capability (`dec:execution:account-shared-borrow`). `pn_hash::{ByteAlgorithm, ByteHashState}` are at the `pn_hash` crate root with no feature gate (`sig:composition:hash-guide-byte-algorithm`), transcribed from (`listing:composition:naming-byte-protocol`); the current `Hasher`'s 32-byte result does not bound them. `CodecTyping` is at `pn_cbor_serde::profile::typing`. `ReadView<'input>` and `ValueView<'view>` are imported at `pn_cbor_serde::value::native` (`sig:cbor:native-guide-handles`). The selected-root provider declares `PreparedContract<'description>`, opaque cloneable `ContractPath` without a lifetime, and `CheckedView<'bytes, 'contract>` in its crate-private `evaluation::root` module and re-exports them from public `pn_document::evaluation`; this guide imports them at `crate::evaluation` (`listing:cbor:selected-root-guide-root`), (`sig:cbor:selected-root-guide-check`). A build uses these names only through their providers, without a copied local account, hash trait or codec view (`dec:composition:naming-hash-account`), (`dec:composition:naming-migration`).

```rust
// Frozen imports at their provider paths.
use pn_cbor_serde::account::{ClosingLease, Context, Count, OperationFailure, PrimitiveCost, Stop};
use pn_cbor_serde::profile::typing::CodecTyping;
use pn_cbor_serde::value::native::{ReadView, ValueView};
use crate::evaluation::{CheckedView, ContractPath, PreparedContract}; // public at pn_document::evaluation
use crate::adapters::hashing::AdmittedHashAlgorithm; // crate-local

// Frozen: pn_hash crate root, no feature gate.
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

**Signature (Declaration and support)** · `sig:composition:declared-names-declarations` The following surface, declared in `name.rs` behind feature `naming` and re-exported at the crate root behind the same feature, renders the type key, procedure and support contracts. `Procedure` is immutable after admission; its identifier binds one reading, input form, parameter set, algorithm identifier, width, vectors and flag. `Support` borrows a caller's immutable entries, the profiles they admit and the immutable erased admitted-algorithm handles supplied by `pn_document::adapters::hashing` for an operation. Each handle retains its algorithm identity, declared length and cost admission and starts its own accounted session; the naming layer builds no second dynamic hash bridge (`dec:adapters:hash-entry`). A resolved kind borrows its profile identifier from support, never from encoded input, so it has one support lifetime. The private implementation handle prevents an outside caller from installing a different backend after resolution. `resolve_type` charges lookup and returns a borrowed `ResolvedNameType`; it neither hashes nor produces a flag on unsupported support. The handle is the crate-local `AdmittedHashAlgorithm<'entry>` of (`sig:adapters:hash-guide-erased`), which `ResolvedNameType::implementation` borrows from support under the support lifetime. Unresolved: the public route by which a caller outside `pn-document` places an admitted algorithm handle in naming support. Settles with (`dec:adapters:hash-entry`) and (`sig:adapters:custom-hash`). The fields and construction of `Support` are a partial freeze over that route (`def:composition:naming-procedure`), (`def:composition:naming-type-key`), (`dec:composition:naming-support`).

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
// Support fields and construction: unresolved at the public route for a caller's
// admitted algorithm; the resolved type borrows the crate-local handle from support.
pub struct Support<'support> { entries: &'support [Procedure<'support>] }
pub struct ResolvedNameType<'support> {
    declaration: &'support Procedure<'support>,
    kind: NameKind<'support>,
    implementation: &'support AdmittedHashAlgorithm<'support>,
}
pub fn resolve_type<'support>(
    name_type: NameType<'_>, support: &'support Support<'support>, account: &Context,
) -> Result<ResolvedNameType<'support>, OperationFailure>;
```

**Argument (Declaration authority)** · `arg:composition:declared-names-declaration-authority` Admission compares identifier syntax, immutable declaration fields, algorithm identifier, declared width and selected implementation evidence before returning a resolved type. A fixed conflicting executable declaration follows the compiled-definition discipline; externally supplied conflicting declarations fail admission without first-wins behavior. The result's single flag comes from the declaration, never an encoded value or method argument. `io.github.siedelweber.pntransport.blake332` denotes the supplied exact-byte procedure using ordinary unkeyed BLAKE3's first 32 bytes and claims uniqueness. The algorithm with the same spelling occupies a separate lookup role. An outside procedure may use another fixed length, including the independent test implementation's non-32-byte output (`rule:composition:wire-name-type-declarations`), (`def:composition:naming-algorithm`), (`dec:composition:naming-support`).

**Signature (Wire carriers and resolution)** · `sig:composition:declared-names-carriers` The following carriers render (`sig:composition:naming-carriers`) with its lifetime lists. `parse_name` performs structural parsing only; `resolve_name` resolves support before checking width; `read_reference` is callable only by the checked document reader and therefore `pub(crate)`. A public byte string cannot construct `TypedReference`. `IdentityName` has a private constructor through `require_identity`, which rejects a known false flag as contract nonconformance. `ResolvedName` holds the resolved type and width-checked digest, and `TypedReference` additionally holds the prepared contract and path; `TypedReference::name` lends that resolved name, so a checked reference and a standalone name reach the same `check_name`. The input owner, not the resolved name, retains the original carrier bytes (`tab:composition:naming-handoffs`). `OwnedName` copies the digest only through the account into admitted storage and carries the closing lease that releases it, as the design requires of owned forms. Gap: no provider declares the declared name type at a contract position, which `read_reference` needs to resolve a bare digest. Unresolved: whether the prepared contract returns the declared type key at a position, or naming holds the map from position to name type. Settles with (`def:composition:foundation-complete-names`) and (`impl:composition:foundation-binding-reuse`). `read_reference` stays a partial freeze until the prepared contract or naming provides it. No carrier alone implies a completed reading (`dec:composition:naming-carriers`), (`alg:composition:naming-dispatch`), (`rule:composition:honour-the-uniqueness-flag`).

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
    digest: Vec<u8>, // admitted allocation released through `close`
    close: ClosingLease<'account>,
}
impl<'input, 'support> ResolvedName<'input, 'support> {
    pub fn to_owned_name<'account>(&self, account: &'account Context)
        -> Result<OwnedName<'account, 'support>, OperationFailure>;
}
impl<'account, 'support> OwnedName<'account, 'support> {
    pub fn name(&self) -> ResolvedName<'_, 'support>;
}
pub fn parse_name<'input>(input: &'input [u8], account: &Context)
    -> Result<EncodedName<'input>, OperationFailure>;
pub fn resolve_name<'input, 'support>(
    encoded: EncodedName<'input>, support: &'support Support<'support>, account: &Context,
) -> Result<ResolvedName<'input, 'support>, OperationFailure>;
pub(crate) fn read_reference<'input, 'contract, 'support>(
    digest: &'input [u8], contract: &'contract PreparedContract<'contract>,
    path: ContractPath, support: &'support Support<'support>, account: &Context,
) -> Result<TypedReference<'input, 'contract, 'support>, OperationFailure>;
pub fn require_identity<'input, 'support>(
    name: ResolvedName<'input, 'support>,
) -> Result<IdentityName<'input, 'support>, IdentityRefusal<'input, 'support>>;
pub struct IdentityRefusal<'input, 'support> { pub name: ResolvedName<'input, 'support> }
```

**Argument (Wire distinction)** · `arg:composition:declared-names-wire` Standalone names encode the three-item CBOR array `[procedure, kind, digest]`; blob kind is `0`, reproducible kind is `[1, profile]`. A concrete typed reference encodes only the digest byte string, with procedure, kind/profile and expected document kind in the checked position contract. A raw byte string has no reference meaning. Library identity positions use their fixed exact-byte BLAKE3 type, and the explicit blob/reproducible branch remains part of the containing form. Structural parser errors are `Malformed`; unknown procedure, algorithm or required profile is `Unsupported` with no flag; only a resolved supported declaration can reject a wrong digest width as `Malformed`. An admitted procedure lacking cost evidence is `EvidenceUnavailable`, and a supplier returning an invalid length is `AdapterContractViolation` (`listing:transport:wire-name-cddl`), (`listing:transport:wire-library-reference-cddl`), (`rule:composition:wire-name-dispatch-and-checking`).

**Signature (Retained reading and checks)** · `sig:composition:declared-names-reading` The following reading and check render (`sig:composition:naming-reading`) and (`sig:composition:naming-check`), with the design's `ReadingInput<'input, 'contract>`. `RetainedSubject` owns or borrows immutable full bytes and their origin; a checked-document variant retains the checked view rather than copying only its digest. `ReadingInput` borrows that complete subject and the resolved type. Every retained handle here is an immutable borrow, which lets the subject borrow, the subject's input and the support borrow shorten to one `'input`, so the design's two parameters suffice without further lifetimes while the borrowed provider types are covariant in their lifetimes. `PreparedContract<'description>` is covariant in `'description`; `CheckedView<'bytes, 'contract>` and `CheckedChildren<'bytes, 'contract>` are covariant in `'contract`, so those contract borrows may shorten to the common use lifetime (`sig:cbor:selected-root-guide-variance`). Native `ValueView<'view>` and `Children<'view>` are covariant in their input lifetime (`sig:cbor:native-guide-handles`), and `'bytes` reaches `CheckedView` and `CheckedChildren` only through them (`sig:cbor:selected-root-guide-variance`), so the checked view's input lifetime shortens as well. `prepare` admits the adapter state and holds its close before entry; `advance` reports a continuation without a digest; consuming `finish` returns a completed digest only after the selected reading and hash finish. The session and the finished reading keep the closing lease of their admitted storage, and with it the account that outlives them (`sig:execution:account-capability-interface`). `check_name` compares a finished digest with the resolved expected name and returns `NameCheck` with its result, flag, subject and name type. `name_subject` has no expected digest and produces the complete name for the same retained subject; `FinishedReading::digest` lends its completed digest. `NameCheck::matched` is the only constructor of `CheckedSubject`; mismatch retains the subject for separate findings but cannot enter an encounter. `SubjectOrigin` is declared here once for `pn-document`, in `name.rs` outside the `naming` gate, because it holds a borrowed binding and a `Count` and needs nothing `naming` selects, while constraint checking compiles without `naming`. The crate reaches it as `crate::name::SubjectOrigin` and callers as the ungated re-export `pn_document::SubjectOrigin`; the descriptor constraint boundary imports it by that path for association operands (`def:constraints:descriptor-truth-and-locations`). Unresolved: the retained complete bytes behind `CompleteBytes`, their covariance in `'input` and stable access through a whole reading and later encounter. Settles with (`open:composition:strong-sealed-access-design`) and (`open:composition:sealed-access-shared-account`). `RetainedSubject` constructors and `prepare` are partial freezes over these joins (`tab:composition:naming-handoffs`).

```rust
// Frozen: SubjectOrigin is declared in src/name.rs with no feature gate; the crate
// writes crate::name::SubjectOrigin and callers write pn_document::SubjectOrigin.
pub struct SubjectOrigin<'input> { pub binding: &'input str, pub ordinal: Count }
// Frozen: declared in src/name/reading.rs behind feature "naming"; callers write
// pn_document::RetainedSubject, pn_document::check_name and so on.
// CompleteBytes: unresolved retained-input join.
pub struct RetainedSubject<'input, 'contract> {
    bytes: CompleteBytes<'input>,
    checked: Option<CheckedView<'input, 'contract>>,
    origin: SubjectOrigin<'input>,
}
pub struct ReadingInput<'input, 'contract> {
    pub subject: &'input RetainedSubject<'input, 'contract>,
    pub name_type: &'input ResolvedNameType<'input>,
}
pub struct ReadingSession<'input, 'contract, 'account> { state: ReadingState<'input, 'contract, 'account> }
pub enum ReadingAdvance { More, Ready }
pub struct FinishedReading<'input, 'contract, 'account> {
    pub subject: &'input RetainedSubject<'input, 'contract>,
    pub name_type: &'input ResolvedNameType<'input>,
    digest: Vec<u8>, // admitted allocation released through `close`
    close: ClosingLease<'account>,
}
impl<'input, 'contract, 'account> FinishedReading<'input, 'contract, 'account> {
    pub fn digest(&self) -> &[u8];
}
pub fn prepare<'input, 'contract, 'account>(
    input: ReadingInput<'input, 'contract>, account: &'account Context,
) -> Result<ReadingSession<'input, 'contract, 'account>, OperationFailure>;
impl<'input, 'contract, 'account> ReadingSession<'input, 'contract, 'account> {
    pub fn advance(&mut self, account: &'account Context) -> Result<ReadingAdvance, OperationFailure>;
    pub fn finish(self, account: &'account Context)
        -> Result<FinishedReading<'input, 'contract, 'account>, OperationFailure>;
}
pub enum CheckResult { Match, HashMismatch }
pub struct NameCheck<'check, 'contract> {
    result: CheckResult,
    claims_uniqueness: bool,
    subject: &'check RetainedSubject<'check, 'contract>,
    name_type: &'check ResolvedNameType<'check>,
    expected: &'check [u8], // the expected digest of the complete key
}
pub struct CheckedSubject<'check, 'contract> { check: NameCheck<'check, 'contract> }
pub fn check_name<'check, 'contract>(
    expected: &'check ResolvedName<'check, 'check>,
    subject: &'check RetainedSubject<'check, 'contract>,
    account: &Context,
) -> Result<NameCheck<'check, 'contract>, OperationFailure>;
pub fn name_subject<'input, 'contract, 'account>(
    name_type: &'input ResolvedNameType<'input>,
    subject: &'input RetainedSubject<'input, 'contract>,
    account: &'account Context,
) -> Result<FinishedReading<'input, 'contract, 'account>, OperationFailure>;
impl<'check, 'contract> NameCheck<'check, 'contract> {
    pub fn result(&self) -> CheckResult;
    pub fn claims_uniqueness(&self) -> bool;
    pub fn matched(self) -> Result<CheckedSubject<'check, 'contract>, Self>;
}
```

**Signature (Encounter gate)** · `sig:composition:declared-names-encounter` This gate renders (`alg:composition:naming-encounter`): it first compares the complete keys of `key`, `first` and `next` under the account. Unequal keys return located `Nonconforming` with a distinct encounter-key-mismatch reason, rendered as `OperationFailure::Nonconforming` whose `ConstraintFailure::contract` is `"encounter-key-mismatch"`, before any byte comparison, retaining both checks and yielding neither an encounter nor `Distinct` (`dec:composition:naming-encounter-key`). Equal keys permit comparison of complete retained bytes. The gate returns `Equal` or `Distinct` for a false declaration, and `Equal` or a release-enabled panic for a true declaration. An operational failure retains both subjects with their caller; the gate returns no merge token. Composition's consuming `finish` publishes `CompleteRetrieval::Unique(Option<NameMatched>)` only under true or `CompleteRetrieval::Matches(CompleteSet<NameMatched>)` only under false after source enumeration and every comparison finish. `NameMatched` wraps the compared `CheckedSubject` and its acquisition occurrence without body-admission meaning; stopped enumeration retains a separate result (`dec:composition:naming-result-shape`), (`sig:composition:mechanisms-results`).

```rust
// Declared in src/name/encounter.rs behind
// feature "naming"; callers write pn_document::Encounter and pn_document::compare_encounter.
pub enum Encounter { Equal, Distinct }
pub fn compare_encounter<'check, 'contract>(
    key: &ResolvedName<'_, '_>,
    first: &CheckedSubject<'check, 'contract>,
    next: &CheckedSubject<'check, 'contract>,
    account: &Context,
) -> Result<Encounter, OperationFailure>;
```

**Table (Ownership and terminal behavior)** · `tab:composition:declared-names-ownership` These transitions are requirements of the interface above, not evidence that the source tree already implements them (`tab:composition:naming-handoffs`), (`dec:execution:account-cleanup-reservation`).

|Handle|Success, refusal and close|
|------|--------------------------|
|`ResolvedNameType` and `ResolvedName`|Borrow immutable support, complete key and the carrier's digest bytes. Resolution failure leaves caller input owned; unknown support grants no flag or checked name.|
|`TypedReference`|Borrows input and prepared contract and holds its contract path; private construction needs all three. No acquisition or follow begins on decode.|
|`ReadingSession`|Retains input, hash state, progress and its closing lease. `More` grants no digest. Failure or drop closes state with reserved authority; no later advance or finish can publish.|
|`FinishedReading`|Retains the digest in admitted storage with its closing lease; the account outlives it, and dropping it settles the release through the lease.|
|`NameCheck` and `CheckedSubject`|Completed match or mismatch retains full subject and location. Only match becomes `CheckedSubject`; separate body and profile findings remain separate.|
|`compare_encounter`|Borrows both complete subjects. A stopped comparison leaves the new one unmerged. Equality permits deduplication; distinct false-flag bytes remain distinct; distinct true-flag bytes panic.|
|`OwnedName`|Copies the digest through the account and carries its closing lease beside the support borrow. A failed copy leaves the borrowed original valid and no completed owned name.|

## Boundary and construction · `sec:composition:declared-names-boundary`

**Procedure (Exclusive source work)** · `alg:composition:declared-names-files` Extend `packages/document/src/name.rs` as the re-export and compatibility join. It declares `SubjectOrigin` itself with no feature gate and the declaration and support items behind `naming`, declares `mod reading; mod carrier; mod encounter;` privately behind `naming`, and re-exports their public items with `pub use` and `read_reference` with `pub(crate) use`, so the crate names each item as `crate::name::Item`; the crate root keeps `mod name;` private and re-exports the public items, each with its own gate, as it does today (`req:composition:declared-names-document-integration`). Add `packages/document/src/name/reading.rs` for subject retention, reading state and completed checks; `packages/document/src/name/carrier.rs` for exact standalone carrier and checked typed-reference interpretation; `packages/document/src/name/encounter.rs` for direct-byte comparison and the always-on assertion. The source-observation change, built before this one, makes its instrumentation edit to `name.rs` in that change, applied by the package integration writer. This change makes its own edits there, the child module declarations, the re-exports and the legacy `NameRecipe` and `NameCell` revision, in this change, applied the same way, and writes the three child files it introduces; a later change's edit to `name.rs` or a child file follows in that later change, applied by the package integration writer. Put unit cases in `#[cfg(test)]` modules of the three child files, `compile_fail` doctests on the `name` module, integration cases in the new `packages/document/tests/native/naming.rs` declared from the existing `native` target, and owner-local reader and encounter sites in `packages/document/src/test_support/naming.rs`; the shared declarations of the last two belong to the package integration writer (`req:composition:declared-names-document-integration`). Keep independent algorithm vectors in `pn-hash` with their protocol owner. `packages/cbor-serde/src/reference.rs` continues to serialize byte strings but stops owning semantic name resolution through its shared source owner. Do not copy its fixed-width `Ref` as a general procedure resolver (`dec:composition:naming-owners`), (`dec:composition:naming-migration`).

**Procedure (Resolution and reading)** · `alg:composition:declared-names-construction` Parse CBOR shape, preserve exact identifier, kind/profile and digest slices, then charge and resolve the procedure, algorithm and required profile. Validate width only after supported resolution. Select a fresh admitted hash session, holding close authority before opening it. For exact-byte reading, advance through retained chunks without parsing or reserialization; for a checked projection, traverse the native checked view with an explicit stack and emit the declaration's preimage into the hash sink. For external full or projected preimages, consume the bound correspondence's exact supplied bytes without transport framing. Check the returned digest length against the declaration before creating a completed reading; compare it with the requested digest under the same account. Each name demand starts fresh hash state, including one after a cache miss. An interrupted read returns no completed digest or checked subject (`alg:composition:naming-exact-reading`), (`alg:composition:naming-structured-reading`), (`alg:composition:naming-check`).

**Argument (Separate meanings)** · `arg:composition:declared-names-evidence` A matching name is evidence for one selected reading over one retained subject. It does not repair source bytes, prove the deterministic profile, validate the expected body, prove that a resolver enumerated all candidates or authenticate the source. A received exact-byte document may match even when a separate profile check fails; a structural reading requiring a checked view cannot claim success when that view is unavailable. Reproduction from a value requires its covering profile and explicit contract/type evidence and writes a new complete document before naming; it never replaces received bytes in a check. `pn-document` passes the resulting complete instance and evidence to the binding owner, which performs form and association checks separately (`dec:composition:naming-reproduction`), (`dec:composition:naming-bindings`), (`rule:graphql:separate-answer-findings`).

**Procedure (Encounter and result formation)** · `alg:composition:declared-names-encounter` The first matching candidate becomes a retained representative only after its complete check. For every later match under the same complete procedure, kind/profile and digest key, compare available lengths and then chunk ranges of the complete original bytes under admitted cursors. At the first proven difference, a true declaration executes an unconditional `assert!` with fixed text and the citation (`inv:representation:a-broken-uniqueness-claim-panics`) at the assertion site; it performs no further productive work or diagnostic allocation. Equal bytes deduplicate even with different allocation and chunk boundaries. For false, different complete bytes remain separate members. A comparison stopped before equality or difference is established leaves the candidate out of the retained set and prevents completed retrieval. Even for true, a first match does not end enumeration (`def:composition:naming-encounter-scope`), (`alg:composition:naming-encounter`), (`dec:composition:naming-result-shape`).

## Accounting and failure · `sec:composition:declared-names-accounting`

**Argument (One admitted operation)** · `arg:composition:declared-names-accounting` The same root account pays support lookup, identifier and width checks, reading preparation, traversal, preimage emission, admitted hash calls, digest comparison, byte comparison and result growth. Quote each primitive and backing before the action; charge the hash adapter's admitted block formula once for the interior reads it covers. Charge projection, copying and result storage separately. Exact widening counts represent totals; host `usize` is used only after an actual resident span is backed. A bounded refusal latches; an explicit unbounded selection retains counts and host failure. The account's `admit`, `hold_close` and `fail` return a borrowed `Stop`; a naming operation returns the owned `OperationFailure` that (`sig:composition:naming-check`) fixes by taking `Stop::snapshot`, and when that copy fails it returns the copy's own `HostResourceFailure` while the account keeps the first cause (`sig:execution:account-capability-interface`), (`sig:execution:account-error-interface`), (`dec:execution:account-wide-failure-storage`). Phases name sites in the owner's style, with operations `name-reading` and `name-encounter` (`alg:composition:naming-account`), (`tab:execution:account-primitive-charges`), (`rule:execution:no-calls-after-exhaustion`).

**Argument (Retained closing)** · `arg:composition:declared-names-closing` Reserve cleanup before retaining hash state, candidate backing, digest or comparison workspace. Transfer prepaid closing ownership with an owned subject or result and settle it on the last owner, iteratively. On exhaustion, cancellation, source/storage failure or adapter violation, do not resume semantic work, fetch, publish a result or turn the stop into mismatch. `Cancelled`, `Source` with `SourceFailure`, and `Storage` with `StorageFailure` are common account failure classes and payloads; a returned operational cause latches the first cause before return. `Ambiguous` remains a document-selection refusal and is carried outward by the specialized refusal of an operation where selection occurs, never by the account (`dec:execution:account-started-failure`), (`dec:cbor:foundation-outcome-carriers`), (`sig:execution:account-error-interface`). A dropped or failed reading uses only its reserved close path and preserves the first operational cause; a returned close failure remains separately recordable. The true-flag conflict assertion is a panic, not an `OperationFailure` or report finding. Understated admission and wrong supplier digest length are adapter violations, while a known procedure without qualified cost evidence is unavailable (`dec:composition:naming-streaming`), (`cav:composition:naming-failure`), (`dec:adapters:failure`).

## Trace and focused evidence · `sec:composition:declared-names-evidence`

**Table (Assertion trace)** · `tab:composition:declared-names-trace` A test names the actual assertion location when code lands; the guide fixes its predicate and controls, not a fictional current line number (`rule:practice:assertion-labels`), (`verif:composition:naming-uniqueness-controls`).

|Region|Ground and argument|Assertion and neighbouring control|
|------|-------------------|----------------------------------|
|Support and carrier|(`alg:composition:naming-dispatch`) requires support before width.|`carrier::resolve_name` rejects an unknown procedure with no flag even for 32-byte input; a supported wrong width is malformed.|
|Reading finish|(`dec:composition:naming-hash-account`) requires one declared width and completed input.|`reading::finish` checks supplier output length and completed cursor; valid width completes, wrong length is adapter violation, a stopped cursor has no digest.|
|Encounter|(`inv:representation:a-broken-uniqueness-claim-panics`) applies at the first proven different full byte.|`encounter::compare_encounter` uses unconditional `assert!` under true in debug and release; equal bytes pass and false differing bytes form two members.|
|Result completion|(`inv:execution:exhaustion-cannot-masquerade-as-completion`) forbids promotion of a partial comparison.|Candidate accumulator's consuming finish requires terminal source enumeration and all comparisons; a one-short allowance retains a stopped candidate outside the complete set.|

**Table (Path to case)** · `tab:composition:declared-names-cases` Literal vectors belong in the shared fixture provider's `pn_transport_test_fixtures::names::vectors()` at its accepted (`sec:testing:shared-interface`) revision. The name owner selects exact IDs and independent expected preimages before code acceptance; this guide's identifiers below are proposed fixture IDs, not claims that records already exist. Owner-local `test_support` follows (`def:testing:shared-events`) and (`def:testing:shared-inspection`), with one-based fault ordinals and setup failures distinct from product outcomes. The recorder is the codec's `pn_cbor_serde::test_support` in (`sig:execution:account-recorder-interface`): `events` returns an owned result or `SetupFailure`, and its storage is (`dec:testing:design-recorder-storage`). This guide's sites have owner `pn-document`, operations `name-reading` and `name-encounter`, and points `hash-session`, `digest-storage` and `byte-compare` (`rule:testing:independent-expectations`).

|Case and proposed vector ID|Path and stimulus|Expected observation and limit|
|---------------------------|-----------------|------------------------------|
|`name.blake332.empty`, `name.blake332.one`, `name.blake332.2048`, `name.blake332.2049`|Exact-byte procedure reading through the admitted session over retained subjects of lengths 0, 1, 2048 and 2049, in whole and irregular chunks.|Digest equals the independently sourced upstream row that `packages/hash/tests/ordinary_vectors.rs` retains, carried with the same provenance rather than computed by the product; whole/partitioned, empty-write and fresh-state protocol cases stay in `pn-hash`. Hash vectors alone do not prove a procedure preimage.|
|`name.carrier.blob`, `name.carrier.repro`, `name.carrier.bare`|`carrier::parse_name` and typed-reference reader over literal CBOR and position contract; the same byte string without a checked position contract.|Three-item carrier and byte-string reference preserve exact bytes; blob and reproducible keys differ even for equal digests; a bare byte string stays bytes and yields no `TypedReference`; no resolver call.|
|`name.carrier.outside`, `name.reading.width`|Standalone and typed-reference round trip under the outside non-32-byte procedure; a supplier returning a wrong length.|Exact bytes survive the round trip; wrong length is `AdapterContractViolation` with no digest or check. The vector ID waits for the admitted adapter's literal test-hasher row.|
|`name.identity.false`, `name.identity.true`|`require_identity` over resolved false-flag and true-flag names.|False returns `IdentityRefusal` holding the name, as contract nonconformance rather than hash mismatch; true yields `IdentityName`; no second flag.|
|`name.construct.private`|`compile_fail` doctests constructing `TypedReference`, `IdentityName` and `CheckedSubject` outside the crate.|Each fails to compile, so outside bytes reach these handles only through the checked reader and completed checks.|
|`name.dispatch.unknown`, `name.dispatch.width`|Unknown procedure/algorithm/profile with familiar width; supported procedure with wrong width.|Unsupported carries no flag and no check; supported width refusal is malformed; no fabricated default profile.|
|`name.projection.selected`, `name.projection.omitted`|Checked projection of `82 01 00` and `82 01 01`, preimage `01`, independent expected digest.|Both match a false-flag name; omitted-byte change leaves reading equal while full subjects remain distinct.|
|`name.encounter.true`, `name.encounter.equal`, `name.encounter.false`|Actual candidate gate with the projected pair, separately declared identifiers per flag; equal copies with different chunking.|Distinct true-flag full bytes panic in debug and release; equal copies do not; false returns two direct-byte members and deduplicates repetition. A synthetic projection tests assertion enforcement, not production collision resistance.|
|`name.encounter.key-mismatch`|Call the encounter gate with two completed matches whose procedure, kind/profile or digest keys differ, before admitting a byte cursor.|Located `Nonconforming` with encounter-key-mismatch reason; neither `Distinct` nor a completed encounter, and both checks remain retained (`dec:composition:naming-encounter-key`).|
|`name.reading.stop`, `name.encounter.stop`|One-short admission at emission and full-byte comparison, followed by drop.|No completed digest, checked subject or complete set; retained owners close through prepaid authority; no work after latch.|
|`name.reading.host`|`AllocationPlan` fails the admitted digest-storage allocation of one reading at its owner-local site and ordinal.|`HostResourceFailure` stays distinct from exhaustion and mismatch; no digest or check is published, and the prepaid close settles once.|
|`name.subject.separate`|Exact received-byte match with independent failed deterministic-profile check and wrong body case.|Name finding remains scoped to bytes and flag; no body admission witness or repaired bytes.|
|`name.subject.two-procedures`, `name.reproduction.fresh`|Exact-byte and projection procedures over one retained subject; a deterministic emission named in the operation, then read back.|Two complete keys and digests leave the subject bytes unchanged; each pass starts fresh hash state, and equal digests replace neither direct-byte comparison nor the storage contract. The emission uses `write_deterministic` of (`sig:cbor:deterministic-codecs-operations`).|

**Procedure (Verification selection)** · `alg:composition:declared-names-verification` The current verification entry remains the operative locator until its successor cutover. Under it, the affected `ci/check.sh` steps are `lint-hash-bare`, `lint-hash-backend`, `test-hash-options`, `lint-document-naming`, `lint-document-native`, `test-document-native`, `test-document-native-release`, `test-document-naming` and `test-document-naming-doc`, run from the repository root as that entry defines them; the shared support commands add the exact `pn-document` gate and release selections in (`tab:testing:shared-support-commands`) after their provider features land. Supplied BLAKE3 naming cases select both `naming` and `blake3` in gate and release, while outside-hasher cases can select `naming` without the supplied backend (`dec:composition:naming-blake3-feature`). The release control must actually select the module containing the unconditional assertion; the current native release battery enables `hash-protocol`, not `naming`, so the document owner requests the corresponding `naming` selection in the shared entry before claiming release evidence. Run the independent test hasher with a non-32-byte declared output and wrong-length control through the admitted adapter; retain the ordinary BLAKE3 vector oracle. A mocked source proves only the supplied condition. Backend counter, carry, allocation and cleanup qualification, and real retained-source access remain separate evidence gates (`verif:composition:naming-entry`), (`verif:composition:naming-algorithm-vectors`), (`open:composition:naming-qualification`).

## Integration requests · `sec:composition:declared-names-integration`

**Requirement (Document package integrator)** · `req:composition:declared-names-document-integration` In `packages/document/src/lib.rs`, keep `mod name;` private and re-export at the crate root, as the crate does today: `pub use name::SubjectOrigin;` with no gate, and under `#[cfg(feature = "naming")]` the public items `NameKind`, `NameType`, `InputForm`, `Procedure`, `ProcedureVector`, `Support`, `ResolvedNameType`, `resolve_type`, `EncodedName`, `ResolvedName`, `TypedReference`, `IdentityName`, `IdentityRefusal`, `OwnedName`, `parse_name`, `resolve_name`, `require_identity`, `RetainedSubject`, `ReadingInput`, `ReadingSession`, `ReadingAdvance`, `FinishedReading`, `prepare`, `CheckResult`, `NameCheck`, `CheckedSubject`, `check_name`, `name_subject`, `Encounter` and `compare_encounter`. These crate-root paths are the paths a caller writes, and the old `Name<R>` word must not imply a complete declared type. In `packages/document/Cargo.toml`, keep `hash-protocol = ["dep:pn-hash"]` and `naming = ["hash-protocol"]`; this change adds no feature. The non-default `blake3 = ["hash-protocol", "pn-hash/blake3"]` is added by the hash-adapter change, which owns that forwarding and gates its supplied admission on it. A caller using supplied BLAKE3 naming selects both `naming` and `blake3`; `hash-protocol` alone remains backend-independent (`dec:composition:naming-blake3-feature`), (`impl:adapters:production`), (`req:composition:hash-guide-document`). Declare `#[cfg(feature = "naming")] pub mod naming;` in the shared `packages/document/src/test_support/mod.rs` and `#[cfg(feature = "naming")] mod naming;` in the existing `packages/document/tests/native.rs`, resolving the two leaves this change allocates in (`alg:composition:declared-names-files`). Revise the document call adapters outside `name.rs` coherently rather than silently reinterpreting their fixed 32-byte semantics; `name.rs` and its legacy `NameRecipe` and `NameCell` stay with this change. The export diff follows the remaining joins in (`sec:composition:declared-names-interface`); the integrator must not invent a duplicate account or hasher to make this compile (`dec:composition:naming-migration`), (`impl:composition:naming-procedure-change`).

**Requirement (Codec package integrator)** · `req:composition:declared-names-codec-integration` In `packages/cbor-serde/src/reference.rs` and its owning Serde glue, retain byte-string carriage but remove semantic selection of a fixed `pn.cbor.ref32.v1` name from the general checked-reference path. Keep a separately identified legacy fixed-width route only where its existing callers still require it; the `pn-document` checked position contract supplies procedure and kind. Revise codec tests to show bare bytes remain bytes and the checked document reader attaches the contract. The exact Rust call-site substitution waits for the accepted native and admission guide sections (`dec:composition:naming-carriers`), (`dec:composition:naming-migration`).

**Requirement (Hash and adapter owners)** · `req:composition:declared-names-hash-integration` The `pn-hash` owner publishes the accepted `ByteAlgorithm`/`ByteHashState` contract, ordinary BLAKE3 adapter and independent vectors without importing account or document types. The `pn-document` adapter owner publishes the admitted hash-session start/write/finish/close contract, output-length check, immutable erased admitted-algorithm handle and one non-32-byte outside implementation at its test boundary. Naming support borrows that handle for each selected algorithm and starts its session through it; it does not add a competing erased bridge (`dec:adapters:hash-entry`). The same adapter change adds the `pn-document` `blake3` feature forwarding (`dec:composition:naming-blake3-feature`), (`impl:adapters:production`). The root dependency integrator admits their selected source/backend and features; no `pn-hash` dependency on `pn-document` enters a manifest (`sig:composition:naming-byte-protocol`), (`dec:adapters:hash-wrapper`), (`dec:composition:naming-hash-account`).

**Requirement (Testing and entry owners)** · `req:composition:declared-names-testing-integration` The shared fixture owner adds immutable `names::vectors()` rows for the IDs and literal bytes selected in (`tab:composition:declared-names-cases`), with procedure identifier, profile/contract, independent preimage and expected digest/flag fields represented by its accepted vector shape. The document test-support owner adds named reader and encounter sites through its owner-local `test_support` vocabulary. The verification-entry owner adds `naming` to the actual release selection that runs the assertion controls, keeps gate and release as distinct commands, and records the selected argv and result against the code tree. The guide/status integrator adds this document to the Markdown battery, records its guide and later code commitments separately, and carries the deferred entries of (`cav:composition:declared-names-backlog`) into the completion record (`sec:testing:shared-interface`), (`verif:composition:naming-entry`), (`rule:practice:completion-record`).

**Requirement (Composition and binding owners)** · `req:composition:declared-names-consumer-integration` The binding, sealed-document, candidate and retrieval owners join their accepted `CompleteInstance`, `BoundSubject`, cache, `NameMatched`, `CandidateAccumulator`, `CompleteSet` and `StoppedRetrieval` contracts to this guide's exact checked-subject and encounter handoff. A candidate stopped before direct-byte comparison may retain its name finding but does not enter a complete or partial matched set as if compared. `Following::advance` and `supply` keep the one-use ticket and source completion separate from naming; this guide adds no fetch. Any mismatch returns to the Names and affected design owners before those guide sections freeze (`tab:composition:naming-handoffs`), (`sig:composition:mechanisms-follow`), (`open:composition:naming-integration`).

## Compatibility, open conditions and examination · `sec:composition:declared-names-close`

**Argument (Compatibility and notice)** · `arg:composition:declared-names-compatibility` Current role-typed 32-byte words and codec reference adapters cannot silently stand for a procedure identifier, kind/profile, flag and arbitrary fixed output width. The change adds declared carrier parsing, unsupported and malformed distinctions, a false-flag match-set route, release-enabled panic on encountered conflicting true-flag bytes, and account charges. Library-owned identity positions keep their existing exact-byte BLAKE3 meaning; a change of procedure in one of those forms needs a new edition. Consumer notice compares imports, wire bytes, refusals, ownership and charges with each pinned code tree before publication; qualification and code readiness are recorded by route, not inferred from this guide (`dec:composition:naming-readiness`), (`rule:practice:consumer-notice`).

**Open Question (Provider joins)** · `open:composition:declared-names-providers` Unresolved: whether the prepared contract returns the declared type key at a position, or naming holds the map from position to name type. Settles with (`def:composition:foundation-complete-names`) and (`impl:composition:foundation-binding-reuse`). `read_reference` stays a partial freeze until that accessor or map is specified. Unresolved: the retained complete bytes behind `CompleteBytes`, their covariance in `'input` and stable access through a whole reading and later encounter. Settles with (`open:composition:strong-sealed-access-design`) and (`open:composition:sealed-access-shared-account`). Unresolved: the public route by which a caller outside `pn-document` places an admitted algorithm handle in naming support. Settles with (`dec:adapters:hash-entry`) and (`sig:adapters:custom-hash`). The handle itself is the crate-local `AdmittedHashAlgorithm<'entry>` of (`sig:adapters:hash-guide-erased`). No code change substitutes a guessed signature or a second hash bridge for these joins (`rule:practice:development-order`).

**Open Question (Backend and retained access)** · `open:composition:declared-names-evidence` The accounted adapter and Names design owners must qualify the selected BLAKE3 backend, each offered procedure reading, allocation/cleanup and non-32-byte outside adapter path before readiness. The retained-source owner must establish stable complete-byte access across promised continued checks and encounters. Unresolved: the concrete lifetime, cache and transfer bindings from checked naming evidence into `NameMatched` and sealed document caches. Settles with (`open:composition:naming-integration`). The completed-result element itself is fixed by (`dec:composition:naming-result-shape`). Failure to qualify one route leaves that route unavailable; it does not change the declared function or introduce a private size limit (`open:composition:naming-qualification`), (`open:composition:strong-sealed-access-design`).

**Caveat (Further evidence)** · `cav:composition:declared-names-backlog` Two deferred `pn-document` naming tests lie outside the focused floor, which requires each distinct path and boundary once rather than partition or volume enumeration. First, randomized chunk partitions of both compared subjects in `compare_encounter` and of exact-byte reading input, at risk under (`inv:representation:a-broken-uniqueness-claim-panics`): a partition-sensitive comparison could report a false difference and panic under a true flag, or miss deduplication under false. Present evidence is the equal-copy case with different chunking and the `pn-hash` partition vectors, which cover chosen boundaries, not every partition; the trigger is a new retained-source or chunk cursor implementation or any partition-related failure, and the name owner adds the property test. Second, sustained retention of many candidates under one key, at risk under (`dec:composition:naming-streaming`): backing or close holds could grow beyond the admitted charges. Present evidence is the one-short stop and prepaid-close cases on single comparisons; the trigger is a retrieval workload with large candidate sets, and the composition and retrieval owners measure it. The required assertion, vector, stop and close controls above are not deferred (`def:testing:deferred-test`), (`rule:testing:focused-floor`).

**Procedure (Examination)** · `alg:composition:declared-names-examination` Examine this guide independently against the Names design, accepted provider sections, full wire aliases, ownership table and selected evidence under (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`). A later code review examines the actual assertion in both debug and release, literal procedure vectors, adapter qualification and account/retention transitions on its code commit. The whole-tree result joins the affected packages and the operative verification entry; a passing guide is not implementation evidence (`def:practice:document-stages`), (`rule:practice:development-order`).
