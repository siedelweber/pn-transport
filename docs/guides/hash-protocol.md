# Independent algorithm protocol · `guide:composition:hash-protocol`

## Identity and boundary · `sec:composition:hash-guide-boundary`

**Argument (Independent bytes)** · `arg:composition:hash-guide-boundary` `pn-hash` supplies an independent byte algorithm protocol: one identifier denotes one deterministic byte function with one fixed digest length. `pn-document` owns admission, accounting, naming readings and result meaning (`dec:composition:naming-owners`), (`rule:composition:minimal-hashing-contract`).

**Observation (Existing route)** · `obs:composition:hash-guide-source` Legacy `pn_hash::Hasher::finish(&self) -> [u8; 32]` and `pn_document::NameRecipe` retain their limited routes. The public byte traits and ordinary BLAKE3 state below are present in `pn-hash`; they have consuming finish and declared width (`obs:composition:naming-source`), (`dec:composition:naming-migration`).

## Interface contract · `sec:composition:hash-guide-interface`

**Signature (Public byte algorithm)** · `sig:composition:hash-guide-byte-algorithm` `pn_hash::{ByteAlgorithm, ByteHashState}` are public without a feature gate. Neither requires `Send`, `Sync`, `Clone` or `Default`. The complete public signatures are fixed by (`listing:composition:naming-byte-protocol`), and the associated output storage permits an outside algorithm with a fixed width other than 32.

```rust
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

**Argument (State and failure ownership)** · `arg:composition:hash-guide-state` `start` creates a fresh independent state. Successful writes append their exact slices; an empty write changes no digest input. A failed write cannot yield a valid complete reading. Consuming finish permits neither replay after failure nor repeated free finalization after success. The byte traits carry no account, closing or cancellation method; ordinary memory disposal is included in its creation at the admitted caller boundary, while a supplier's real close must be declared there (`dec:composition:naming-hash-state`), (`dec:composition:naming-hash-account`), (`dec:execution:account-cleanup-reservation`).

**Signature (Supplied ordinary BLAKE3)** · `sig:composition:hash-guide-blake3` Under `blake3`, public `Blake3Algorithm` selects ordinary unkeyed BLAKE3 and public `Blake3State` has private backend state. `Blake3Algorithm` has `Digest = [u8; 32]`, `Error = core::convert::Infallible`, `ID = "io.github.siedelweber.pntransport.blake332"` and `OUTPUT_LEN = 32`; the result is the first 32 BLAKE3 output bytes, independent of write partitioning. The concrete public names and error mapping are frozen by this guide under (`def:composition:naming-algorithm`), (`impl:composition:naming-algorithm-change`).

```rust
#[derive(Debug)]
pub struct Blake3Algorithm;
pub struct Blake3State { state: blake3::Hasher }
impl core::fmt::Debug for Blake3State {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.write_str("Blake3State")
    }
}
impl ByteAlgorithm for Blake3Algorithm {
    type Digest = [u8; 32];
    type Error = core::convert::Infallible;
    type State = Blake3State;
    const ID: &'static str = "io.github.siedelweber.pntransport.blake332";
    const OUTPUT_LEN: usize = 32;
    fn start() -> Result<Self::State, Self::Error> {
        Ok(Blake3State { state: blake3::Hasher::new() })
    }
}
impl ByteHashState for Blake3State {
    type Digest = [u8; 32];
    type Error = core::convert::Infallible;
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.state.update(bytes);
        Ok(())
    }
    fn finish(self) -> Result<Self::Digest, Self::Error> {
        Ok(*self.state.finalize().as_bytes())
    }
}
```

**Argument (Outside implementations)** · `arg:composition:hash-guide-outside` An outside implementation declares its own immutable ID, digest width, error and state. `OUTPUT_LEN` describes a single result, not an aggregate-input limit. A returned width other than that declaration is an adapter contract violation when checked by the admitted caller. Implementing the byte traits alone establishes neither a finite cost warrant nor backend qualification for naming (`req:practice:outside-hasher`), (`sig:adapters:custom-hash`).

**Signature (Consumed account surface)** · `sig:composition:hash-guide-account-core` `pn_cbor_serde::account` supplies exact `Count`, `PrimitiveCost`, `HeldQuote`, `Context`, `Lane`, `LaneIdentity`, `Permit`, `AtomicResource`, `AtomicPermit`, `AtomicWorkspace`, `RetainedReservation`, `ClosingLease`, borrowed `Stop` and `OperationFailure`. `LaneAccount::root` or `OwnedAccount::root_lane` gives a serial root its lane; nested and forked productive calls pass their selected `&Lane<'_>`. `Context` remains setup, observation and the serial substrate. `FailureClass` includes `Exhausted`, `Malformed`, `Nonconforming`, `Unsupported`, `EvidenceUnavailable`, `AdapterContractViolation`, `HostResourceFailure`, `Source`, `Storage`, `Cancelled` and `ActionEnded`. `Permit::start` spends admitted non-work quantities; full work is committed at admission and a refusal debits nothing. A closing quote is a `HeldQuote`, which has no depth; plain memory disposal needs no closing lease (`sec:execution:account-concrete-interface`), (`listing:execution:account-capability-types`), (`dec:execution:account-admission-spend`), (`dec:execution:account-cleanup-reservation`). Unresolved: the admitted-action handle that issues the identity of a required hash action's finite ending, and the action-local stop and account-only completion for discardable hash work. Settles with (`open:execution:account-speculative-capability`).

**Signature (Consumed test recorder)** · `sig:composition:hash-guide-recorder` `pn_cbor_serde::test_support::AccountProbe` attaches to a mutable `Context` during setup, then provides fallible owned snapshots and event copies; productive calls use the selected lane. `SetupFailureKind` includes deterministic request-interface refusal but no injected allocation-fault plan. The probe creates no second account, and a failed event copy cannot stand for an empty trace (`sig:execution:account-recorder-interface`), (`sig:testing:shared-account`).

**Signature (Consumed admitted handle)** · `sig:composition:hash-guide-admitted-handle` `pn_document::adapters::hashing` owns a public borrowing `AdmittedHashAlgorithm<'entry>` handle with private fields, semantic identifier, declared output length and selected cost edition. Public `admit_supplied::<A>(lane, &declaration)` validates an outside typed `HashAdmission` without the BLAKE3 feature, returns `Unsupported` for an incompatible form, `EvidenceUnavailable` for missing evidence or the original account stop, and invokes no byte callback. Under `blake3`, public `admit_blake3(lane)` returns the same handle over the library's static record. Naming support borrows the handle. Productive `start`, `write` and consuming `finish` use the selected lane; a plain digest needs no disposal lease. The public carrier and supplier constructor are present, while `admit_blake3` and the productive session remain to implement (`dec:adapters:hash-entry`), (`sig:adapters:custom-hash`), (`sig:adapters:hash-guide-supplier`), (`sig:adapters:hash-guide-library`).

**Open Question (Document consumers)** · `open:composition:hash-guide-name-join` Naming resolves an admitted handle from `Support` and passes it to a fresh reading; the hash protocol invents no competing checked-subject or candidate type. Unresolved: concrete whole-subject lifetime, cache and transfer evidence in naming and composition. Settles with (`open:composition:naming-integration`). (`dec:composition:naming-support`), (`dec:composition:naming-result-shape`).

**Algorithm (Admitted support lookup)** · `alg:composition:hash-guide-support-trace` Naming preparation visits each procedure, algorithm and profile entry in declaration order at 20 W, validates each identifier in 40-W blocks of at most 1,024 octets, a procedure's own identifier and then its `algorithm_id`, and searches preceding entries for duplicates. Resolution pays one 20-W prepared-use action, then searches procedure, then algorithm, then required profile. The common ordered linear lookup admits a 20-W candidate action before each equality and a 20-W terminal check on a miss; length equality is one data-natural comparison at `20*B(max(a,b))` W, where a and b are the `logical_octet_count` of the two lengths and `B(n)=max(1,ceil(n/1024))` (`def:execution:account-primitive-blocks`), followed for equal lengths by fully admitted compared-key blocks at 20 W each through the first unequal block. After an algorithm hit and before profile search, naming compares the declared and algorithm widths as one data-natural action. A selected hit then checks, before the profile search, the adapter's eight ordered tags, the procedure's `algorithm_id` against the handle's identifier and the required local operation keys. Only directly supplied lengths and finite bounds then receive data-natural comparisons, and roster entries follow with 20-W structural visits. Construction of the handle alone visits each supplied operation declaration at 20 W and validates its key against the allowed lexicographic sequence and its predecessor; resolution does not repeat that walk, because the list cannot have changed. The adapter does not repeat naming's identifier search. These are serial actions; physical indexing changes neither charge nor first refusal (`dec:composition:naming-logical-lookups`), (`dec:execution:account-logical-lookup`), (`dec:adapters:admission-check`), (`dec:execution:account-natural-costs`).

## Behavior and implementation · `sec:composition:hash-guide-implementation`

**Algorithm (Crate root)** · `alg:composition:hash-guide-root` `packages/hash/src/lib.rs` holds the byte traits and exports `Blake3Algorithm` and `Blake3State` under `blake3`, alongside the limited legacy route. The crate has no document, CBOR, account or naming dependency; bare feature selection permits outside trait implementations (`dec:composition:naming-owners`), (`dec:composition:naming-migration`).

**Algorithm (Backend state)** · `alg:composition:hash-guide-backend` `packages/hash/src/backend.rs` constructs a fresh ordinary BLAKE3 hasher, passes each exact slice to `update`, and consumes the state at `finalize`, returning its first 32 output bytes. An explicit empty write reaches the backend method. The ordinary state and digest have plain memory disposal, included in their admitted creation at the caller; backend qualification still requires finite-path and workspace evidence (`def:composition:naming-algorithm`), (`dec:execution:account-cleanup-reservation`), (`dec:adapters:blake3-evidence`).

**Algorithm (Legacy standard adapter)** · `alg:composition:hash-guide-standard` `packages/hash/src/std_adapter.rs` projects the first eight bytes of its legacy 32-byte result to little-endian `u64`. `std::hash::Hasher` requires repeatable `finish(&self)`, so the consuming byte-state method does not replace that route (`dec:composition:naming-migration`).

**Algorithm (Caller join)** · `alg:composition:hash-guide-bridge` The public carrier and constructor in `packages/document/src/adapters/hashing.rs` select one borrowing admitted handle; its productive bridge from typed `ByteAlgorithm` calls remains to implement. `A::ID` and `A::OUTPUT_LEN` name the supplier's semantic warrant; construction checks the record's cost-form kind and directly supplied lengths without invoking callbacks or comparing the algorithm ID with a built-in list. The session owns logical block admission, selected workspace, returned-width checking and any real close. The BLAKE3 record uses `cost_edition: 0`, `HashCosts::Blake3EditionZero`, `Blake3Algorithm` and `Blake3State`. Its formula and roster bind implicitly in the selected library form; plain state disposal adds no release charge. A supplied record retains its own formula and roster, even for the same byte algorithm, and cannot claim the library form or class (`sig:adapters:custom-hash`), (`dec:adapters:hash-cost-binding`), (`dec:adapters:hash-resources`).

**Argument (Charge separation)** · `arg:composition:hash-guide-charge` BLAKE3 initialization has estimate (2,10,0), 30 W. A requested write admits 60 W for its first logical 1,024-octet block, including dispatch, then 40 W for each later block; an explicit empty write costs 60 W. At exact aggregate n, `h=ceil(log2(max(1,ceil(n/1024))))` and finish costs `40+20h` W once. The wrapper, fixed state and initial chaining array request 128, 512 and 32 resident logical bytes, each at 20 W; a raised h requests the full `32*(h+1)` array and copies the prior array at 20 W per 1,024-octet block. Finish requests 128 scratch bytes and d digest bytes, each at `20*B(c)` W. There is no separate total-counter resource, meter or plain release charge. The returned digest retains its session reservation; a requested copy acquires d octets and pays its copy blocks separately. A supplier's own selected formula determines its price, never a width-derived library estimate (`alg:adapters:blake3-write`), (`alg:adapters:blake3-finish`), (`dec:adapters:hash-resources`), (`dec:composition:naming-action-boundaries`).

**Argument (Failure and lifetime)** · `arg:composition:hash-guide-failure` The document session retains its starting `LaneIdentity`, typed state and any real closing authority. Exhaustion is the refused next prescribed admission under a bounded allowance; exact ceiling use alone is not exhaustion. Under the refusing account in all lanes and operations sharing it, only closing actions admitted before refusal and the exhaustion statement remain, while another account is unaffected. An independent operational stop is ActionEnded at the finite library-work bound, a returned host-adapter failure, a supplier's admitted-work violation or a request-only refusal before allocation; failed memory supply has no library outcome. A returned supplier failure keeps its admitted charge; an unreturned call supplies no digest or fabricated return. Explicit cancellation keeps its distinct cause. A serial successor follows the settled prescribed predecessor; an explicitly declared fork supplies child and continuation roles. Prescribed speculative actions are charged, while an implementation may carry them out, skip or abandon them subject to the same specified answer and account. Fixed digest content may be handed over before the final accounting outcome and total, without claiming completion. Plain BLAKE3 memory has no closing obligation; a supplied real close retains its prepaid owner (`inv:execution:action-accounting-depends-only-on-the-accounted-question`), (`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`), (`dec:execution:account-started-failure`), (`dec:execution:account-parallel-envelopes`), (`inv:execution:exhaustion-cannot-masquerade-as-completion`).

## Trace and focused evidence · `sec:composition:hash-guide-evidence`

**Table (Assertions and controls)** · `tab:composition:hash-guide-trace` A passing direct vector test establishes its selected bytes, not backend resource qualification or collision resistance (`rule:composition:hash-test-vectors`), (`verif:composition:hash-guide-selections`).

|Region|Assertion|Control|State|
|------|---------|-------|-----|
|`packages/hash/src/backend.rs`|One ordinary function under one identifier|`ordinary_vectors.rs` compares all 32 octets of six vectors, including 1,024 and 1,025 octets, under `test-hash-options` in `ci/check.sh`; one changed expected octet fails|Present, with no `pn-hash` release run|
|`packages/hash/tests/ordinary_vectors.rs` and `protocol.rs`|Partitions do not change bytes, and a width other than 32 is served|Whole, split, empty-write and fresh states equal the literals; the ungated `outside_width` returns its own width|Present|
|`packages/document/src/adapters/hashing.rs`, constructor|A supplier's declaration is checked without a callback|The inline admission tests and `packages/document/tests/public_supplier.rs`|Present|
|The same file, session|A supplier delivers its declared width|The 8-octet result succeeds; a record declaring length 9 is `AdapterContractViolation` in every profile, with no digest|To implement|
|The same file, session|Backend work follows admission|A funded block calls the backend once; a block one W short calls it zero times|To implement|

**Table (Path to case)** · `tab:composition:hash-guide-cases` The BLAKE3 inputs have byte `i mod 251` at position i, and their literals are the first 32 bytes from upstream `test_vectors.json` revision `282d06646f0f47d90091e3413d0be2ba5bee3b1e`. Constructor tests alone claim no row that awaits the document session (`verif:adapters:hash`).

|Case and path|Input|Expectation|State|
|-------------|-----|-----------|-----|
|`ordinary_empty`, `packages/hash/tests/ordinary_vectors.rs`|0 octets: no write, and one explicit empty write|Both equal the independent literal|Present|
|`ordinary_one`, same path|1 octet: alone, and followed by an empty write|Each equals the independent literal|Present|
|`ordinary_block_edges`, same path|1,024 and 1,025 octets: whole, and in 1,024-octet writes|Each equals its independent literal|Present|
|`ordinary_chunk_edges`, same path|2,048 and 2,049 octets: whole, in 1,024-octet writes followed by an empty write, and in 137-octet writes|Each equals its independent literal|Present|
|`ordinary_authors_vectors`, same path; `dual_hash_traits` and `chunks_and_finish`, `packages/hash/tests/protocol.rs`; both cases of `packages/hash/tests/std_adapter.rs`|The limited legacy route|Retained unchanged: repeatable 32-octet finish and the little-endian `u64` projection|Present|
|`outside_width`, `packages/hash/tests/protocol.rs`|The independent FNV-1a 64 fixture of (`def:adapters:hash-guide-test-algorithm`)|Each digest has width 8 and equals its fixture row|Present|
|`refused_block`, inline in `packages/document/src/adapters/hashing.rs`|1,025 octets with the second block one W short|No second backend update, no finish and no digest|To implement|
|Admitted wrong width, and typed and erased parity, same file|The inputs of (`tab:adapters:hash-guide-cases`)|The boundaries of that table|To implement|

**Verification (Selections)** · `verif:composition:hash-guide-selections` `ci/check.sh` selects bare, BLAKE3 and standard-adapter hash Clippy cases and `test-hash-options` under the gate profile. That test selection executes direct byte-protocol and BLAKE3 vectors; it has no `pn-hash` release selection. `test-document-hash-supplier` selects the separate supplier crate with `hash-protocol`. `test-document-hash-support` and `test-document-hash-blake3`, each with its `-release` form, select the inline document controls with `hash-protocol,test-support` and `blake3,test-support`, and inline session controls join them with their code. The native document batteries do not imply those support selections. A selected control counts only for the test actually executed (`verif:composition:naming-entry`), (`rule:practice:documentation-verification`).

**Open Question (Backend evidence)** · `open:composition:hash-guide-backend` Unresolved: source, finite-path, resource and aggregate-input-domain qualification for the selected BLAKE3 backend. Settles with (`open:adapters:backend-qualification`) and (`open:execution:account-adapter-evidence`). The direct vectors prove function agreement only at their tested inputs (`dec:adapters:blake3-evidence`), (`rule:composition:hash-test-vectors`).

## Integration requests · `sec:composition:hash-guide-integration`

**Requirement (Hash package owner)** · `req:composition:hash-guide-package` `packages/hash/src/lib.rs` exports the byte traits and optional BLAKE3 types, while `packages/hash/Cargo.toml` keeps `default = []`, `blake3 = ["dep:blake3"]` and `std-adapter = []`. The README names ordinary mode, the identifier, 32-byte output, feature selection, outside implementation and separate legacy route, and points to the published input recipe and expected bytes in `tests/ordinary_vectors.rs`. That test file owns six independent BLAKE3 vectors, and `protocol.rs` uses a test-local outside algorithm; `pn-hash` exports no test support module or feature (`dec:composition:naming-owners`), (`dec:testing:design-hash-controls`), (`verif:composition:naming-algorithm-vectors`).

**Requirement (Document package integrator)** · `req:composition:hash-guide-document` `pn_document::adapters::hashing` owns the public typed carriers, borrowing admission constructor, private-field handle and BLAKE3 record under its feature. The library route `admit_blake3`, the productive session and the retained result carriers are its next implementation. `pn-document` forwards `blake3 = ["hash-protocol", "pn-hash/blake3"]`; a supplied implementation needs `hash-protocol` but no BLAKE3 backend. Document test support owns admitted call recording and the non-32-byte witness (`impl:adapters:production`), (`dec:composition:naming-blake3-feature`), (`dec:testing:design-hash-controls`).

**Requirement (Repository and testing integration)** · `req:composition:hash-guide-shared` The testing index lists the direct hash integration tests and document adapter controls with their actual feature selections. Selections in `ci/check.sh` are cited by step name. The shared fixture crate supplies data only, while admitted call recording belongs to document support. A direct vector pass is separate from document session and backend qualification evidence (`dec:testing:design-hash-controls`), (`rule:testing:test-file-index`).

**Requirement (Fixture maintainer)** · `req:composition:hash-guide-fixture` `testing/fixtures/src/names.rs` owns the identifiers `fnv1a64/empty`, `fnv1a64/a`, `fnv1a64/foobar` in that order, all at edition `[0, 0, 0]` and width 8. Their inputs and expected hexadecimal digests are empty/`cbf29ce484222325`, `a`/`af63dc4c8601ec8c`, and `foobar`/`85944171f73967e8`. Their grounds are respectively `empty input leaves the FNV-1a 64-bit offset basis unchanged`, `published FNV-1a 64-bit result for the one-byte input a`, and `published FNV-1a 64-bit result for the six-byte input foobar`. Its source field names IETF `draft-eastlake-fnv` without a revision; the fixture maintainer supplies `draft-eastlake-fnv-00`, Appendix: Test Vectors, before using that field as a pinned independent citation. The hash test-local and document admitted implementations consume the same fixture values without another production algorithm (`def:adapters:hash-guide-test-algorithm`), (`rule:testing:independent-expectations`).

## Compatibility and conditions · `sec:composition:hash-guide-examination`

**Argument (Compatibility and consumers)** · `arg:composition:hash-guide-compatibility` The legacy `Hasher` and `StdHasher` routes keep their limited meanings. The BLAKE3 identifier denotes ordinary unkeyed BLAKE3's first 32 output bytes. From stable, a changed function, mode, width or output convention requires a new identifier; library-assigned admission editions are zero before stable. A bare digest is no name procedure or checked subject (`dec:transport:stable-identities`), (`dec:adapters:edition-domains`).

**Open Question (Provider joins)** · `open:composition:hash-guide-joins` The public byte traits and supplier constructor are present; the document session, retained-owner bindings and selected BLAKE3 evidence remain provider work. Unresolved: each offered supplier's cost and semantic warrant. Settles with (`open:adapters:supplier-evidence`). Unresolved: retained owner implementation evidence. Settles with (`open:execution:account-retained-owner-lifetime`) and (`open:execution:account-owned-promotion`).

**Caveat (Further evidence)** · `cav:composition:hash-guide-backlog` Broad partition enumeration and sustained performance studies are deferred independent-algorithm tests. Six directly sourced vectors check the selected backend's bytes at those lengths and partitions; they do not establish an unbounded input domain or resource qualification. A backend revision, partition disagreement or measured performance claim triggers the respective further evidence (`def:testing:deferred-test`), (`cav:practice:mock-evidence`).

**Verification (Scope)** · `verif:composition:hash-guide-examination` The byte protocol and direct vector tests are present. The admitted document session, its refusal controls and BLAKE3 qualification remain necessary before that caller route is buildable end to end (`crit:adapters:readiness`), (`dec:composition:naming-hash-account`).
