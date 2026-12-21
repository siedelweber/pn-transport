# Transport interface · `spec:transport:transport-interface-record`

**Document (Scope and grounds)** · `guide:transport:transport-interface-scope` This record distinguishes public-interface compatibility, identifier meaning and consumer support policy.

## Engine-independent public vocabulary · `sec:transport:transport-interface-engine-independent-public-vocabulary`

**Rule (Engine-independent public vocabulary)** · `rule:compatibility:engine-independent-public-vocabulary` Expose library-owned execution, value and derive contracts that require no execution-implementation internals or conventions and can delegate to another conforming execution implementation without changing consumer declarations. (`[CONCEPT-inv:execution:the-consumer-contract-is-independent-of-the-engine]`), (`[CONCEPT-inv:architecture:rules-can-judge-an-answer-without-execution]`), (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`).

**Verification (Engine-independent public vocabulary conformance)** · `verif:compatibility:engine-independent-public-vocabulary-conformance` Inspect public signatures and derive expansion requirements, then compare representative consumer declarations against alternative implementations of the boundary without requiring identical resolver side effects (`rule:compatibility:engine-independent-public-vocabulary`).

## Public interface compatibility claims · `sec:transport:transport-interface-public-interface-claims`

**Rule (Public interface claims)** · `rule:compatibility:public-interface-claims` Each public-interface compatibility claim agrees with the exposed signatures and promised behavior (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`).

**Verification (Public interface claims conformance)** · `verif:compatibility:public-interface-claims-conformance` Compare a release's public contract with the version against which it claims compatibility, including removals and changed behavior, separately from document-format identities and host policy (`rule:compatibility:public-interface-claims`).

## One meaning per identifier · `sec:transport:transport-interface-one-meaning-per-identifier`

**Rule (One meaning per identifier)** · `rule:compatibility:one-meaning-per-identifier` Under (`[CONCEPT-dec:transport:identifier-meaning]`), give any changed meaning a new identifier or edition, whether disclosed or silent, for the name format, faithful record, schema and response bindings, CDDL document, CDDL query document, required contract directive, built-in profile, library algorithm identifiers and fixed forms for built-in scalars and introspection types. Preserve each existing identifier's interpretation; do not silently reuse an existing wire identifier for changed semantics. (`[CONCEPT-inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract]`), (`[CONCEPT-inv:documents:declaration-roles-do-not-collapse-into-one-another]`), (`[CONCEPT-inv:architecture:hashing-is-a-minimal-deterministic-byte-contract]`), (`[CONCEPT-inv:compatibility:each-library-identifier-keeps-one-meaning]`).

**Verification (One meaning per identifier conformance)** · `verif:compatibility:one-meaning-per-identifier-conformance` Compare form descriptions and example vectors across implementations and require a new identifier or edition wherever interpretation changes; disclosure alone cannot justify reusing an existing meaning identifier (`rule:compatibility:one-meaning-per-identifier`).

## Directional, separately useful facilities · `sec:transport:transport-interface-directional-separately-useful-facilities`

**Rule (Directional, separately useful facilities)** · `rule:compatibility:directional-separately-useful-facilities` Arrange separately importable facilities in the specified dependency direction from CBOR values/codecs with CDDL to documents, composition using independent hashing, GraphQL rules and execution, with consumers and delivery adapters depending on the library, never the reverse, while keeping scope tied to GraphQL needs rather than prescribing one package per concept (`[CONCEPT-inv:execution:the-consumer-contract-is-independent-of-the-engine]`), (`[CONCEPT-inv:execution:deployment-remains-supplied-by-the-consumer]`), (`[CONCEPT-inv:architecture:dependencies-preserve-ownership-boundaries]`), (`[CONCEPT-inv:architecture:rules-can-judge-an-answer-without-execution]`), (`[CONCEPT-inv:architecture:hashing-is-a-minimal-deterministic-byte-contract]`).

**Verification (Directional, separately useful facilities conformance)** · `verif:compatibility:directional-separately-useful-facilities-conformance` Inspect dependency directions and independent boundary use, distinguishing runtime consumer descriptions from build dependencies and ownership boundaries from package counts (`rule:compatibility:directional-separately-useful-facilities`).

## Mechanisms without host policy · `sec:transport:transport-interface-mechanisms-without-host-policy`

**Rule (Mechanisms without host policy)** · `rule:compatibility:mechanisms-without-host-policy` Supply edition labels, profile and algorithm identifiers and counting mechanisms without prescribing host edition-support windows, allowance stability, rewrite duties or compatibility policy for consumer identifiers and schemas (`[CONCEPT-inv:execution:the-allowance-bounds-accounted-work-and-resolver-calls]`), (`[CONCEPT-inv:execution:deployment-remains-supplied-by-the-consumer]`), (`[CONCEPT-inv:documents:declaration-roles-do-not-collapse-into-one-another]`), (`[CONCEPT-inv:compatibility:each-library-identifier-keeps-one-meaning]`), (`[CONCEPT-inv:compatibility:interface-compatibility-claims-match-the-public-contract]`). The allowance schedule and selection must not set a host's policy (`[CONCEPT-inv:execution:accounting-depends-only-on-the-accounted-question]`), (`spec:execution:question-account-design`).

**Verification (Mechanisms without host policy conformance)** · `verif:compatibility:mechanisms-without-host-policy-conformance` Inspect public compatibility and allowance documentation for the mechanisms and their limited promises, with no universal host retention, migration, counting-stability or rewrite obligation (`rule:compatibility:mechanisms-without-host-policy`), (`[CONCEPT-inv:execution:accounting-depends-only-on-the-accounted-question]`).
