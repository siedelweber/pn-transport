# Transport design status · `spec:transport:transport-design-status-record`

**Document (Scope)** · `guide:transport:transport-design-status-scope` This index names the transport design documents present in this tree, what each states, and the work that waits for designs not yet present.

## Present designs · `sec:transport:design-status-present`

**Fact (Rule and source documents)** · `fact:transport:design-status-documents` [Extraction](extraction.md) records source ownership and extraction evidence. [GraphQL CBOR](graphql-cbor.md) describes the existing bounded parser and its limits. [Values](transport-values.md) states faithful CBOR value and CDDL checking obligations. [Documents](transport-documents.md) states declaration and typed-document obligations. [Composition](transport-composition.md) states reference, naming, association and sealing meanings. [GraphQL](transport-graphql.md) states SDL, value and response obligations. [Interface](transport-interface.md) states dependency and compatibility boundaries. [Execution](transport-execution.md) states shared allowance and executor duties. Their conformance clauses describe required checks, not passing implementation evidence (`rule:practice:completion-record`).

**Fact (Storage design)** · `fact:transport:design-status-storage` [Engine parent storage](transport-engine-storage.md) specifies the confined parent-storage exception, its obligations and its evidence gate; it does not supply the absent engine mechanism design (`spec:execution:engine-storage-design`).

## Design dependencies · `sec:transport:design-status-dependencies`

**Open Question (Boundary and facility designs)** · `open:transport:design-status-boundaries` The accounting and operation boundary designs and the facility mechanism designs are absent, so the tree publishes no logical-work schedule, allowance representation or exhaustion encoding. Guides, mechanism implementation, its conformance evidence, complete design-set examination and publication readiness wait for those designs and their required checks (`rule:practice:development-order`). A clean citation check alone does not establish those results (`crit:practice:finished-set`), (`rule:practice:completion-record`), (`gate:practice:label-check`).
