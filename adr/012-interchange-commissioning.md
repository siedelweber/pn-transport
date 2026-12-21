**Record (Interchange commissioning)** · `rec:xchg:commissioning-record` Status: accepted. Scope: The pn-interchange commissioning and its implementation obligations. Depends on: (`rec:interchange:decision`). Does not establish: Implementation readiness establishes no external consumer or namespace allocation.

# The Interchange Crate — Commissioning · `rec:xchg:commissioning`

**Explanation (Commissioning, Context 1)** · `expl:xchg:commissioning-context-1` *Commissioning. The point at which the crate is a workspace member other code may depend on, with its checks in the pipeline and its cost measured.* (`rec:xchg:commissioning`).

**Explanation (Commissioning, Context 2)** · `expl:xchg:commissioning-context-2` `pn-interchange` completed its registry and acceptance surface and its audit in the third record. This note commissions it: it states what the crate is ready for, how it is checked, what it costs, and the two recorded resource and parser questions (`rec:xchg:commissioning`).

## Readiness · `sec:xchg:commissioning-readiness`

**Explanation (Commissioning Readiness, Context 1)** · `expl:xchg:commissioning-readiness-context-1` The crate implements the interchange conventions end to end — the deterministic CBOR data language, the envelope, namespace labels, versions, the CDDL description language with the defined evaluable operator subset, satisfaction, the registry, and acceptance. The audit confirmed the canonical core sound under 6-million-input decode fuzzing and exhaustive half-precision-float checking, and its correctness findings are fixed. It is ready to be depended upon by a first consumer — a package carrying interchange documents. Consumer obligations remain those of (`sig:xchg:consumers`). A consumer should read the dispositions of two caveats: the memory-amplification disclosure (decoder memory amplification) and the parser DoS on hostile theory text (exponential parser backtracking), both in [audit](011-interchange-audit.md) (`sec:xchg:commissioning-readiness`).

**Explanation (Commissioning Readiness, Context 2)** · `expl:xchg:commissioning-readiness-context-2` No real consumer exists yet; the crate is commissioned as ready, not as consumed. When a package consumes it, that integration is the commissioning's confirmation, and any integration friction it surfaces returns here (`sec:xchg:commissioning-readiness`).

## Checks · `sec:xchg:commissioning-checks`

**Procedure (Commissioning checks)** · `alg:xchg:commissioning-checks` The crate is a pn-transport workspace member at the selected revision, so its producer entry covers its formatting, Clippy under producer workspace lints, build and retained tests; the peer-network-rs verification entry (`[PEERNETWORK-gate:foundation:verification]`) covers its consumers; the historical suite contained 668 tests. Fuzzing is outside the gate because it requires cargo-fuzz and has open-ended runtime: from the selected producer checkout at `packages/interchange/fuzz`, run `bash seed.sh`, then `cargo +nightly fuzz run decode_canonical -- -max_total_time=60`, repeating for `cddl_parse` and `accept_document`. Run it at audit boundaries and before releases (`sec:xchg:commissioning-checks`).

**Procedure (Campaign commissioning)** · `alg:practice:campaign-commissioning` Keep commissioned campaigns outside the recurring minimal suite. Apply (`tab:practice:campaign-commissioning`) while retaining required compilation, correctness and conformance checks. Preserve corpus seed mapping when changing preparation mechanisms. Record broader benchmark scenarios through risk-backed deferral rather than silently dropping their risks or making broad expansion a first-build prerequisite. Separate campaign commissioning from ordinary test selection so retained evidence is neither lost nor replaced by an unbounded campaign requirement (`[PRACTICE-rule:practice:completion-record]`).

**Table (Campaign commissioning)** · `tab:practice:campaign-commissioning` These duties govern preparation, commissioning and retained evidence without fixing a target-name inventory.

|Activity|Duty|
|--------|----|
|Corpus preparation|Prepare the seed corpus through the entry's corpus step, preserving the seed mapping.|
|Commissioned fuzz campaigns|At the audit/release commissioning boundary, run each fuzz target of the detached fuzz package for 60 seconds, measured independently.|
|Campaign tooling|Admit cargo-fuzz for commissioned execution rather than treating it as a built-in Cargo subcommand or an ordinary unit-test installation prerequisite.|
|Benchmark workloads|Retain shared workload correctness mirrors with compilation and correctness checks. Record broad benchmark expansion in the risk-backed backlog. Do not adopt foreign performance thresholds from reference examples.|
|Mutation commissioning|Do not commission a whole mutation campaign as a prerequisite to the first build-out. Preserve required invariant controls and independent expected outputs.|

## Budget · `sec:xchg:commissioning-budget`

**Report (Commissioning budget)** · `rep:xchg:commissioning-budget` Measured 2026-08-21 in the original development environment (debug build): the full interchange test suite ran in **~5 s warm** (~15 s cold, the difference being doc-test compilation), of which the property tests took under a second. This historical figure remains comparison data. Measured 2026-10-22 by the peer-network-rs gate on its compute node: all 671 interchange tests, including doc tests, passed in **12.571484 s** in the recorded entry’s test command using its dedicated Cargo target (debug build; the initial gate includes test compilation). A regression in recurring test cost — a property case-count raised without notice, a new expensive test — is a finding, not a cost to absorb. The fuzz invocation’s budget is its `-max_total_time` (60 s per target as run in the audit), set by the invoker (`sec:xchg:commissioning-budget`).

## Transport byte curve · `sec:workload:codec-bytes`

**Record (Transport byte curve)** · `rec:workload:codec-bytes` The byte grid compares strict canonical byte strings with allowed indefinite transport strings over equal payloads. Empty chunks remain legal and are included. Each transport operation receives explicit input, allocation, item, depth, nesting and work limits from the experiment recipe. The decoder's reservation counter explains requested allocation work; it is not a general allocator or peak-memory measurement.

**Explanation (Transport byte curve recipe)** · `expl:workload:codec-bytes-recipe` The experiment recipe is [`transport_workloads::input`](../packages/interchange/tests/support/transport_workloads.rs#L3), with [limits](../packages/interchange/tests/support/transport_workloads.rs#L17-L24); [`workload-transport.rs`](../packages/interchange/benches/workload-transport.rs#L16) uses it for the [strict and chunked operations](../packages/interchange/benches/workload-transport.rs#L29-L32) (`rec:workload:codec-bytes`).

## Non-blocking resource and parser questions · `sec:xchg:commissioning-open-against-the-crate-owner-decisions-non-blocking`

**Explanation (Non-blocking resource and parser questions, Context 1)** · `expl:xchg:commissioning-open-against-the-crate-owner-decisions-non-blocking-context-1` The following list preserves the commissioning-stage resource and parser questions. The later close-out in [the audit](011-interchange-audit.md) records exponential parser backtracking as fixed by single-token lookahead and decoder memory amplification as a documented linear memory bound; its remaining alias-depth under-matching tradeoff stays visible there (`sec:xchg:commissioning-open-against-the-crate-owner-decisions-non-blocking`).

**Listing (Open commissioning decisions)** · `listing:xchg:commissioning-open-against-the-crate-owner-decisions-non-blocking-context-1-display-1` The list preserves the commissioning questions and their later dispositions under (`expl:xchg:commissioning-open-against-the-crate-owner-decisions-non-blocking-context-1`).

- **decoder memory amplification** — the ~48× memory amplification inherent to the no-nesting-bound policy: documented-as-is or capped, a change to the restricted implementation's resource contract, which the allowance and exhaustion duties govern (`[DESIGN-rule:execution:caller-allowance-and-fallback]`), (`[DESIGN-rule:execution:counted-library-work]`), (`[DESIGN-rule:execution:no-calls-after-exhaustion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`).
- **exponential parser backtracking** — the exponential-backtracking parser DoS: a reviewed parser refactor (lookahead instead of rewind-and-reparse).
- The **open-companion cut** change is implemented: a required-member cut remains a property of the member, not of the wildcard closure.

## Process note · `sec:xchg:commissioning-process-note`

**Explanation (Commissioning Process Note, Context 1)** · `expl:xchg:commissioning-process-note-context-1` The four records separate requirements, implementation decisions, adversarial findings and readiness evidence. Deferred design hazards remain explicit audit obligations, and the audit records reproductions and dispositions; the current repository gate verifies the checked implementation. No external workflow is required to interpret these records (`sec:xchg:commissioning-process-note`).
