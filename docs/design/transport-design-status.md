# Transport design status · `spec:transport:transport-design-status-record`

**Document (Scope and grounds)** · `guide:transport:transport-design-status-scope` This record distinguishes target requirements and traceability from implementation evidence and unfinished design. Coverage links give reasons for the rules stated so far; they do not establish implementation conformance.

## Traceability · `sec:transport:design-traceability`

**Document (Basis coverage reading)** · `guide:transport:basis-coverage-reading` The display relates each settled invariant to the rules already stated. It lists a rule once a record states it and grants no implementation conformance.

**Table (Basis coverage)** · `tab:transport:basis-coverage` The rows cite the adopted invariant and each rule stated so far that serves it.

|Invariant|Rules stated so far|
|---------|-------------------|
|(`inv:representation:a-name-keeps-its-declared-promise`)|(`rule:cbor:declared-reproducibility`)|
|(`inv:representation:faithful-representation-retains-presentation`)|(`rule:cbor:faithful-default`), (`rule:cbor:nan-admission`)|
|(`inv:graphql:admitted-values-survive-the-native-boundary`)|(`rule:cbor:faithful-default`), (`rule:cbor:native-value-distinctions`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:cddl-structural-checking`), (`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`), (`rule:cbor:bound-constraint-extensions`), (`rule:cbor:borrowed-checked-traversal`)|
|(`inv:graphql:representation-does-not-change-operation-meaning`)|(`rule:cbor:native-value-distinctions`)|
|(`inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract`)||
|(`inv:execution:the-consumer-contract-is-independent-of-the-engine`)||
|(`inv:execution:published-sdl-pins-layout-and-meaning-contracts`)||
|(`inv:execution:the-allowance-bounds-library-work-and-resolver-calls`)|(`rule:cbor:bound-constraint-extensions`)|
|(`inv:execution:exhaustion-cannot-masquerade-as-completion`)|(`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`), (`rule:cbor:bound-constraint-extensions`)|
|(`inv:execution:deployment-remains-supplied-by-the-consumer`)||
|(`inv:representation:reproducible-spelling-preserves-the-admitted-typed-value`)|(`rule:cbor:native-value-distinctions`), (`rule:cbor:declared-reproducibility`), (`rule:cbor:built-in-deterministic-profile`), (`rule:cbor:duplicate-key-rejection`), (`rule:cbor:width-within-type`), (`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:numeric-unions`), (`rule:cbor:nan-admission`), (`rule:cbor:negative-zero`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:selected-root-evaluation`)|
|(`inv:representation:a-reader-checks-bytes-and-never-rewrites-them`)|(`rule:cbor:duplicate-key-rejection`), (`rule:cbor:nan-admission`), (`rule:cbor:writer-and-reader-duties`), (`rule:cbor:selected-root-evaluation`), (`rule:cbor:borrowed-checked-traversal`)|
|(`inv:documents:reading-declarations-remain-attached-to-their-object`)|(`rule:cbor:declared-reproducibility`), (`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`), (`rule:cbor:bound-constraint-extensions`), (`rule:cbor:borrowed-checked-traversal`)|
|(`inv:documents:declaration-roles-do-not-collapse-into-one-another`)|(`rule:cbor:built-in-deterministic-profile`)|
|(`inv:composition:a-document-leaf-has-one-authoritative-position-contract`)||
|(`inv:composition:encapsulation-preserves-the-named-child`)|(`rule:cbor:tags-and-typed-big-integers`), (`rule:cbor:borrowed-checked-traversal`)|
|(`inv:composition:retrieved-bytes-match-their-name`)||
|(`inv:composition:reference-checking-is-not-implicit-traversal`)||
|(`inv:composition:availability-and-completeness-claims-remain-honest`)||
|(`inv:presentation:produced-presentation-follows-the-operation`)||
|(`inv:presentation:order-findings-do-not-alter-validity-or-bytes`)||
|(`inv:evidence:an-answer-retains-its-claimed-context`)||
|(`inv:evidence:findings-stay-specific-to-their-evidence`)|(`rule:cbor:cddl-structural-checking`), (`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`), (`rule:cbor:bound-constraint-extensions`)|
|(`inv:evidence:a-check-does-not-claim-domain-truth-or-authenticity`)|(`rule:cbor:bound-constraint-extensions`)|
|(`inv:architecture:dependencies-preserve-ownership-boundaries`)|(`rule:cbor:cddl-structural-checking`), (`rule:cbor:runtime-descriptions`), (`rule:cbor:foundation-boundary`), (`rule:cbor:selected-root-evaluation`), (`rule:cbor:unambiguous-structural-alternatives`), (`rule:cbor:bound-constraint-extensions`), (`rule:cbor:borrowed-checked-traversal`)|
|(`inv:architecture:rules-can-judge-an-answer-without-execution`)|(`rule:cbor:cddl-structural-checking`), (`rule:cbor:runtime-descriptions`), (`rule:cbor:bound-constraint-extensions`)|
|(`inv:architecture:hashing-is-a-minimal-deterministic-byte-contract`)||
|(`inv:compatibility:each-library-identifier-keeps-one-meaning`)|(`rule:cbor:built-in-deterministic-profile`)|
|(`inv:compatibility:interface-compatibility-claims-match-the-public-contract`)||
