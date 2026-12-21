**Record (Interchange audit)** · `rec:xchg:audit-record` Status: accepted. Scope: The pn-interchange audit and its implementation obligations. Depends on: (`rec:interchange:decision`). Does not establish: Implementation readiness establishes no external consumer or namespace allocation.

# The Interchange Crate — Audit · `rep:xchg:audit`

**Explanation (Audit, Context 1)** · `expl:xchg:audit-context-1` *Audit. Three independent adversarial reviews of the merged crate, each by a fresh reader, with reproduction of every Critical and Major result.* (`rep:xchg:audit`).

**Explanation (Audit, Context 2)** · `expl:xchg:audit-context-2` The crate completed its registry and acceptance surface. Three independent reviews covered specification conformance, hostile input/API misuse, and design fidelity, documentation truthfulness and code quality. Every Critical and Major below was reproduced before it was recorded. These are historical audit results; the selected pn-transport producer entry supplies current library verification, and the peer-network-rs gate supplies its consumer verification (`rep:xchg:audit`).

## What held · `sec:xchg:audit-what-held`

**Report (Audit outcomes)** · `rep:xchg:audit-what-held` The audit's strongest result is a negative one, and it is where a canonical encoder most needs to be sound. The **canonical CBOR core is correct under hard testing**: a 6-million-input decode fuzz accepted zero non-canonical byte sequences; float shortest-form was checked **exhaustively over all 65 536 half-precision patterns** and over 8 million random doubles with zero round-trip drift and correct NaN canonicalization; every crafted non-canonical vector was refused. Map-key ordering, the §3.8 control operators other than the one bug below, the full Appendix B CDDL grammar, fragment membership, minor inclusion, and acceptance sentence-by-sentence all held. The **label-integrity check on the crate's own documents is clean** — 76 design mints and 16 concept mints, no duplicates, every same-owner citation resolving — an independent confirmation that the labeling discipline the linter will one day enforce already holds here. All ten metatheorem property tests are non-vacuous. The `.regexp` operation budget works through the real `accept()` path: the 761-second pathological pattern is refused in milliseconds and cannot hang a consumer (`sec:xchg:audit-what-held`).

## Findings · `sec:xchg:audit-findings`

**Definition (Audit severity scale)** · `def:xchg:audit-severity` Severity: **Critical** = a wrong result or a crash reachable from safe public API on untrusted input; **Major** = a conformance gap or a robustness hole in a corner; **Minor** = imprecision, a weaker-than-claimed test, or a stale comment (`sec:xchg:audit-findings`).

### Critical · `sec:xchg:audit-critical`

**Listing (Audit Critical Display 1)** · `listing:xchg:audit-critical-display-1` The list records critical findings and their reproductions under (`sec:xchg:audit-critical`).

- **recursive Value-operation overflow — Recursive `Value` derives overflow the stack on hostile input.** `Value`'s derived `Clone`, `PartialEq`, and `Hash` recurse to nesting depth; only `Drop` and `Ord` were made iterative. A ~20 KB byte string of nested single-element arrays decodes fine (the decoder is iterative) and then aborts the process when cloned, hashed, or compared — and `Document::from_canonical_bytes` clones content internally, so the crash is reachable from one safe public call on untrusted bytes. Reproduced: SIGABRT at depth 20 000. (Reproduced.)
- **evaluator/conversion overflow — The evaluator and `Document::to_value` recurse over value depth.** The same root cause on a second path: `accept()`/`satisfies*()` walk a deep document recursively. Resolved by the same iterative treatment as recursive Value-operation overflow, extended to the evaluator's own walk.

### Major · `sec:xchg:audit-major`

**Listing (Audit Major Display 1)** · `listing:xchg:audit-major-display-1` The list records major findings and their reproductions under (`sec:xchg:audit-major`).

- **unsigned .size cap — `uint .size N` rejects every unsigned integer for N ≥ 9.** `cddl/control.rs` caps its probe at `MAX_UINT_SIZE = 8`, so a theory writing `uint .size 9` (or larger) refuses all uints, though RFC 8610 §3.8.1 defines `uint .size N ≡ 0…256**N` — every uint conforms. Under-acceptance of conforming documents; never a false accept, never wrong bytes, which is why it is Major and not Critical. The `MAX_UINT_SIZE` "vacuous" docstring is the mistaken reasoning. (Reproduced.)
- **parser depth overflow — The CDDL recursive-descent parser has no depth guard.** Deeply-nested bracket/paren theory text overflows the stack in `Theory::parse`. Reachable via the public parse entry on untrusted theory text. Reproduced: SIGABRT at parenthesis depth 100 000. (Reproduced.)
- **decoder memory amplification — Memory amplification under the no-nesting-bound policy.** An *n*-byte input forces ~48 *n* bytes of decoder state, linear and uncapped — a design consequence of the deliberate choice of no bound, quantified here at ~48× (the design estimated ~100×, same order). That choice grants no exemption from the allowance and exhaustion duties (`[DESIGN-rule:execution:caller-allowance-and-fallback]`), (`[DESIGN-rule:execution:counted-library-work]`), (`[DESIGN-rule:execution:no-calls-after-exhaustion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`). Not a crash; a resource-use fact a consumer of untrusted bytes must know.
- **public-API documentation gaps — Post-budget public surface is unreconciled in the design.** The op-budget feature added `RegexpError::BudgetExhausted`, `MismatchKind`, and `Mismatch::kind()` to the public API; the design's error-taxonomy sketch still shows the old arms, and the `Restrained` enum with the `Provision`/`ImplicitReach` accessors is public but undocumented in the design. The design preamble promises it fixes "the complete public API surface," so these are genuine unrecorded deviations.

### Minor · `sec:xchg:audit-minor`

**Listing (Audit Minor Display 1)** · `listing:xchg:audit-minor-display-1` The list records minor findings and their limits under (`sec:xchg:audit-minor`).

- **stale comments — Stale test doc comments actively mislead.** `regexp.rs::xsd_whole_string_matching` and `cddl/mod.rs::the_two_label_recognizers_agree` claim in prose to be ignored placeholders the engine "answers wrongly"; both run and pass against the anchored fork (0 ignored suite-wide). Several `.regexp` module comments still describe the pre-fork unanchored behavior. Rated Critical for misleading documentation by one review and Minor in impact: the code is correct, only the prose is false.
- **float-property minimality gap — The float property asserts idempotence, not minimality.** `from_f64(x).to_f64() == x` is a weaker obligation than "the stored form is the shortest"; the exhaustive binary16 vector test covers minimality, but the property is a shadow of its metatheorem.
- **alias-depth under-matching — `REFERENCE_DEPTH`/`PATTERN_DEPTH` = 16 can silently under-match** deeply-aliased bounds in restraint analysis and pattern resolution — a cap that fails toward refusal, not toward a wrong accept.
- **stamp-cloning cost/property coverage — `Registry::stamp` clones content once per binary-search probe**, and the arbitrary-bytes proptest is thin. Both accepted-cost or test-depth notes, not defects.

## Triage · `sec:xchg:audit-triage`

**Explanation (Audit Triage, Context 1)** · `expl:xchg:audit-triage-context-1` The design-consistent fixes under (`sec:xchg:audit-triage`) are:

**Listing (Audit Triage Context 1 Display 1)** · `listing:xchg:audit-triage-context-1-display-1` The list maps findings to the design-consistent repairs under (`expl:xchg:audit-triage-context-1`).

- **recursive Value-operation overflow + evaluator/conversion overflow** — make `Clone`, `PartialEq`, and `Hash` iterative, and the evaluator/`to_value` walks iterative or depth-guarded. This *completes* the pattern (`[PLAN-impl:xchg:iterative-teardown]`) established for `Drop`/`Ord` and which the design already named as a candidate for this phase; it does **not** touch the ratified no-bound nesting policy. Fuzzing follows the fix.
- **unsigned .size cap** — remove the `MAX_UINT_SIZE = 8` cap; probe the full uint range per §3.8.1.
- **parser depth overflow** — a generous documented recursion-depth bound in the parser, returning a located `TheoryError`; standard hand-written-parser practice, distinct from data-language membership.
- **public-API documentation gaps, stale comments, float-property minimality gap** — reconcile the design's API sketches to the shipped surface, sweep the stale comments, strengthen the float property to minimality.

**Explanation (Audit Triage, Context 2)** · `expl:xchg:audit-triage-context-2` Required to prevent known keys falling through to the wildcard: the **open-companion cut** — (`def:interchange:open-companion`) gains a cut on the enumerated keys, so present-but-mistyped known keys fail (`sec:xchg:audit-triage`).

**Explanation (Audit Triage, Context 3)** · `expl:xchg:audit-triage-context-3` Deferred to the audit's own tooling: the three **fuzz targets** (`decode_canonical`, `cddl_parse`, `accept_document`) and a `cargo +nightly fuzz run` invocation, run after the recursive Value-operation, evaluator/conversion and parser depth overflows so the fuzzer explores past the known overflow (`sec:xchg:audit-triage`).

**Explanation (Audit Triage, Context 4)** · `expl:xchg:audit-triage-context-4` The resource-policy question at triage (non-blocking; the close-out below records the disposition) under (`sec:xchg:audit-triage`) is:

**Listing (Audit Triage Context 4 Display 1)** · `listing:xchg:audit-triage-context-4-display-1` The list states the decoder-memory policy choice under (`expl:xchg:audit-triage-context-4`).

- **decoder memory amplification** — the memory-amplification factor is inherent to the no-bound policy. Accepting it (documented) or introducing a size/depth cap changes the accepted depth and resource contract of the restricted implementation, which the allowance and exhaustion duties govern (`[DESIGN-rule:execution:caller-allowance-and-fallback]`), (`[DESIGN-rule:execution:counted-library-work]`), (`[DESIGN-rule:execution:no-calls-after-exhaustion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`). The fixes for the recursive Value-operation and evaluator/conversion overflows remove the *crash* without capping *depth*, so decoder memory amplification stands as a resource-use disclosure either way.

## Disposition (close-out) · `sec:xchg:audit-disposition-close-out`

**Report (Fixed findings)** · `rep:xchg:audit-fixed-findings` The fixes verified on 2026-08-21 under (`sec:xchg:audit-disposition-close-out`) are:

**Listing (Audit Disposition Close Out Context 1 Display 1)** · `listing:xchg:audit-disposition-close-out-context-1-display-1` The list records the fixed findings and their verification under (`rep:xchg:audit-fixed-findings`).

- **recursive Value-operation overflow, evaluator/conversion overflow, unsigned .size cap, parser depth overflow — fixed.** `Value`'s `Clone`/`PartialEq`/`Hash` are iterative (the overflow is gone — a 20 000-deep hostile value clones, hashes, and compares, re-confirmed by reproduction); the evaluator and CDDL parser carry explicit depth bounds returning a verdict or a located error; `uint .size N ≥ 9` admits every uint. The nesting policy is untouched — the walks are iterative, no cap on data depth.
- **stale comments, float-property minimality gap, public-API documentation gaps — fixed** in the companion-cut change: stale comments corrected, the float property strengthened to minimality, the design API sketches reconciled to the shipped surface.
- **Open-companion cut — implemented**: a required-member cut remains a property of the member, not of the wildcard closure.

**Report (Fuzz outcomes)** · `rep:xchg:audit-fuzz-outcomes` Fuzzing (the audit's own tooling, run past the fixed overflow): `decode_canonical` clean over 218 737 runs, `accept_document` clean over 269 047 runs — zero crash artifacts on the two targets where a crash would be a finding. `cddl_parse` timed out exactly on the parser DoS below, as expected; no other timeout or crash (`sec:xchg:audit-disposition-close-out`).

**Report (Exponential-time parser backtracking)** · `rep:xchg:parser-backtracking-disposition` Exponential-time backtracking in the CDDL parser (Major, DoS). The member key-vs-value double-parse (rewind-and-reparse) is 2^depth on nested arrays, maps, and inline groups: measured 1.8 s at nesting depth 20, a timeout past ~26, a hang at ~40. Reachable from `Theory::parse` on hostile theory text — which is *acquired* (a reader's deliberate choice), not arbitrary untrusted input, so the exposure is narrower than the decoder's, hence Major not Critical. The depth guard (128) does not help; the blowup is below it. **Fixed**: the parser now parses each member's leading `type1` once and decides key-versus-value by a single token of lookahead (`memberkey` deleted; `ty_from_first` resumes the value's `/`-choices from the already-parsed type), so no span is ever reparsed. Behavior is unchanged — the print∘parse fixed-point tests confirm the syntax tree is identical — and the exponential is gone: arrays, maps, and inline groups at nesting depth 30 and 40 parse in microseconds (was ~1 hour at depth 30), reproduced against the fixed crate. One adjacent reparse survives in `grpent_body` (the inline-group fallback), but with `member` now failing fast it is not exponential in practice (depth-40 groups: ~100 µs); recorded as an observation, not a live finding.

**Explanation (Audit Disposition Close Out, Context 3)** · `expl:xchg:audit-disposition-close-out-context-3` Resource-policy disposition (non-blocking): **decoder memory amplification** — the ~48× memory amplification, **documented as an accepted bound** in the design and the decoder rustdoc because the no-bound policy requires consumers to bound accepted input bytes; a cap remains available if a deployment needs one. Remaining open: **alias-depth under-matching** (Minor) — rule-reference following stops at depth 16, so a bound reached through 17+ single-alias hops silently under-matches; it fails toward refusal, not toward a wrong accept, and awaits either a raised limit or a documented conformance-trade note (`sec:xchg:audit-disposition-close-out`).

## Gate · `sec:xchg:audit-gate`

**Report (Audit closure)** · `rep:xchg:audit-closure` The audit is closed: every Critical and Major is fixed or recorded with its resource-policy justification, the fuzz invocation ran clean past the fixed overflow on its two crash-relevant targets, and each finding's disposition is named above. Commissioning — [commissioning](012-interchange-commissioning.md) — follows (`sec:xchg:audit-gate`).
