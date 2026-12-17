# Admitted hash adapter · `guide:adapters:hash-admission`

**Abstract (Caller-owned hashing)** · `abst:adapters:hash-guide` `pn-document` owns the admitted caller-side hash session, BLAKE3 cost selection and public supplied-algorithm admission; `pn-hash` owns the independent byte function. Naming supplies the reading and support table (`dec:adapters:owners`), (`dec:adapters:hash-wrapper`), (`dec:composition:naming-owners`).

## Interface contract · `sec:adapters:hash-guide-interface`

**Decision (Contract status)** · `dec:adapters:hash-guide-status` The declarations here render the designs' fixed or delegated contracts and are frozen. Most public declaration carrier names and the borrowing admission constructor are present in `packages/document/src/adapters/hashing.rs`; the selected estimate carrier, the held closing quotes, the library's public route, the productive session and the retained result carriers are specified here for implementation. Backend and supplier qualification remain separate evidence conditions (`sig:adapters:custom-hash`), (`dec:adapters:hash-entry`), (`open:adapters:backend-qualification`).

**Signature (Account surface consumed)** · `sig:adapters:hash-guide-account-core` `pn_cbor_serde::account` supplies exact `Count`, `PrimitiveCost`, `HeldQuote`, `AtomicResource`, `ReservationKind`, `Lane`, `LaneIdentity`, `RetainedReservation`, `ClosingLease`, borrowed `Stop`, `OperationFailure` and its payload `HostResourceFailure`. Every productive port takes the selected `&Lane<'_>`; a serial root obtains it from `LaneAccount::root` or `OwnedAccount::root_lane`. `Context` is the serial substrate and setup and observation surface. A charge commits in full at admission, while a refused admission debits nothing. Ordinary memory disposal is included in acquisition; `ClosingLease` is used only for a real external or semantic close (`listing:execution:account-capability-types`), (`dec:execution:account-shared-borrow`), (`dec:execution:account-admission-spend`), (`dec:execution:account-cleanup-reservation`). Unresolved: the admitted-action handle that issues the identity of a required hash action's finite ending, and the lane-aware action-local stop and account-only completion for discardable hash work. Settles with (`open:execution:account-speculative-capability`).

**Signature (Existing algorithm consumed)** · `sig:adapters:hash-guide-existing` The legacy `pn_hash::Hasher` exposes `write(&mut self, &[u8])` and repeatable `finish(&self) -> [u8; 32]`; `pn_hash::Blake3Hasher` remains behind `blake3`. The separate `ByteAlgorithm` and `ByteHashState` traits use a declared width and consuming finish. The ordinary algorithm identifier denotes the first 32 unkeyed BLAKE3 output bytes (`obs:adapters:hash-source`), (`def:composition:naming-algorithm`).

**Listing (Public supplier record)** · `listing:adapters:hash-guide-session` The public carrier shape is frozen in `pn_document::adapters::hashing` under `hash-protocol`. `HashFiniteBound` and `HashCloseQuote` name the public callback types; their callbacks are bound, not evaluated, by construction. `HashEstimate` records the selected action's C, S and T estimates, compiled to exact W as `10*C+S+100*T`. Every closing quote is a `HeldQuote`, which names work, resolver calls and the two resource quantities and has no depth. A present `quote_trace` is borrowed for the declaration's lifetime `'declaration`, so static storage is permitted but not required. `HashQuoteFailure::HostResourceFailure` carries the account's payload with its cause and phase. The present source instead exposes a compiled `PrimitiveCost` for the estimate and the trace entries, `Counters` for each closing quote, a static trace and a request refusal without its payload. Every carrier implements `Debug`, which the workspace requires of public types; `HashQuoteFailure` is also `Eq` and `PartialEq`, and `HashEvidenceClass` is also `Clone`, `Copy`, `Eq` and `PartialEq`. A library-only BLAKE3 cost form binds its formula and roster implicitly in its selected revision; the supplied form carries its own formula and roster (`sig:adapters:custom-hash`), (`dec:adapters:hash-cost-binding`), (`listing:execution:account-capability-types`), (`dec:execution:account-public-traits`), (`dec:execution:account-algorithm-agreement`).

```rust
pub struct HashCalls<S, D, E> {
    pub start: fn() -> Result<S, E>,
    pub write: fn(&mut S, &[u8]) -> Result<(), E>,
    pub finish: fn(S) -> Result<D, E>,
    pub close: fn(&mut S) -> Result<(), E>,
    pub failure: fn(E) -> OperationFailure,
}
pub struct HashVector { pub input: &'static [u8], pub expected: &'static [u8] }
pub struct HashOperands { pub block_len: Count, pub state_extent: Count, pub total: Count }
pub enum HashQuoteFailure { HostResourceFailure(HostResourceFailure), AdapterContractViolation }
pub struct HashEstimate { pub local_processing: Count, pub state_handling: Count, pub transport: Count }
pub struct HashQuote { pub estimate: HashEstimate, pub workspace: Vec<AtomicResource>, pub close: HeldQuote }
pub struct SuppliedHashCosts {
    pub initialize: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    pub write: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    pub finish: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
    pub close: fn(&HashOperands) -> Result<HashQuote, HashQuoteFailure>,
}
pub enum HashCosts { Blake3EditionZero, Supplied(SuppliedHashCosts), Unevidenced }
pub struct HashResourceRole {
    pub name: &'static str,
    pub kind: ReservationKind,
    pub capacity: fn(&HashOperands) -> Result<Count, HashQuoteFailure>,
    pub close: fn(&HashOperands) -> Result<HeldQuote, HashQuoteFailure>,
}
pub type HashFiniteBound = fn(&HashOperands) -> Result<Count, HashQuoteFailure>;
pub type HashCloseQuote = fn(&HashOperands) -> Result<HeldQuote, HashQuoteFailure>;
pub enum HashEvidenceClass { LibraryQualified, SupplierWarrant, Missing }
pub struct HashEvidence<'declaration> {
    pub semantic_domain: Option<&'static str>,
    pub selected_cost_identity: Option<u64>,
    pub quote_trace: Option<&'declaration [HashEstimate]>,
    pub finite_bound: Option<HashFiniteBound>,
    pub resource_roster: Option<&'static [HashResourceRole]>,
    pub close_contract: Option<HashCloseQuote>,
    pub class: HashEvidenceClass,
}
pub struct HashAdmission<'declaration, S, D, E> {
    pub algorithm_id: &'static str,
    pub cost_edition: u64,
    pub output_len: usize,
    pub vectors: &'static [HashVector],
    pub operations: &'static [&'static str],
    pub evidence: HashEvidence<'declaration>,
    pub calls: HashCalls<S, D, E>,
    pub costs: HashCosts,
}
```

**Signature (Caller boundary)** · `sig:adapters:hash-guide-session` `HashSession<'entry, 'account, S, D, E>` retains the borrowed admission, selected `LaneIdentity<'account>`, exact aggregate input `Count`, typed state and any real close authority. `start`, `write`, consuming `finish` and `finish_owned` are productive and take `&Lane<'account>`; consuming `close` uses only any prepaid real close authority. A plain BLAKE3 state or digest needs no closing lease. A stopped or ended session cannot produce a digest, and a later call on it returns its retained state without advancement, another charge or another settlement. The failure carrier for a consuming call retains any partial state and real obligation, and its `failure` accessor lends the retained `Stop` by reference; a write failure leaves the state in its mutable receiver (`sig:adapters:operation-state`), (`dec:execution:account-retained-binding`), (`dec:execution:account-cleanup-reservation`). Unresolved: compile and runtime evidence for retained borrowed and owned result lifetimes. Settles with (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`).

**Table (Session signatures)** · `tab:adapters:hash-guide-session-signatures` The name, receiver, argument roles and order, result class and shown types are frozen. The ports are crate-private inherent methods under the bound `D: AsRef<[u8]>`. `HashStartFailure` and `HashFinishFailure` retain their partial `HashSession`; `HashWriteFailure` retains `Stopped(Stop<'account>)` or the `account-lane` mismatch while its mutable receiver retains state. `HashFinishFailure` also identifies `OwnerRequired` only when real owned closing is required. The consuming close returns its actual owner on incomplete settlement (`sig:adapters:operation-state`), (`sig:execution:account-retained-return-interface`).

|Port|Signature|
|----|---------|
|Start|`HashSession::start(lane: &Lane<'account>, admission: &'entry HashAdmission<'entry, S, D, E>) -> Result<Self, HashStartFailure<'entry, 'account, S, D, E>>`|
|Write|`HashSession::write(&mut self, lane: &Lane<'account>, bytes: &[u8], cancellation: Option<&dyn crate::Cancellation>) -> Result<(), HashWriteFailure<'account>>`|
|Borrowed finish|`HashSession::finish(self, lane: &Lane<'account>) -> Result<OwnedDigest<'account>, HashFinishFailure<'entry, 'account, S, D, E>>`|
|Independent finish|`HashSession::finish_owned(self, lane: &Lane<'account>) -> Result<OwnedHashDigest, HashFinishFailure<'entry, 'account, S, D, E>>`|
|Close|`HashSession::close(self) -> Result<(), Self>`|

**Listing (Session carriers and digest owners)** · `listing:adapters:hash-guide-session-carriers` The failure carriers and digest owners keep their fields private, lend a retained `Stop` by reference and close by value. The session and its failure carriers are crate-private, while `OwnedHashDigest` is public. The accessor for the cause that a failed real close leaves in a returned session or digest owner is not declared here (`sig:adapters:operation-state`), (`sig:execution:account-retained-return-interface`).

```rust
pub(crate) enum HashWriteFailure<'account> {
    Stopped(Stop<'account>),
    UnsupportedAccountLane,
}
pub(crate) struct HashStartFailure<'entry, 'account, S, D, E> { /* private: session and original stop */ }
impl<'entry, 'account, S, D, E> HashStartFailure<'entry, 'account, S, D, E> {
    pub(crate) fn failure(&self) -> Option<&Stop<'account>>;
    pub(crate) fn close(self) -> Result<(), Self>;
}
pub(crate) struct HashFinishFailure<'entry, 'account, S, D, E> { /* private: session, original stop and non-stop refusal */ }
impl<'entry, 'account, S, D, E> HashFinishFailure<'entry, 'account, S, D, E> {
    pub(crate) fn failure(&self) -> Option<&Stop<'account>>;
    pub(crate) fn owner_required(&self) -> bool;
    pub(crate) fn unsupported_account_lane(&self) -> bool;
    pub(crate) fn close(self) -> Result<(), Self>;
}
pub(crate) struct OwnedDigest<'account> { /* private: bytes, original reservation and any borrowed real lease */ }
impl<'account> OwnedDigest<'account> {
    pub fn as_bytes(&self) -> &[u8];
    pub(crate) fn close(self) -> Result<(), Self>;
}
pub struct OwnedHashDigest { /* private: bytes and any owned real lease */ }
impl OwnedHashDigest {
    pub fn as_bytes(&self) -> &[u8];
    pub fn close(self) -> Result<(), Self>;
}
```

**Definition (Logical hash roster)** · `def:adapters:hash-guide-roster` At start, request a resident 128-logical-byte wrapper, 512-byte BLAKE3 fixed state and `32*(h+1)`-byte chaining array with `n=0`, `h=0`. Before an input block raising `h`, request the complete new array and copy the old `32*(h_old+1)` bytes in 1,024-octet blocks anchored at the array origin; ordinary disposal of its replaced memory is included. The exact total `n` is cursor bookkeeping, with no counter resource. Request 128-byte finish scratch before reduction, and exactly `d` resident digest octets after the width check and before constructing the result. Each whole capacity request is `20*B(c)` W, where `B(c)=ceil(c/1024)` for positive c. A requested separate copy acquires `d` octets and pays its `20*B(d)` W copy; returning a completed session's digest retains its existing reservation. The erased box backs the same wrapper role, with no additional request. No BLAKE3 role has a real closing hold (`dec:adapters:hash-resources`), (`dec:composition:naming-action-boundaries`), (`dec:adapters:hash-entry`).

**Signature (Erased admitted algorithm)** · `sig:adapters:hash-guide-erased` Public `AdmittedHashAlgorithm<'entry>` has private fields, borrows a validated record and exposes its identifier, output length and cost edition. Its crate-private `start(&Lane<'account>)` returns a typed-state-erased run retaining the original account lifetime. The run's `write` and consuming `finish` take its bound lane; `close` consumes it using any real close authority. The run declares no counterpart of the typed `finish_owned`, which a caller whose result carries no account lifetime needs. Its `finish`, like the typed one, returns an `OwnedDigest<'account>` that keeps its original reservation proof for reserved transfer, while the typed `finish_owned` returns a plain digest as `OwnedHashDigest` without an account loan when reserved transfer is not promised. A real obligation instead retains borrowed or owned closing authority. This distinction is frozen for the result role, while concrete provider lifetime evidence remains unresolved at (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`) (`dec:adapters:hash-entry`), (`sig:execution:account-retained-return-interface`).

**Definition (Digest owners)** · `def:adapters:hash-guide-digest-owners` `OwnedDigest<'account>` owns the digest bytes and the original `RetainedReservation<'account>` when it promises reserved transfer; a supplied real closing obligation adds the original borrowed `ClosingLease<'account>`. `OwnedHashDigest` owns plain digest bytes independently of the account when no reserved transfer or real close is promised; an owned form promising a real close instead carries `OwnedClosingLease`. Their `as_bytes(&self) -> &[u8]` borrows the owner, and consuming `close(self) -> Result<(), Self>` retains an actual incomplete real close. No method manufactures a second request or a release charge for BLAKE3's plain digest. These are frozen roles and result classes; the retained-owner provider still owes compile and settlement evidence (`dec:adapters:hash-resources`), (`sig:execution:account-retained-return-interface`).

**Listing (Public erased handle)** · `listing:adapters:hash-guide-erased` The handle, its three metadata methods and `HashAdmissionFailure` are present in the source; `from_record`, `start`, the run and its failure carrier are declared here for implementation, with no `Send` or `Sync` bound. The box holding a run backs the session's wrapper role, so a start refused before that role is reserved returns no run and leaves nothing to close, while every later failure returns the run. The bound `'account: 'entry` lets that box hold the account loan within the entry's lifetime (`dec:adapters:hash-entry`), (`dec:adapters:hash-resources`), (`sig:execution:account-retained-return-interface`).

```rust
pub struct AdmittedHashAlgorithm<'entry> { /* private borrowing entry */ }
impl<'entry> AdmittedHashAlgorithm<'entry> {
    pub(crate) fn from_record<S, D, E>(record: &'entry HashAdmission<'entry, S, D, E>) -> Self
    where
        HashAdmission<'entry, S, D, E>: ErasedHashEntry;
    pub fn algorithm_id(&self) -> &'static str;
    pub fn output_len(&self) -> usize;
    pub fn cost_edition(&self) -> u64;
    pub(crate) fn start<'account: 'entry>(
        &self, lane: &Lane<'account>,
    ) -> Result<Box<dyn ErasedHashRun<'entry, 'account> + 'entry>, ErasedHashFailure<'entry, 'account>>;
}
pub(crate) trait ErasedHashEntry {
    fn algorithm_id(&self) -> &'static str;
    fn output_len(&self) -> usize;
    fn cost_edition(&self) -> u64;
    fn start<'entry, 'account: 'entry>(
        &'entry self, lane: &Lane<'account>,
    ) -> Result<Box<dyn ErasedHashRun<'entry, 'account> + 'entry>, ErasedHashFailure<'entry, 'account>>;
}
pub(crate) trait ErasedHashRun<'entry, 'account> {
    fn write(
        &mut self, lane: &Lane<'account>, bytes: &[u8], cancellation: Option<&dyn crate::Cancellation>,
    ) -> Result<(), HashWriteFailure<'account>>;
    fn finish(
        self: Box<Self>, lane: &Lane<'account>,
    ) -> Result<OwnedDigest<'account>, ErasedHashFailure<'entry, 'account>>;
    fn close(self: Box<Self>) -> Result<(), ErasedHashFailure<'entry, 'account>>;
}
pub(crate) struct ErasedHashFailure<'entry, 'account> { /* private: any boxed run, original stop and non-stop refusal */ }
impl<'entry, 'account> ErasedHashFailure<'entry, 'account> {
    pub(crate) fn failure(&self) -> Option<&Stop<'account>>;
    pub(crate) fn unsupported_account_lane(&self) -> bool;
    pub(crate) fn close(self) -> Result<(), Self>;
}
pub enum HashAdmissionFailure<'account> {
    Unsupported,
    EvidenceUnavailable,
    Stopped(Stop<'account>),
}
```

**Signature (Public supplier admission)** · `sig:adapters:hash-guide-supplier` The frozen signature is `pub fn admit_supplied<'entry, 'account, A: pn_hash::ByteAlgorithm>(lane: &Lane<'account>, declaration: &'entry HashAdmission<'entry, A::State, A::Digest, A::Error>) -> Result<AdmittedHashAlgorithm<'entry>, HashAdmissionFailure<'account>>`. It is a borrowing public constructor usable without `blake3`. The declaration carries independently sourced vectors, `A::OUTPUT_LEN`, calls, exact local operation keys, supplier cost form and warrant. The constructor checks declaration consistency and the prescribed admission trace without starting, quoting, writing, finishing or vector testing the algorithm. It makes no declaration copy, session request or second registry entry. Its result lends directly into naming support; `LibraryQualified` and the library-only BLAKE3 form are incompatible on this supplier route (`sig:adapters:custom-hash`), (`dec:adapters:hash-cost-binding`), (`dec:composition:naming-support`).

**Signature (Public library admission)** · `sig:adapters:hash-guide-library` Under `blake3`, `pub fn admit_blake3<'account>(lane: &Lane<'account>) -> Result<AdmittedHashAlgorithm<'static>, HashAdmissionFailure<'account>>` returns the same borrowing handle over the library's static record, or the same refusal carrier. It applies the declaration check of the supplier route with no requested-identity comparison, reads the intrinsic tags of (`def:adapters:hash-guide-blake3-evidence`) and invokes no backend. It exposes no constructor for library-qualified evidence (`sig:adapters:custom-hash`), (`dec:adapters:hash-cost-binding`).

**Decision (Supplier comparison fields)** · `dec:adapters:hash-guide-comparisons` Construction checks the eight tags in order: semantic domain, selected cost identity including cost-form kind, supported operation, quote, finite work, resource roster, close contract and evidence class. Each tag costs one independent 20-W slot action. `Unevidenced`, the class `Missing` or an absent required tag returns `EvidenceUnavailable`; a present incompatible tag, including library-only form, `LibraryQualified` or a `selected_cost_identity` other than `cost_edition`, returns `Unsupported`. It then visits the supplied operation declarations in list order at 20 W each, and after each visit validates that declaration's key, where an unknown or non-increasing key returns `Unsupported`. It looks up the required operations in role order, where a missing one returns `EvidenceUnavailable`. The directly supplied operation extents follow in operation-list order, each as one data-natural comparison at `20*B(max(a,b))` W, where a and b are the `logical_octet_count` of the two compared naturals: a length, such as the output width against `A::OUTPUT_LEN`, must be equal, and a finite bound must be at least the amount its formula requires; an inconsistent one returns `Unsupported`. A supplier's bare finite-cost warrant has no independently computed amount and is not compared with itself. The check last visits resource declarations structurally in roster order at 20 W each. Callback-valued capacities, finite bounds and close quotes are bound but not called. `algorithm_id` is not compared with `A::ID` by this constructor; that agreement belongs to supplier semantic evidence. The first refusal in this serial order wins, except an earlier account stop (`dec:adapters:admission-check`), (`sig:adapters:custom-hash`), (`dec:execution:account-natural-costs`).

**Caveat (Consuming result classes)** · `cav:adapters:hash-guide-consuming-results` A failed consuming finish returns the original session or real closing owner with its cause accessible by borrow. Plain memory custody imposes no `OwnerRequired` preflight and no closing lease. An owned result that actually requires real closing authority checks for an owned-backed lane before acquisition; a borrowed-only lane returns `OwnerRequired` without charge. The provider must demonstrate its concrete carrier and lifetime implementation (`dec:execution:account-owned-closing`), (`sig:execution:account-retained-return-interface`). Unresolved: retained owner and owned promotion implementation evidence. Settles with (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`).

**Decision (Session lane preflight)** · `dec:adapters:hash-guide-lane-preflight` Before productive advance, compare the selected lane with the session's retained identity. The bound stop takes precedence; a different lane returns `Unsupported` at `account-lane`, preserves state and charges neither account. A real owned-closing preflight follows identity. Consuming close has no productive receiver because its lease names the settlement lane (`dec:execution:account-capability-identity`), (`dec:execution:account-owned-closing`).

**Algorithm (Erasure dispatch)** · `alg:adapters:hash-guide-erasure` Before backend entry the selected record supplies its quote and its algorithm's roles, and the wrapper adds its shared roles to complete the logical roster. An atomic call admits its full work and workspace, prepares logical reservations, obtains backing, enters once, then records an actual returned outcome. An unfit admission debits nothing and calls no backend. A deterministic unexpressible request layout refuses before allocation; failed memory supply has no library outcome. A width mismatch after consuming finish is `AdapterContractViolation` and publishes no digest. Erasure adds no lookup, resource or copy; a returned digest keeps the session's existing capacity unless a separate copy was requested (`dec:execution:account-atomic-workspace`), (`dec:execution:account-admission-spend`), (`dec:adapters:hash-resources`), (`dec:adapters:host-backing`).

**Caveat (Supplier quote evidence)** · `cav:adapters:hash-guide-quote` A supplied quote is an admitted finite action over checked logical operands with a complete ordered roster of its algorithm's roles and any real close contract. The formula's declared estimates in local processing, state handling and transport compile into its selected exact W charge; the library assigns no estimate to an outside supplier. Running the quote code is one atomic admission of its own before the action it serves: one 20-W dispatch plus the sum of the estimates in its `quote_trace`, admitted before the callback is invoked once, so a refusal invokes none (`alg:adapters:call`), (`sig:adapters:custom-hash`). `HashQuoteFailure::HostResourceFailure` is restricted to a genuine RequestLayout refusal in representing an exact quote result, while failed memory supply has no returned quote failure and an allowance refusal returns the original `Stop`. An attempted increment beyond the selected admission is `AdapterContractViolation`. Sink and source dispatches, when separately requested, cost 20 W each under their own output or input contract (`def:adapters:record`), (`def:execution:account-supplied-action`), (`dec:adapters:output-session`), (`dec:adapters:host-backing`). Unresolved: each offered supplier's formula, finite path and real close warrant. Settles with (`open:adapters:supplier-evidence`).

**Decision (Identifier lookup)** · `dec:adapters:hash-guide-lookup` Naming support resolves algorithm identifiers in its own immutable table, then retains the admitted handle. The hash adapter performs no second identifier lookup. Unknown support is `Unsupported`, while a recognized selected entry lacking evidence is `EvidenceUnavailable` (`dec:composition:naming-support`), (`dec:adapters:hash-entry`), (`dec:adapters:resolve`).

**Algorithm (Support and evidence trace)** · `alg:adapters:hash-guide-lookup-trace` Naming preparation visits each procedure, algorithm and profile entry in declaration order with one 20-W node action, validates its identifier at 40 W per 1,024-octet block and searches preceding entries for duplicates; a procedure entry validates its own identifier and then its `algorithm_id` as two runs. Resolution pays one 20-W prepared-use action for its support, then searches procedures, then the selected algorithm, then its required profile. The common default admits a 20-W candidate action before each key equality and one 20-W terminal check after the last unequal candidate; a hit at zero-based j has candidate cost `20*(j+1)` W and a miss over n entries has `20*(n+1)` W, plus the equality traces. Identifier equality compares the two identifier lengths by one data-natural comparison at `20*B(max(a,b))` W, where a and b are the `logical_octet_count` of those lengths, then equal-length octets in fully admitted 1,024-position compared-key blocks at 20 W each through the first unequal block. After an algorithm hit and before profile search, naming compares declared and algorithm output lengths by one such data-natural comparison. A selected hit then repeats, still before the profile search, the check of its construction without the walk of the operation list, which cannot have changed: the eight evidence tags in the order above, one equality of the procedure's `algorithm_id` with the handle's identifier, the required-key searches, the directly supplied lengths and the roster visits. That comparison has no edition, and naming requests no cost identity, because lending the handle selects its cost admission. Construction alone walks the operation list: each supplied key first admits its 20-W declaration visit, then searches the lexicographically ordered allowed keys using the common default and compares with its predecessor over the shorter key's length at 20 W per compared block through the first difference, with one length comparison only when that span has none (`dec:adapters:registry-preparation`). Reaching a supplied key belongs to its declaration visit and finding the list's end to the supported-operation tag, so neither adds a candidate action. Required hash keys are looked up in order `hash/start`, `hash/write`, `hash/finish`, `hash/quote`, `hash/close`. Directly supplied length comparisons and then roster visits follow serially. No physical index, cache or backend dispatch changes this trace (`dec:execution:account-logical-lookup`), (`dec:adapters:admission-check`), (`dec:composition:naming-logical-lookups`), (`dec:execution:account-natural-costs`).

**Argument (Known consumers)** · `arg:adapters:hash-guide-consumers` Naming support retains the admitted handle and starts one fresh session per reading. Document emission and sealed storage consume the same adapter contract when their reading is selected; they do not supply a second byte-protocol bridge. The public declaration carriers and borrowing handle are present in `hashing.rs`; the session and result owner remain implementation work (`dec:adapters:hash-entry`), (`dec:composition:naming-support`), (`sig:composition:hash-guide-byte-algorithm`).

**Definition (Supplied test algorithm)** · `def:adapters:hash-guide-test-algorithm` The test-only non-32-byte witness is FNV-1a 64 under `org.example.test.fnv1a64`, width 8. Its state starts at `0xcbf29ce484222325`; each octet is XORed then multiplied by `0x100000001b3` modulo 2^64, and finish returns big-endian bytes. The independent fixture bytes are empty → `cbf29ce484222325`, `a` → `af63dc4c8601ec8c`, and `foobar` → `85944171f73967e8`, sourced to IETF `draft-eastlake-fnv-00`, Appendix: Test Vectors. `packages/document/src/test_support/hash_admission.rs` supplies its admitted record and counts its starts. Its wrong-width neighbour is the same calls under a record declaring output length 9; that record reaches a session directly, because `admit_supplied` refuses a width other than `A::OUTPUT_LEN`. Its supplier formula remains its own selected contract, separate from the library BLAKE3 formula (`verif:composition:naming-algorithm-vectors`), (`dec:adapters:hash-cost-binding`), (`rule:testing:independent-expectations`).

## Identity and behavior · `sec:adapters:hash-guide-behavior`

**Argument (Input and output meaning)** · `arg:adapters:hash-guide-meaning` The adapter accepts prescribed byte writes without document interpretation. Distinct requested write partitions can have distinct dispatch charges while equal complete bytes yield the same digest. The algorithm identifier selects the function and width; the cost admission selects the account contract. Before publishing a successful digest, the wrapper compares the returned `AsRef<[u8]>` length with the declared width (`rule:composition:minimal-hashing-contract`), (`dec:adapters:hash-wrapper`), (`alg:adapters:blake3-write`).

**Decision (Refusal classes)** · `dec:adapters:hash-guide-refusals` Unknown support returns `Unsupported`; missing required evidence returns `EvidenceUnavailable`; a demonstrated admitted supplier breach is `AdapterContractViolation`. Exhaustion is refusal of the next prescribed admission that cannot fit a bounded allowance; reaching the ceiling exactly is not exhaustion. Under the refusing account, across every lane and operation sharing it, no new productive work or resolver call starts; only closing actions admitted before refusal and the exhaustion statement remain. Work under another account is unaffected. An independent operational stop is one of four events: ActionEnded at the finite library-work bound, a returned host-adapter failure, a supplier's admitted-work violation, or a request-only refusal determined before allocation. The latter includes deterministic RequestLayout or IncompatibleBacking with its distinct reason; failed memory supply has no returned outcome, cleanup or recovery. Explicit cancellation retains its own cause. A discardable local failure is promoted only under the result and settlement conditions of (`dec:execution:account-started-failure`) (`inv:execution:action-accounting-depends-only-on-the-accounted-question`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`rule:execution:no-calls-after-exhaustion`), (`dec:adapters:host-backing`). Unresolved: the admitted-action handle that issues the identity of a required hash action's finite ending, and the action-local stop and account-only completion for discardable hash work. Settles with (`open:execution:account-speculative-capability`).

## Implementation recipe · `sec:adapters:hash-guide-recipe`

**Implementation remark (Files and constructors)** · `impl:adapters:hash-guide-files` `packages/document/src/adapters/hashing.rs` is exported by the shared `adapters` parent under `hash-protocol`. It contains the public record, `admit_supplied` with its inline controls, the private-field handle and the BLAKE3 record under non-default `blake3`; `admit_blake3`, the session, the erased run and their controls remain to implement. `packages/document/src/test_support/hash_admission.rs` owns the test algorithm and the admitted call recorder, of which the start count is present. `pn-document` selects `hash-protocol = ["dep:pn-hash"]`, `naming = ["hash-protocol"]` and `blake3 = ["hash-protocol", "pn-hash/blake3"]` (`impl:adapters:production`), (`dec:composition:naming-blake3-feature`), (`dec:testing:design-hash-controls`).

**Definition (BLAKE3 admission evidence)** · `def:adapters:hash-guide-blake3-evidence` The library record is `BLAKE3_EDITION_ZERO`, with algorithm identifier `io.github.siedelweber.pntransport.blake332`, `cost_edition: 0`, `output_len: 32`, operation keys `hash/close`, `hash/finish`, `hash/quote`, `hash/start`, `hash/write` in octet order, `HashCosts::Blake3EditionZero` and `HashEvidenceClass::LibraryQualified`. The library-only cost form binds (`def:execution:account-blake3-formula`) and (`dec:adapters:hash-resources`) within the selected revision; the record restates neither a supplied formula nor roster. Its evidence names the algorithm identifier as `semantic_domain` and 0 as `selected_cost_identity`. Its quote, finite-work, roster and close tags are projections of that fixed contract, not supplied callbacks: built-in quote arithmetic is included in the action it serves, the finite bounds and capacities are those of (`dec:adapters:hash-resources`), and the close contract is empty, with no price, hold or resource, because BLAKE3 has no real closing obligation (`def:adapters:record`). Each such tag costs the same 20-W slot action as a supplied one and evaluates no formula. After the output-width comparison the check visits the fixed state, the chaining array and the finish scratch in that order at 20 W each, with no length to compare; the wrapper and digest roles are implicit (`dec:adapters:hash-cost-binding`), (`dec:adapters:admission-check`). The present source leaves `finite_bound`, `resource_roster` and `close_contract` absent and has no public route to the record, so it admits no BLAKE3 session until it projects those tags. Unresolved: concrete finite-path and resource qualification for the selected BLAKE3 backend. Settles with (`open:adapters:backend-qualification`) and (`open:execution:account-adapter-evidence`).

**Table (BLAKE3 record vectors)** · `tab:adapters:hash-guide-blake3-vectors` The record carries six ordinary-mode vectors in this order, with input octet at index `i` equal to `i mod 251`. The expected values are the first 32 bytes from upstream `test_vectors.json` revision `282d06646f0f47d90091e3413d0be2ba5bee3b1e`; four `ordinary_vectors.rs` tests cover the six vectors (`rule:composition:hash-test-vectors`), (`verif:adapters:hash`).

|Input octets|Expected 32 bytes, hexadecimal|
|------------|------------------------------|
|0|`af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262`|
|1|`2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213`|
|1024|`42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7`|
|1025|`d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444`|
|2048|`e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a`|
|2049|`5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030`|

**Algorithm (Start)** · `alg:adapters:hash-guide-start` Naming resolves support before this call. The adapter checks admission tags, selected identity, required keys and roster in the serial order of (`dec:adapters:admission-check`), then admits the wrapper and initial state roles. That check occurs once in an invocation's order: for a handle that naming resolved it follows the selected algorithm entry, and start does not charge it again; a session started directly from a record performs it first (`dec:adapters:operation-order`), (`dec:composition:naming-logical-lookups`). BLAKE3 initialization has estimate (2,10,0), exactly 30 W, after the three capacity requests of 20 W each for 128, 512 and 32 bytes. A refused admission calls no backend and debits nothing. Built-in quote preparation is included; no meter or counter-backing action is added (`alg:adapters:blake3-write`), (`dec:adapters:hash-resources`), (`dec:execution:account-admission-spend`).

**Algorithm (Write)** · `alg:adapters:hash-guide-write` A requested logical write is split at offsets 0, 1024, 2048 and so on. Admit dispatch and the first block together at estimate (6,0,0), 60 W; each later block has (4,0,0), 40 W. An explicit empty write has one first block, 60 W. Before a block raising `h`, admit the full replacement chaining array at `20*B(32*(h+1))` W and a copy of the prior array at `20*B(32*(h_old+1))` W. The block's backend call follows admission. A selected fixed cancellation check is 10 W and occurs only between two logical blocks of a write, before any capacity request or copy for the next one, so neither the first block nor an explicit empty write has a check; a true result records `Cancelled` and retains the paid prefix without a digest. A failure prevents later productive actions in this serial session; prescribed speculative actions retain their charges under (`dec:execution:account-speculative-accounting`) (`alg:adapters:blake3-write`), (`dec:adapters:hash-resources`), (`dec:adapters:finite-actions`).

**Algorithm (Finish)** · `alg:adapters:hash-guide-finish` For exact total n, set `h = ceil(log2(max(1, ceil(n/1024))))`. First request 128 bytes of scratch at 20 W. Admit finish once at estimate (4+2h,0,0), exactly `40+20h` W, then consume the state for final reduction. The formula includes backend reads; no second pass or meter action is charged. Check the returned width once as a data-natural comparison at `20*B(max(a,b))` W, where a and b are the `logical_octet_count` of the returned and declared widths; naming's declared returned-width check is this same action, not an added wrapper check. A wrong width is `AdapterContractViolation` with no published digest. After a successful width check, request exactly d resident digest octets at `20*B(d)` W before constructing the result. The returned digest retains that capacity evidence; only a requested copy acquires and copies its octets again. Plain BLAKE3 scratch and state disposal is included in their acquisition (`alg:adapters:blake3-finish`), (`dec:adapters:hash-resources`), (`dec:composition:naming-action-boundaries`), (`dec:execution:account-natural-costs`).

**Argument (Finite hash actions)** · `arg:adapters:hash-guide-finite-bound` Initialization has a fixed finite path; each BLAKE3 write block visits at most 1,024 input octets and h+1 tree carries, and finish visits at most h+1 chaining values. Built-in quote preparation traverses its finite roster and exact operands without recursive quote calls. A fixed cancellation check is one flag read and branch; a supplied cancellation hook needs its own declared finite estimate. These are input-derived work bounds, not added charges or a hidden maximum input length. A supplied hash interior instead needs its selected finite-cost warrant and own real-close bound where applicable (`dec:adapters:finite-actions`), (`dec:adapters:hash-resources`), (`def:execution:account-supplied-action`).

**Algorithm (Supplied route)** · `alg:adapters:hash-guide-supplied` A supplied algorithm uses its own selected formula, finite-work warrant, workspace and any real close contract. `admit_supplied` validates the declaration without invoking callbacks; later operations quote checked logical block length, state extent and exact aggregate total. The supplied roster lists algorithm-specific roles only and may be empty: the wrapper supplies its shared 128-octet session role first at start and its d-octet digest role last at finish, each once, and no supplied role name stands for either (`dec:adapters:hash-resources`). An atomic call declares its whole ordered resource roster before backing; an incremental call uses selected-lane scoped permits. A supplied declaration that claims the library-only form or class is `Unsupported` at its tag, without evaluating a formula or comparing a roster (`sig:adapters:custom-hash`), (`dec:adapters:hash-cost-binding`), (`def:execution:account-supplied-action`).

**Table (BLAKE3 worked trace)** · `tab:adapters:hash-guide-worked-trace` These serial traces include BLAKE3's resource acquisitions, array copy and one returned-width comparison, and exclude support lookup, record validation, supplied quote, cancellation and external delivery. Start costs `20+20+20+30=90` W and requests `128+512+32=672` resident logical bytes. Finish at h=0 costs `20+40+20+20=100` W; at h=1 it costs `20+60+20+20=120` W, in order scratch, reduction, 32-versus-32 width comparison, then digest capacity. Raising h from 0 to 1 costs `20` W for the complete 64-byte replacement and `20` W to copy 32 bytes. Record validation has its own total: a supplied declaration with exactly the five hash keys and r algorithm roles costs `2600+20r` W to construct, that is 160 for the tags, 1,600 for the operation list, 820 for the required keys, 20 for the output width and 20 for each role; `admit_blake3` has three roles and costs 2,660 W. None of these prices depends on physical backing (`dec:adapters:hash-resources`), (`dec:adapters:admission-check`), (`dec:composition:naming-action-boundaries`), (`ex:adapters:hash-partition`).

|Requested writes|Serial W trace|Total W|Cumulative resident requests|
|----------------|--------------|-------|----------------------------|
|No write|start 90, finish and width check 100|190|832 bytes|
|One explicit empty write|start 90, write 60, finish and width check 100|250|832 bytes|
|One 1,024-octet write|start 90, write 60, finish and width check 100|250|832 bytes|
|One 1,025-octet write|start 90, first block 60, replacement 20, copy 20, second block 40, finish and width check 120|350|896 bytes|
|Two writes of 1,024 and 1 octet|start 90, first write 60, replacement 20, copy 20, second write 60, finish and width check 120|370|896 bytes|

## Accounting and lifetime · `sec:adapters:hash-guide-accounting`

**Argument (One account and stop)** · `arg:adapters:hash-guide-accounting` Start, requested writes and finish form a prescribed serial trace. A fork exists only when the enclosing question declares one; child and continuation calls use their selected lanes and parallel envelopes, with the serial trace inside each lane. The charge is determined by the selected cost admission and logical operands, never the machine, poll, host delivery, physical page or cache. Prescribed actions are charged; an implementation may carry out, skip or abandon speculative work if the specified answer and account remain the same. A fixed digest may be handed over as content before the final accounting outcome and total, which are stated once at the end (`dec:execution:account-operation-traces`), (`dec:execution:account-parallel-envelopes`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

**Argument (Close and drop)** · `arg:adapters:hash-guide-close` BLAKE3 wrapper, state, array, scratch and digest are plain memory with disposal included in acquisition; they have no prepaid release actions or closing lease. A custom algorithm's actual external or semantic close follows its admitted finite contract and reservation-occurrence checkpoints, retaining the owner on pending or failed settlement. Close performs no productive write or finish. A returned plain digest needs no account loan for disposal; a result promising reserved transfer retains its original reservation proof. Unresolved: concrete retained-owner lifetime and owned-promotion provider evidence for real obligations. Settles with (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`). (`dec:execution:account-cleanup-reservation`), (`dec:execution:account-retained-binding`).

**Caveat (No detached work)** · `cav:adapters:hash-guide-suspension` The synchronous byte callbacks return before the adapter reports completion and borrow no input afterward. An opaque call without a returned signal cannot supply a digest or release signal. Logical write interruption occurs between blocks; a detached supplied operation requires a different admitted contract (`cav:adapters:suspension`), (`def:adapters:execution-forms`).

## Controls and verification · `sec:adapters:hash-guide-controls`

**Table (Trace and assertion sites)** · `tab:adapters:hash-guide-trace` Controls compare the prescribed trace and returned results under (`verif:adapters:hash`); they do not prove arbitrary supplier interiors or backend qualification.

|Boundary|Valid and failing control|
|--------|-------------------------|
|Admission|A complete supplied warrant admits without a backend call; a missing field returns `EvidenceUnavailable`, and a present incompatible tag returns `Unsupported` at the first failing field.|
|Blocks|One 1,025-octet requested write charges 60 then 40 W; a one-short block admission calls no backend for that block.|
|Cancellation|A fixed selected check costs 10 W between two blocks; false completes every block, and true after the first block calls no second block and returns no digest.|
|Finish|A declared-width result succeeds; a wrong returned width is `AdapterContractViolation` in debug and release.|
|Closing|Plain BLAKE3 disposal has no lease; a supplied real close uses only prepaid authority and retains a failed owner.|

**Table (Minimal path to case)** · `tab:adapters:hash-guide-cases` Expected digests come from independently published vectors, never from the product under test. The rows to implement are inline tests of `packages/document/src/adapters/hashing.rs`; their W literals are for BLAKE3 on an account that pays only the session of (`tab:adapters:hash-guide-worked-trace`). No injected allocation fault is an account result (`verif:adapters:hash`), (`dec:testing:design-hash-controls`), (`rule:testing:independent-expectations`), (`dec:adapters:host-backing`).

|Case|Input and expected identity|Observed boundary|State|
|----|---------------------------|-----------------|-----|
|Ordinary vectors; `packages/hash/tests/ordinary_vectors.rs`|The six inputs and literals of (`tab:adapters:hash-guide-blake3-vectors`)|Direct byte-protocol digests across whole, split and empty writes|Present|
|Supplied admission; inline tests and `packages/document/tests/public_supplier.rs`|A complete declaration; a missing tag or required key; an incompatible cost identity or class; disordered keys; a width other than `A::OUTPUT_LEN`|The first failing field in check order selects the class, no callback runs, and an earlier stop keeps its cause|Present|
|Block refusal|One 1,025-octet write under a 229-W ceiling|190 W spent, the second block refused as exhaustion, one backend update, no finish and no digest|To implement|
|Cancellation|1,025 octets with a `Cancellation` that reports true after the first block|One 10-W check between the blocks with 160 W spent, no array request or copy, no second block, `Cancelled` and no digest|To implement|
|Distinct length|The algorithm of (`def:adapters:hash-guide-test-algorithm`) with its three vectors, and its neighbour declaring length 9|The three 8-octet digests; for the neighbour, `AdapterContractViolation` after one finish and before any digest request|To implement|
|Erased handles|One table holding the 32-octet BLAKE3 entry and the 8-octet test entry|Each handle starts a fresh session and returns its own literal, with no width or backend substitution|To implement|
|Typed and erased parity|One declaration and one write sequence through both forms|Equal totals and equal requests, with one 128-logical-byte wrapper role|To implement|
|Missing or understated admission|`HashCosts::Unevidenced`; then a supplied call that attempts more than its admission under an ample allowance|`EvidenceUnavailable` before any backend start; `AdapterContractViolation`, not exhaustion|To implement|
|Allowances|One 1,025-octet write at ceilings of 0, 349 and 350 W and unbounded|The first request refused with nothing spent; the digest request refused with 330 W spent; completion at 350 W under the last two|To implement|
|Equal question|The 1,025-octet write under varied host fragments and backing; then writes of 1,024 and 1 octet|350 W and one refusal prefix for every realization of the first; 370 W for the second|To implement|
|Request refusal|A supplied role whose admitted extent the host request interface cannot express|`HostResourceFailure` with `RequestLayout`, before any allocation|To implement|
|Finite ending|A required action that reaches its finite bound|`ActionEnded`, neither exhaustion nor a digest; later calls return it without advancement or another settlement|Awaits the admitted-action handle of (`open:execution:account-speculative-capability`)|

**Requirement (Support contract)** · `req:adapters:hash-guide-support` `packages/document/src/test_support/hash_admission.rs` owns the admitted call recorder and the non-32-byte witness, selected by `hash-protocol,test-support`; it holds the witness and a start count, and the recorder awaits the session. Recorded `Site` values have owner `pn-document`, operation `hash` and the points `start`, `write-block`, `finish` and `close`; a point is its admission's static phase, retained unchanged with the start and outcome, and each full site counts its occurrences from one (`def:testing:design-events`), (`dec:execution:account-external-sites`). The account probe records logical admission and start sites and actual returned adapter outcomes; `events()` copies a trace fallibly, and overflow is not an empty trace. The common account seam has no allocation-fault plan or prepared counter-storage observation. The test-local algorithms in `packages/hash/tests/protocol.rs` and `ordinary_vectors.rs` use no exported `pn-hash` support module or feature (`dec:testing:design-hash-controls`), (`sig:execution:account-recorder-interface`).

**Verification (Commands and evidence)** · `verif:adapters:hash-guide-checks` `ci/check.sh` selects `test-hash-options` for the six ordinary BLAKE3 vector tests and the independent byte-protocol controls; that selection does not run a `pn-hash` release test. `test-document-hash-support` and `test-document-hash-support-release` select the inline document controls with `hash-protocol,test-support`, `test-document-hash-blake3` and `test-document-hash-blake3-release` select them with `blake3,test-support`, and `test-document-hash-supplier` selects the separate supplier crate with `hash-protocol`. Inline session controls join those selections with their code. A passing vector test establishes those bytes on the tested path, not backend resource, finite-domain or disposal qualification. No command is claimed as executed by this guide (`verif:composition:naming-entry`), (`crit:adapters:readiness`).

## Integration requests · `sec:adapters:hash-guide-integration`

**Caveat (Output dispatch join)** · `cav:adapters:hash-guide-output-dispatch` A requested output session orders begin, append, prescribed flush and finish as effects, each with a separate 20-W dispatch; a real close uses a prepaid 20-W control action. Byte append also charges 100 W per logical 1,024-octet block, with one block for an explicit empty write. The operation that opens the session selects a synchronous or a dependency mode for each phase; a dependency phase adds one suspension and, when its result can be consumed, one resumption, at 20 W each (`cav:adapters:suspension`). The hash session itself invokes none of those output operations, and its own synchronous calls have no dependency site (`dec:composition:naming-action-boundaries`), (`dec:adapters:output-session`), (`tab:execution:account-primitive-charges`).

**Requirement (Document package owner)** · `req:adapters:hash-guide-document` The shared `adapters` parent exports `hashing` under `hash-protocol`. The public borrowing supplier route works without `blake3`; `blake3` adds the library record and its public route `admit_blake3`. The test support root declares the document-owned hash leaf. Publication and naming call sites use the admitted session once their reading integration is supplied, with no second bridge or account. The source exposes the carrier and the supplier constructor but has neither the library route nor a productive session (`impl:adapters:production`), (`dec:composition:naming-blake3-feature`).

**Requirement (Hash package owner)** · `req:adapters:hash-guide-hash` `pn-hash` exports the two byte traits without a feature and its ordinary BLAKE3 selection under `blake3`. Six independent ordinary-mode vectors, including 1,024 and 1,025 octets, are present in `packages/hash/tests/ordinary_vectors.rs`. The package introduces no document account or second production algorithm (`dec:composition:naming-owners`), (`verif:adapters:hash`).

**Requirement (Repository integration)** · `req:adapters:hash-guide-repository` The testing index and `ci/check.sh` select controls where their code and features exist. A selected test is evidence only for the case it executes; code, guide and backend qualification have separate readiness records (`rule:testing:test-file-index`), (`crit:adapters:readiness`).

## Compatibility and open conditions · `sec:adapters:hash-guide-open`

**Argument (Compatibility)** · `arg:adapters:hash-guide-compatibility` The legacy 32-byte `Hasher` route retains its limited meaning. The admitted route identifies ordinary BLAKE3 independently of its cost edition and adds no naming procedure or CBOR carrier. Library-assigned editions are zero before stable; from stable, changing an assigned meaning requires a new identifier or edition as applicable (`dec:transport:stable-identities`), (`dec:adapters:edition-domains`).

**Argument (Account join)** · `arg:adapters:hash-guide-account-join` All hash work uses one selected account through `&Lane<'_>`. BLAKE3 state and digest custody are plain memory with included disposal; only a supplied real close retains a lease. An allowance refusal stops productive work under that account, while independent operational stops retain their distinct causes (`dec:execution:account-shared-borrow`), (`dec:execution:account-cleanup-reservation`), (`inv:execution:action-accounting-depends-only-on-the-accounted-question`).

**Argument (Algorithm join)** · `arg:adapters:hash-guide-algorithm-join` `ByteAlgorithm` and `ByteHashState` supply the typed calls behind the admitted record. Naming supplies the complete subject and reading, then lends its selected handle into the single adapter. Unresolved: concrete borrowed and owned whole-subject integration evidence. Settles with (`open:composition:naming-integration`). (`dec:adapters:hash-entry`), (`dec:composition:naming-support`).

**Open Question (Backend and supplier qualification)** · `open:adapters:hash-guide-evidence` Unresolved: selected BLAKE3 finite-path, resource, disposal and semantic qualification. Settles with (`open:adapters:backend-qualification`). Unresolved: each offered supplier's finite-cost and semantic warrant. Settles with (`open:adapters:supplier-evidence`). Neither vector agreement nor a widened wrapper establishes the backend's aggregate-input domain (`crit:adapters:readiness`).

**Caveat (Further evidence)** · `cav:adapters:hash-guide-backlog` Partition enumeration across empty writes and both sides of 1,024-octet boundaries is deferred document adapter evidence. Six direct ordinary BLAKE3 vectors are present; admitted session refusal, cancellation and retention controls await the session. A backend revision or a partition disagreement triggers further direct protocol evidence (`def:testing:deferred-test`), (`verif:adapters:hash`).

**Verification (Scope)** · `verif:adapters:hash-guide-examination` The guide fixes the selected adapter contract; code and backend qualification require their own evidence. The library BLAKE3 form binds its formula and roster implicitly, while its source-path qualification remains open (`crit:adapters:readiness`), (`dec:adapters:hash-cost-binding`), (`open:adapters:backend-qualification`).
