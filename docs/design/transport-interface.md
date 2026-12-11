# Transport interface · `spec:transport:transport-interface-record`

**Document (Scope and grounds)** · `guide:transport:transport-interface-scope` This record distinguishes stable library interface promises, identifier meaning and consumer support policy. Its checks are conformance obligations, not reports of passing tests; current source forks and disabled publication are release work.

## Engine-independent public vocabulary · `sec:transport:transport-interface-engine-independent-public-vocabulary`

**Rule (Engine-independent public vocabulary)** · `rule:compatibility:engine-independent-public-vocabulary` Expose library-owned execution, value and derive contracts that require no interim-engine internal types or conventions and can delegate to the interim or replacement engine without changing consumer declarations (`inv:execution:the-consumer-contract-is-independent-of-the-engine`), (`inv:architecture:rules-can-judge-an-answer-without-execution`), (`inv:compatibility:interface-compatibility-claims-match-the-public-contract`).

**Verification (Engine-independent public vocabulary conformance)** · `verif:compatibility:engine-independent-public-vocabulary-conformance` Inspect public signatures and derive expansion requirements, then compare representative consumer declarations against alternative implementations of the boundary without requiring identical resolver side effects (`rule:compatibility:engine-independent-public-vocabulary`).
