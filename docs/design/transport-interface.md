# Transport interface · `spec:transport:transport-interface-record`

**Document (Scope and grounds)** · `guide:transport:transport-interface-scope` This record distinguishes stable library interface promises, identifier meaning and consumer support policy. Its checks are conformance obligations, not reports of passing tests; current source forks and disabled publication are release work.

## Engine-independent public vocabulary · `sec:transport:transport-interface-engine-independent-public-vocabulary`

**Rule (Engine-independent public vocabulary)** · `rule:compatibility:engine-independent-public-vocabulary` Expose library-owned execution, value and derive contracts that require no execution-implementation internals or conventions and can delegate to another conforming execution implementation without changing consumer declarations. (`[CONCEPT-inv:execution:the-consumer-contract-is-independent-of-the-engine]`), (`[CONCEPT-inv:architecture:rules-can-judge-an-answer-without-execution]`), (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`).

**Verification (Engine-independent public vocabulary conformance)** · `verif:compatibility:engine-independent-public-vocabulary-conformance` Inspect public signatures and derive expansion requirements, then compare representative consumer declarations against alternative implementations of the boundary without requiring identical resolver side effects (`rule:compatibility:engine-independent-public-vocabulary`).

## Stable interface versioning · `sec:transport:transport-interface-stable-interface-versioning`

**Rule (Stable interface versioning)** · `rule:compatibility:stable-interface-versioning` Apply semantic versioning to the public interface from the stable release and make each release's compatibility claim match its exposed signatures and promised behavior (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`).

**Verification (Stable interface versioning conformance)** · `verif:compatibility:stable-interface-versioning-conformance` Compare a release's public contract with the version against which it claims compatibility, including removals and changed behavior, separately from document-format identities and host policy (`rule:compatibility:stable-interface-versioning`).

## One meaning per identifier · `sec:transport:transport-interface-one-meaning-per-identifier`

**Rule (One meaning per identifier)** · `rule:compatibility:one-meaning-per-identifier` From the stable release (`[CONCEPT-dec:transport:stable-identities]`), give any changed meaning a new identifier or edition, whether disclosed or silent, for the name format, faithful record, schema and response bindings, CDDL document, CDDL query document, required contract directive, built-in profile, library algorithm identifiers and fixed forms for built-in scalars and introspection types. From that release, preserve each existing identifier's interpretation; do not silently reuse an existing wire identifier for changed semantics. (`[CONCEPT-inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract]`), (`[CONCEPT-inv:documents:declaration-roles-do-not-collapse-into-one-another]`), (`[CONCEPT-inv:architecture:hashing-is-a-minimal-deterministic-byte-contract]`), (`[CONCEPT-inv:compatibility:each-library-identifier-keeps-one-meaning]`).

**Verification (One meaning per identifier conformance)** · `verif:compatibility:one-meaning-per-identifier-conformance` From the stable release, compare published form descriptions and example vectors across releases and require a new identifier or edition wherever interpretation changes; disclosure alone cannot justify reusing an existing meaning identifier (`rule:compatibility:one-meaning-per-identifier`).

## Pre-stable coordination · `sec:transport:transport-interface-pre-stable-coordination`

**Rule (Pre-stable coordination)** · `rule:compatibility:pre-stable-coordination` Before stable, library-assigned editions stay at zero and a consumer holds exactly the revision it pins, with no backward-compatibility promise beyond that revision (`[CONCEPT-dec:transport:stable-identities]`). No notice of a change is promised before stable (`[CONCEPT-dec:transport:separate-reuse]`), (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`).

**Verification (Pre-stable coordination conformance)** · `verif:compatibility:pre-stable-coordination-conformance` Inspect the pre-stable form descriptions for library-assigned editions at zero, and the public compatibility claims for absence of change-notice or backward-compatibility promises beyond the pinned revision; this is a public-contract check, not a requirement on each encoded document (`rule:compatibility:pre-stable-coordination`).

## Publishable forks · `sec:transport:transport-interface-publishable-forks`

**Rule (Publishable forks)** · `rule:compatibility:publishable-forks` By stable, publish the library's own engine and every retained forked dependency through registry-usable packages without exposing execution internals to make publication possible; publication names are specified in design (`open:compatibility:public-fork-packages`). (`[CONCEPT-inv:execution:the-consumer-contract-is-independent-of-the-engine]`), (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`).

**Verification (Publishable forks conformance)** · `verif:compatibility:publishable-forks-conformance` Inspect stable-release dependency publication and public interfaces for registry-usable owned packages and retained forks, rather than relying on direct source dependencies or dependency substitutions invisible to consumers; this deadline does not require publication throughout development. (`rule:compatibility:publishable-forks`).

## Directional, separately useful facilities · `sec:transport:transport-interface-directional-separately-useful-facilities`

**Rule (Directional, separately useful facilities)** · `rule:compatibility:directional-separately-useful-facilities` Arrange separately importable facilities in the specified dependency direction from CBOR values/codecs with CDDL to documents, composition using independent hashing, GraphQL rules and execution, with consumers and delivery adapters depending on the library, never the reverse, while keeping scope tied to GraphQL needs rather than prescribing one package per concept (`[CONCEPT-inv:execution:the-consumer-contract-is-independent-of-the-engine]`), (`[CONCEPT-inv:execution:deployment-remains-supplied-by-the-consumer]`), (`[CONCEPT-inv:architecture:dependencies-preserve-ownership-boundaries]`), (`[CONCEPT-inv:architecture:rules-can-judge-an-answer-without-execution]`), (`[CONCEPT-inv:architecture:hashing-is-a-minimal-deterministic-byte-contract]`).

**Verification (Directional, separately useful facilities conformance)** · `verif:compatibility:directional-separately-useful-facilities-conformance` Inspect dependency directions and independent boundary use, distinguishing runtime consumer descriptions from build dependencies and ownership boundaries from package counts (`rule:compatibility:directional-separately-useful-facilities`).

## Mechanisms without host policy · `sec:transport:transport-interface-mechanisms-without-host-policy`

**Rule (Mechanisms without host policy)** · `rule:compatibility:mechanisms-without-host-policy` Supply edition labels, profile and algorithm identifiers and counting mechanisms without prescribing host edition-support windows, allowance stability, rewrite duties or compatibility policy for consumer identifiers and schemas (`[CONCEPT-inv:execution:the-allowance-bounds-accounted-work-and-resolver-calls]`), (`[CONCEPT-inv:execution:deployment-remains-supplied-by-the-consumer]`), (`[CONCEPT-inv:documents:declaration-roles-do-not-collapse-into-one-another]`), (`[CONCEPT-inv:compatibility:each-library-identifier-keeps-one-meaning]`), (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`). The allowance schedule and selection must not set a host's policy (`[CONCEPT-inv:execution:accounting-depends-only-on-the-accounted-question]`), (`spec:execution:question-account-design`).

**Verification (Mechanisms without host policy conformance)** · `verif:compatibility:mechanisms-without-host-policy-conformance` Inspect public compatibility and allowance documentation for the mechanisms and their limited promises, with no universal host retention, migration, counting-stability or rewrite obligation (`rule:compatibility:mechanisms-without-host-policy`), (`[CONCEPT-inv:execution:accounting-depends-only-on-the-accounted-question]`).
