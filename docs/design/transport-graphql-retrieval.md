# Standard GraphQL retrieval · `spec:graphql:standard-retrieval`

**Document (Scope)** · `guide:graphql:retrieval-scope` A client requests named material through one native-CBOR GraphQL field; a service supplies its selected source, and a recipient checks the actual carried candidates. Generic acquisition and cohorts use (`spec:composition:mechanisms`); historical examination uses (`spec:evidence:faithful-records`).

**Decision (Route ownership)** · `dec:graphql:retrieval-owners` `pnByName` is the common route for CBOR documents, served SDL, operation text and pinned contracts (`rule:graphql:common-by-name-route`). The service selects source and disclosure scope within its admitted view; lookup grants no access to hidden profile material (`rule:graphql:discovery-and-contracts-for-the-admitted-surface`). Composition supplies candidate checking, source continuations and scoped results. This facility supplies their GraphQL meaning, not another storage service or naming evaluator.

## Surface contracts · `sec:graphql:retrieval-contracts`

**Definition (SDL construction)** · `def:graphql:retrieval-sdl-assembly` The layout of (`listing:graphql:retrieval-sdl`) fixes the route types and wrappers, without defaults or descriptions. Published SDL includes each scalar query URL as its specifiedBy carrier and each other named type query as the library contract directive, using (`rule:graphql:wire-directive-carrier-checking`). Built-in String and Boolean keep their fixed meanings. The schema declaration applies to the standalone root; a service installs pnByName with these arguments and result meaning in its selected query root. This layout without actual carriers is not a complete served SDL (`rule:graphql:required-type-contracts`). A service's served SDL repeats the route's named types and their carriers exactly as published; its own query-root contract describes the pnByName member with the `.byname-result` contract's entry type.

**Listing (Route SDL layout)** · `listing:graphql:retrieval-sdl` The explicit model follows (`def:graphql:retrieval-sdl-assembly`).

```graphql
schema { query: PNRetrievalQuery }
scalar PNName
scalar PNVersion
scalar PNRetrievedValue
enum PNMaterial { CBOR SDL OPERATION }
input PNContractExpectation { namespace: String! version: PNVersion! }
input PNByNameRequest { name: PNName! material: PNMaterial! contract: PNContractExpectation }
enum PNOccurrenceStatus { VERIFIED HASH_MISMATCH }
enum PNMissingStatus { MISSING }
enum PNUnsupportedStatus { ALGORITHM_NOT_SUPPORTED }
type PNOccurrenceFinding { occurrence: String! status: PNOccurrenceStatus! }
type PNMissingFinding { status: PNMissingStatus! }
union PNReferenceFinding = PNOccurrenceFinding | PNMissingFinding
enum PNCheckStatus { PASS FAIL UNSUPPORTED UNAVAILABLE NOT_EVALUATED }
type PNContractChecks { kind: PNCheckStatus! edition: PNCheckStatus! form: PNCheckStatus! headSyntax: PNCheckStatus! namespace: PNCheckStatus! version: PNCheckStatus! }
type PNCborCandidate { occurrence: String! document: PNRetrievedValue! contract: PNContractChecks }
type PNTextCandidate { occurrence: String! text: String! }
union PNCandidate = PNCborCandidate | PNTextCandidate
type PNUnique { claimsUniqueness: Boolean complete: Boolean! scope: String! candidate: PNCandidate findings: [PNReferenceFinding!]! }
type PNMatches { claimsUniqueness: Boolean complete: Boolean! scope: String! members: [PNCandidate!]! findings: [PNReferenceFinding!]! }
type PNUnsupported { claimsUniqueness: Boolean status: PNUnsupportedStatus! }
union PNByNameResult = PNUnique | PNMatches | PNUnsupported
type PNRetrievalQuery { pnByName(request: PNByNameRequest!): PNByNameResult! }
directive @io_github_siedelweber_pntransport_contract(query: String!) on OBJECT | INTERFACE | UNION | ENUM | INPUT_OBJECT
```

**Definition (Exact contract sources)** · `def:graphql:retrieval-source` For each row of (`tab:graphql:retrieval-identifiers`), concatenate three LF-terminated head lines: `; @pn-envelope 0`, `; @pn-namespace` followed by one space and the quoted full namespace, and `; @pn-version 0 0 0`. Append `entry = `, the entry production and LF, then the complete common tail of (`listing:graphql:retrieval-cddl`) with one LF after every line. There is no BOM, blank separator or trailing space. The full namespace is `io.github.siedelweber.pntransport` plus the suffix. The displayed sources use zero in every version component. Their declared namespace and version identify the contract; their exact bytes determine the document name under (`[CONCEPT-dec:transport:faithful-text-printing]`). Identifier meaning follows (`rule:compatibility:one-meaning-per-identifier`).

**Table (Route contract identities)** · `tab:graphql:retrieval-identifiers` Each pairing uses an identifier allocated by (`tab:transport:wire-identifier-suffix-table`) and supplies one source under (`def:graphql:retrieval-source`); this table allocates no identifiers. Each row cites its complete Definition alongside the full comparison values.

|SDL type|Suffix|Version|Entry production|Allocation|Definition|
|--------|------|-------|----------------|----------|----------|
|PNName|`.byname-name`|`[0,0,0]`|`name`|(`def:documents:wire-identifier-suffix-byname-name`)|(`def:graphql:retrieval-identifiers-pnname`)|
|PNVersion|`.byname-version`|`[0,0,0]`|`version`|(`def:documents:wire-identifier-suffix-byname-version`)|(`def:graphql:retrieval-identifiers-pnversion`)|
|PNRetrievedValue|`.byname-value`|`[0,0,0]`|`retrieved-value`|(`def:documents:wire-identifier-suffix-byname-value`)|(`def:graphql:retrieval-identifiers-pnretrievedvalue`)|
|PNMaterial|`.byname-material`|`[0,0,0]`|`material`|(`def:documents:wire-identifier-suffix-byname-material`)|(`def:graphql:retrieval-identifiers-pnmaterial`)|
|PNContractExpectation|`.byname-contract`|`[0,0,0]`|`expectation`|(`def:documents:wire-identifier-suffix-byname-contract`)|(`def:graphql:retrieval-identifiers-pncontractexpectation`)|
|PNByNameRequest|`.byname-request`|`[0,0,0]`|`request`|(`def:documents:wire-identifier-suffix-byname-request`)|(`def:graphql:retrieval-identifiers-pnbynamerequest`)|
|PNOccurrenceStatus|`.byname-occurrence-status`|`[0,0,0]`|`occurrence-status`|(`def:documents:wire-identifier-suffix-byname-occurrence-status`)|(`def:graphql:retrieval-identifiers-pnoccurrencestatus`)|
|PNMissingStatus|`.byname-missing-status`|`[0,0,0]`|`missing-status`|(`def:documents:wire-identifier-suffix-byname-missing-status`)|(`def:graphql:retrieval-identifiers-pnmissingstatus`)|
|PNUnsupportedStatus|`.byname-unsupported-status`|`[0,0,0]`|`unsupported-status`|(`def:documents:wire-identifier-suffix-byname-unsupported-status`)|(`def:graphql:retrieval-identifiers-pnunsupportedstatus`)|
|PNOccurrenceFinding|`.byname-occurrence-finding`|`[0,0,0]`|`occurrence-finding`|(`def:documents:wire-identifier-suffix-byname-occurrence-finding`)|(`def:graphql:retrieval-identifiers-pnoccurrencefinding`)|
|PNMissingFinding|`.byname-missing-finding`|`[0,0,0]`|`missing-finding`|(`def:documents:wire-identifier-suffix-byname-missing-finding`)|(`def:graphql:retrieval-identifiers-pnmissingfinding`)|
|PNReferenceFinding|`.byname-reference-finding`|`[0,0,0]`|`reference-finding`|(`def:documents:wire-identifier-suffix-byname-reference-finding`)|(`def:graphql:retrieval-identifiers-pnreferencefinding`)|
|PNCheckStatus|`.byname-check-status`|`[0,0,0]`|`check-status`|(`def:documents:wire-identifier-suffix-byname-check-status`)|(`def:graphql:retrieval-identifiers-pncheckstatus`)|
|PNContractChecks|`.byname-contract-checks`|`[0,0,0]`|`contract-checks`|(`def:documents:wire-identifier-suffix-byname-contract-checks`)|(`def:graphql:retrieval-identifiers-pncontractchecks`)|
|PNCborCandidate|`.byname-cbor`|`[0,0,0]`|`cbor-candidate`|(`def:documents:wire-identifier-suffix-byname-cbor`)|(`def:graphql:retrieval-identifiers-pncborcandidate`)|
|PNTextCandidate|`.byname-text`|`[0,0,0]`|`text-candidate`|(`def:documents:wire-identifier-suffix-byname-text`)|(`def:graphql:retrieval-identifiers-pntextcandidate`)|
|PNCandidate|`.byname-candidate`|`[0,0,0]`|`candidate`|(`def:documents:wire-identifier-suffix-byname-candidate`)|(`def:graphql:retrieval-identifiers-pncandidate`)|
|PNUnique|`.byname-unique`|`[0,0,0]`|`unique-result`|(`def:documents:wire-identifier-suffix-byname-unique`)|(`def:graphql:retrieval-identifiers-pnunique`)|
|PNMatches|`.byname-matches`|`[0,0,0]`|`matches-result`|(`def:documents:wire-identifier-suffix-byname-matches`)|(`def:graphql:retrieval-identifiers-pnmatches`)|
|PNUnsupported|`.byname-unsupported`|`[0,0,0]`|`unsupported-result`|(`def:documents:wire-identifier-suffix-byname-unsupported`)|(`def:graphql:retrieval-identifiers-pnunsupported`)|
|PNByNameResult|`.byname-result`|`[0,0,0]`|`result`|(`def:documents:wire-identifier-suffix-byname-result`)|(`def:graphql:retrieval-identifiers-pnbynameresult`)|
|PNRetrievalQuery|`.byname-query`|`[0,0,0]`|`query-root`|(`def:documents:wire-identifier-suffix-byname-query`)|(`def:graphql:retrieval-identifiers-pnretrievalquery`)|

**Definition (Route contract identities: PNName)** · `def:graphql:retrieval-identifiers-pnname` SDL type: PNName. Suffix: `.byname-name`. Version: `[0,0,0]`. Entry production: `name`. Allocation: (`def:documents:wire-identifier-suffix-byname-name`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNVersion)** · `def:graphql:retrieval-identifiers-pnversion` SDL type: PNVersion. Suffix: `.byname-version`. Version: `[0,0,0]`. Entry production: `version`. Allocation: (`def:documents:wire-identifier-suffix-byname-version`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNRetrievedValue)** · `def:graphql:retrieval-identifiers-pnretrievedvalue` SDL type: PNRetrievedValue. Suffix: `.byname-value`. Version: `[0,0,0]`. Entry production: `retrieved-value`. Allocation: (`def:documents:wire-identifier-suffix-byname-value`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNMaterial)** · `def:graphql:retrieval-identifiers-pnmaterial` SDL type: PNMaterial. Suffix: `.byname-material`. Version: `[0,0,0]`. Entry production: `material`. Allocation: (`def:documents:wire-identifier-suffix-byname-material`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNContractExpectation)** · `def:graphql:retrieval-identifiers-pncontractexpectation` SDL type: PNContractExpectation. Suffix: `.byname-contract`. Version: `[0,0,0]`. Entry production: `expectation`. Allocation: (`def:documents:wire-identifier-suffix-byname-contract`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNByNameRequest)** · `def:graphql:retrieval-identifiers-pnbynamerequest` SDL type: PNByNameRequest. Suffix: `.byname-request`. Version: `[0,0,0]`. Entry production: `request`. Allocation: (`def:documents:wire-identifier-suffix-byname-request`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNOccurrenceStatus)** · `def:graphql:retrieval-identifiers-pnoccurrencestatus` SDL type: PNOccurrenceStatus. Suffix: `.byname-occurrence-status`. Version: `[0,0,0]`. Entry production: `occurrence-status`. Allocation: (`def:documents:wire-identifier-suffix-byname-occurrence-status`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNMissingStatus)** · `def:graphql:retrieval-identifiers-pnmissingstatus` SDL type: PNMissingStatus. Suffix: `.byname-missing-status`. Version: `[0,0,0]`. Entry production: `missing-status`. Allocation: (`def:documents:wire-identifier-suffix-byname-missing-status`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNUnsupportedStatus)** · `def:graphql:retrieval-identifiers-pnunsupportedstatus` SDL type: PNUnsupportedStatus. Suffix: `.byname-unsupported-status`. Version: `[0,0,0]`. Entry production: `unsupported-status`. Allocation: (`def:documents:wire-identifier-suffix-byname-unsupported-status`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNOccurrenceFinding)** · `def:graphql:retrieval-identifiers-pnoccurrencefinding` SDL type: PNOccurrenceFinding. Suffix: `.byname-occurrence-finding`. Version: `[0,0,0]`. Entry production: `occurrence-finding`. Allocation: (`def:documents:wire-identifier-suffix-byname-occurrence-finding`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNMissingFinding)** · `def:graphql:retrieval-identifiers-pnmissingfinding` SDL type: PNMissingFinding. Suffix: `.byname-missing-finding`. Version: `[0,0,0]`. Entry production: `missing-finding`. Allocation: (`def:documents:wire-identifier-suffix-byname-missing-finding`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNReferenceFinding)** · `def:graphql:retrieval-identifiers-pnreferencefinding` SDL type: PNReferenceFinding. Suffix: `.byname-reference-finding`. Version: `[0,0,0]`. Entry production: `reference-finding`. Allocation: (`def:documents:wire-identifier-suffix-byname-reference-finding`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNCheckStatus)** · `def:graphql:retrieval-identifiers-pncheckstatus` SDL type: PNCheckStatus. Suffix: `.byname-check-status`. Version: `[0,0,0]`. Entry production: `check-status`. Allocation: (`def:documents:wire-identifier-suffix-byname-check-status`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNContractChecks)** · `def:graphql:retrieval-identifiers-pncontractchecks` SDL type: PNContractChecks. Suffix: `.byname-contract-checks`. Version: `[0,0,0]`. Entry production: `contract-checks`. Allocation: (`def:documents:wire-identifier-suffix-byname-contract-checks`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNCborCandidate)** · `def:graphql:retrieval-identifiers-pncborcandidate` SDL type: PNCborCandidate. Suffix: `.byname-cbor`. Version: `[0,0,0]`. Entry production: `cbor-candidate`. Allocation: (`def:documents:wire-identifier-suffix-byname-cbor`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNTextCandidate)** · `def:graphql:retrieval-identifiers-pntextcandidate` SDL type: PNTextCandidate. Suffix: `.byname-text`. Version: `[0,0,0]`. Entry production: `text-candidate`. Allocation: (`def:documents:wire-identifier-suffix-byname-text`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNCandidate)** · `def:graphql:retrieval-identifiers-pncandidate` SDL type: PNCandidate. Suffix: `.byname-candidate`. Version: `[0,0,0]`. Entry production: `candidate`. Allocation: (`def:documents:wire-identifier-suffix-byname-candidate`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNUnique)** · `def:graphql:retrieval-identifiers-pnunique` SDL type: PNUnique. Suffix: `.byname-unique`. Version: `[0,0,0]`. Entry production: `unique-result`. Allocation: (`def:documents:wire-identifier-suffix-byname-unique`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNMatches)** · `def:graphql:retrieval-identifiers-pnmatches` SDL type: PNMatches. Suffix: `.byname-matches`. Version: `[0,0,0]`. Entry production: `matches-result`. Allocation: (`def:documents:wire-identifier-suffix-byname-matches`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNUnsupported)** · `def:graphql:retrieval-identifiers-pnunsupported` SDL type: PNUnsupported. Suffix: `.byname-unsupported`. Version: `[0,0,0]`. Entry production: `unsupported-result`. Allocation: (`def:documents:wire-identifier-suffix-byname-unsupported`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNByNameResult)** · `def:graphql:retrieval-identifiers-pnbynameresult` SDL type: PNByNameResult. Suffix: `.byname-result`. Version: `[0,0,0]`. Entry production: `result`. Allocation: (`def:documents:wire-identifier-suffix-byname-result`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Definition (Route contract identities: PNRetrievalQuery)** · `def:graphql:retrieval-identifiers-pnretrievalquery` SDL type: PNRetrievalQuery. Suffix: `.byname-query`. Version: `[0,0,0]`. Entry production: `query-root`. Allocation: (`def:documents:wire-identifier-suffix-byname-query`). Grounding and scope follow (`tab:graphql:retrieval-identifiers`).

**Listing (Common contract tail)** · `listing:graphql:retrieval-cddl` The entry production is prepended as specified in (`def:graphql:retrieval-source`). The displayed insertion tag is the example value of (`def:composition:wire-insertion-and-reference-form`); the interoperable number is unspecified under (`open:composition:wire-leaf-registration`). The closed maps apply under (`dec:graphql:schema-output-domain`): an alias identifies an occurrence of its schema field, and a fixed meta-field keeps its fixed meaning, not a consumer-map member. Broader omission and alias occurrence semantics remain (`open:operation:output-occurrences`).

```cddl
query-root = {? "pnByName": result}
name = [procedure: label, kind: name-kind, digest: bstr]
name-kind = 0 / [1, label]
blob-name = [label, 0, bstr]
cddl-name = [blake-id, [1, det-id], bstr .size 32]
version = [uint, uint, uint]
material = "CBOR" / "SDL" / "OPERATION"
expectation = {"namespace": label, "version": version}
request = {"name": name, "material": "CBOR", ? "contract": null}
        / {"name": cddl-name, "material": "CBOR", "contract": expectation}
        / {"name": blob-name, "material": "SDL" / "OPERATION", ? "contract": null}
occurrence-status = "VERIFIED" / "HASH_MISMATCH"
missing-status = "MISSING"
unsupported-status = "ALGORITHM_NOT_SUPPORTED"
occurrence = tstr .regexp "(0|[1-9][0-9]*)"
reference-finding = occurrence-finding / missing-finding
occurrence-finding = {"occurrence": occurrence, "status": occurrence-status}
missing-finding = {"status": missing-status}
check-status = "PASS" / "FAIL" / "UNSUPPORTED" / "UNAVAILABLE" / "NOT_EVALUATED"
contract-checks = {? "kind": check-status, ? "edition": check-status, ? "form": check-status, ? "headSyntax": check-status, ? "namespace": check-status, ? "version": check-status}
retrieved-value = #6.53441([1, digest: ref<blake-id, 0>, bytes: #6.24(bstr .cbor any)])
ref<A, K> = bstr .size 32
cbor-candidate = {? "occurrence": occurrence, ? "document": retrieved-value, ? "contract": contract-checks / null}
text-candidate = {? "occurrence": occurrence, ? "text": tstr}
candidate = cbor-candidate / text-candidate
unique-result = {"claimsUniqueness": true, "complete": true, "scope": tstr, ? "candidate": candidate / null, ? "findings": [* reference-finding]}
matches-result = {"claimsUniqueness": false, "complete": true, "scope": tstr, ? "members": [* candidate], ? "findings": [* reference-finding]}
unsupported-result = {"claimsUniqueness": null, "status": unsupported-status}
result = unique-result / matches-result / unsupported-result
label = tstr .regexp "[a-z0-9]([a-z0-9-]*[a-z0-9])?(\\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+"
blake-id = "io.github.siedelweber.pntransport.blake332"
det-id = "io.github.siedelweber.pntransport.det"
```

**Decision (Carrier publication)** · `dec:graphql:retrieval-carrier-publication` Construct the deterministic CDDL document for each exact source, name that whole document using the fixed library reproducible reference, and construct its namespace/version query under (`def:documents:wire-cddl-query-form`). The URL carries that complete query according to (`def:graphql:wire-contract-carrier-forms`). A contract carrier contains the actual complete query and its contract's digest; a placeholder digest or unresolved URL is not a contract carrier. Require explicit agreement between each exact source and its model; verify the linked source/model/document/query/URL chain independently under (`verif:graphql:retrieval-controls`).

## Requests and carried results · `sec:graphql:retrieval-meaning`

**Decision (Native input)** · `dec:graphql:retrieval-input` PNName and PNVersion accept their native CBOR categories through variables, with no non-null literal or default. The version is three unsigned integers, not three GraphQL Int values. Input objects and enums retain ordinary GraphQL coercion; the coerced request satisfies the selected CDDL branch. Omitted or null contract means no agreement request. A non-null expectation requires CBOR material and the fixed reproducible CDDL name; SDL and OPERATION require blob names. Validate name identifier syntax under (`dec:composition:naming-resolution`) before resolving support; malformed name identifiers are invalid input, not PNUnsupported. Resolve support before width checks and candidate acquisition. A known wrong width or incompatible branch is invalid input; unknown required naming support produces PNUnsupported with null flag (`rule:composition:unsupported-identifiers`), (`rule:graphql:input-coercion`).

**Definition (Contract retrieval operands)** · `def:graphql:contract-retrieval-operands` Given an admitted query body [N,V,R] under (`def:documents:wire-cddl-query-form`), construct the native variables map with the single text key request. Its value is an input object with name, material and contract: name is the complete PNName [procedure, name-kind, digest] reconstructed from R's declared reference type and exact digest bytes; material is the enum spelling CBOR carried as native text; contract is the non-null input object with namespace N and version V. For the fixed library CDDL reference, procedure is io.github.siedelweber.pntransport.blake332 and name-kind is [1, io.github.siedelweber.pntransport.det], with those identifiers as text and the digest as its original 32-octet byte string. These fields follow (`def:documents:wire-cddl-query-form`) and (`listing:graphql:retrieval-cddl`), not an inferred algorithm or a new digest computation. V is the complete native array of three unsigned integers, not three GraphQL Int literals or a version string; N retains its exact text. The variables are native CBOR values, not JSON encodings or GraphQL scalar literals. No default, omitted expectation or null expectation substitutes for this binding. Coercion and support disposition follow (`dec:graphql:retrieval-input`). The named subject is the complete CDDL document, never the query document, the bare contract text or a latest-version search. No SDL type name is added: the retained SDL attachment supplies that association under (`rule:documents:cddl-query-contents`), (`[CONCEPT-inv:documents:reading-declarations-remain-attached-to-their-object]`).

**Definition (Canonical contract operation source)** · `def:graphql:contract-retrieval-source` The helper's source is exactly the UTF-8 content of (`listing:graphql:contract-retrieval-operation`), with LF after every displayed line including the last, two spaces per indentation level, no BOM, no trailing spaces and no surrounding blank lines. Its operation-name input is PNRetrieveContract. Source and variables remain separate request operands; the helper does not interpolate the name, namespace or version into source. The fragments are part of that same complete source. At each abstract position they select unconditional __typename and every possible arm, including arms inconsistent with a particular request so that response contradictions remain observable under (`dec:graphql:retrieval-received-checks`). occurrenceStatus and missingStatus each bind the respective concrete finding's status field; their distinct response names avoid merging different enum types. All other response names are their schema field names. These fixed bindings use (`dec:graphql:retrieval-agreement`) without settling general alias interpretation.

**Listing (Canonical contract retrieval operation)** · `listing:graphql:contract-retrieval-operation` The complete helper source follows (`def:graphql:contract-retrieval-source`) and the operation choice of (`dec:graphql:contract-retrieval-operation`).

```graphql
query PNRetrieveContract($request: PNByNameRequest!) {
  pnByName(request: $request) {
    __typename
    ... on PNUnique {
      claimsUniqueness
      complete
      scope
      candidate { ...PNContractCandidate }
      findings { ...PNContractFinding }
    }
    ... on PNMatches {
      claimsUniqueness
      complete
      scope
      members { ...PNContractCandidate }
      findings { ...PNContractFinding }
    }
    ... on PNUnsupported {
      claimsUniqueness
      status
    }
  }
}
fragment PNContractCandidate on PNCandidate {
  __typename
  ... on PNCborCandidate {
    occurrence
    document
    contract {
      kind
      edition
      form
      headSyntax
      namespace
      version
    }
  }
  ... on PNTextCandidate {
    occurrence
    text
  }
}
fragment PNContractFinding on PNReferenceFinding {
  __typename
  ... on PNOccurrenceFinding {
    occurrence
    occurrenceStatus: status
  }
  ... on PNMissingFinding {
    missingStatus: status
  }
}
```

**Decision (Encoded result leaf)** · `dec:graphql:retrieval-value` PNRetrievedValue carries exactly one unchanged encoded CBOR item as named insertion under (`rule:composition:wire-leaf-carriage-and-position-checks`). Its library blob reference names those complete bytes and is distinct from the caller's requested reading. It admits neither unnamed insertion nor reference-only output. Name checks and encountered identity assertions apply to both associations. A matching carrier identity does not establish the requested reading, child's form or target membership. Interoperable discriminator numbers remain unspecified under (`open:composition:wire-leaf-registration`).

**Decision (Raw source result)** · `dec:graphql:retrieval-text` SDL and OPERATION return PNTextCandidate. Apply (`rule:evidence:wire-source-retention-and-retrieval`) to the source name and carry the source contents as CBOR text. Invalid UTF-8 is never carried with replacement characters; it receives the unrepresentable-candidate disposition of (`dec:graphql:retrieval-result-meaning`). A match does not establish source syntax or historical validity. Native CBOR text validity belongs to framing under (`dec:execution:framing-domain`); raw source bytes remain the separate blob subject of (`dec:composition:naming-exact-subject`).

**Decision (Result and finding meaning)** · `dec:graphql:retrieval-result-meaning` The declared flag selects PNUnique or PNMatches under (`dec:composition:mechanisms-cohorts`); unknown required naming support selects PNUnsupported. PNUnique's selected null candidate means scoped absence after completed enumeration. The scope string identifies the source's declared scope, not global discovery. An occurrence is its zero-based candidate ordinal written in canonical decimal. VERIFIED and HASH_MISMATCH refer to that occurrence's requested naming reading; MISSING is a scoped absence finding, not a fictional candidate. Preserve mismatching occurrence findings even when no candidate matched. A candidate whose naming reading completes, whether VERIFIED or HASH_MISMATCH, but whose bytes the selected carrier cannot represent, being CBOR material that fails native framing (including invalid UTF-8 text) or is not exactly one encoded item, or raw SDL or OPERATION material that is not valid UTF-8, is neither algorithm not supported, a scoped absence nor a member: the route returns no PNByNameResult arm, the pnByName field completes as a field error under (`rule:graphql:graphql-error-distinctions`), and the serving operation retains that candidate's occurrence finding as local evidence (`dec:execution:engine-result-ownership`). Completion follows (`dec:composition:mechanisms-enumeration-end`). The ordinal counts candidates in the source's logical chain across continuations, never arrival order. A member carries its first occurrence, and members and findings are presented by first occurrence under (`dec:operation:settled-finding-coordinates`). A completed enumeration with no matching candidate carries exactly one MISSING finding after every occurrence finding.

**Decision (Contract checks)** · `dec:graphql:retrieval-contract-findings` With a non-null expectation, report kind, edition, form, head syntax, namespace and version independently. PASS/FAIL establish the selected predicate's positive/negative result; UNSUPPORTED identifies missing required support, UNAVAILABLE missing evidence, and NOT_EVALUATED a requested check not performed. When selected, the contract field is null only if no agreement was requested. Name agreement remains separate: a matching wrong-kind item retains its name finding without becoming an admitted CDDL contract (`rule:documents:wire-query-agreement-checks`). Preparing its evaluator is a further purpose. See (`def:documents:admission-query-agreement`).

**Decision (Route contract finding coordinates)** · `dec:graphql:retrieval-contract-finding-coordinates` Each requested contract expectation has one route contract-check finding at each established candidate occurrence, or, when completed enumeration establishes scoped absence without any candidate occurrence, one finding for that absence with every status UNAVAILABLE; each carries the six independently inspectable statuses of (`dec:graphql:retrieval-contract-findings`), in kind, edition, form, head syntax, namespace and version order. This record supplies no aggregate success verdict and does not absorb the separate declared-name finding. Its stage is recorded graph/contract preparation (`def:operation:finding-stage-graph-contract-preparation`) and its Retrieval judgment position is zero: it compares the requested contract meaning with the supplied candidate, without preparing an evaluator or asserting admission. Its designated occurrence is the complete actual candidate root, including when its statuses make class 5 unrepresentable; for that absence it is the query binding requesting the candidate, or the contract-expectation binding when no query supplies that request. An unestablished candidate boundary invents no occurrence. At one designated occurrence, contract-check findings follow the requesting expectations in declared input order, starting at position zero; repeated explicit selections retain their preceding selection coordinates under (`dec:operation:settled-finding-coordinates`). Status fields are not additional finding slots, and equal candidate bytes do not merge distinct candidate occurrences. The first-occurrence sequence of occurrence findings and the scoped-absence finding after every occurrence finding remain those of (`dec:graphql:retrieval-result-meaning`). Class 5 retains its evidence, location and representability restrictions under (`rule:evidence:wire-finding-evidence-contract`) and (`rule:evidence:wire-route-contract-status-mapping`); inability to encode a finding changes neither its local place nor its statuses. The three examination conclusions of (`def:documents:admission-query-agreement`) retain (`tab:evidence:records-selection-propositions`), including their combined metadata proposition, and scalar document checks retain (`dec:graphql:scalar-forms-document-checks`). Fixing these input-derived positions makes equal completed questions agree without selecting by evaluation order (`[CONCEPT-inv:execution:the-settled-result-is-deterministic-for-equal-questions]`); retaining the six statuses and separate name and examination conclusions preserves (`[CONCEPT-inv:evidence:findings-stay-specific-to-their-evidence]`). These presentation coordinates neither reorder received response bytes nor replace their claimed context (`[CONCEPT-inv:presentation:order-findings-do-not-alter-validity-or-bytes]`), (`[CONCEPT-inv:evidence:an-answer-retains-its-claimed-context]`).

**Decision (Selected output agreement)** · `dec:graphql:retrieval-agreement` Bind each product key explicitly to its schema field and each sum arm to its concrete type. Runtime-arm evidence follows (`dec:evidence:records-runtime`). The interpretation core remains required: claimsUniqueness/complete/scope for unique and matches, claimsUniqueness/status for unsupported, occurrence/status for occurrence findings, and status for missing findings. At each visited abstract position the standard helper selects unconditional `__typename` and the required members of every possible arm. Status fields of different enum types in the finding union use distinct aliases to preserve GraphQL field-merging validity. Absent sufficient evidence leaves dependent checks unavailable. See (`tab:graphql:schema-agreement`), (`dec:graphql:schema-output-domain`), (`dec:cbor:foundation-prepared-inspection`).

**Decision (Omission scope)** · `dec:graphql:retrieval-optional-payloads` The standard products permit omission of candidate, members, findings, document, text, occurrence, contract and individual contract-check members only where their CDDL marks them optional. Omission asserts neither null, emptiness nor success. A selected GraphQL non-null field must still occur; CDDL optionality does not excuse a malformed response. The full helper selects all interpretation and payload members. Partial selections retain only the evidence actually returned. General alias/relational-output interpretation remains (`open:operation:output-occurrences`); these independent products do not settle it. See (`dec:graphql:schema-omission`), (`cav:graphql:schema-binding-limit`).

## Complete uses and bootstrap · `sec:graphql:retrieval-entries`

**Decision (Client and service uses)** · `dec:graphql:retrieval-entries` A client prepares the standard request with `schema.request(reference)` or elects `reference.follow(schema.via(wire))`, using (`def:operation:entries-request-preparation`), (`def:operation:entries-ask-check`) and (`dec:operation:remote-follow`). For reference-form construction, exact source, operation-name and material-operand selection follow (`dec:graphql:reference-request-construction`). The request helper selects the complete result and candidate/finding arms of (`dec:graphql:retrieval-result-meaning`), (`dec:graphql:retrieval-agreement`) and (`dec:graphql:retrieval-optional-payloads`). A service binds its chosen source to this route and delegates the acquisition to Composition within the enclosing operation. A recipient can instead examine supplied request/reply evidence through (`dec:evidence:records-examination-entry`), without acquiring anything or executing the remote service. The optional `.by_name(receiver, source)` of the "Bind a service" entry (`def:operation:entries-service-binding`) binds the supplied receiver and its source callable to the standard route, as illustrated by (`listing:operation:service-path`). The callable supplies the selected source contract of (`dec:adapters:source-service`), with custody and lifetime qualification under (`sig:operation:source-wire-custody`); it is not an ordinary field resolver, because Composition owns candidate acquisition and naming checks under (`[CONCEPT-dec:transport:completeness]`). Binding describes this source without invoking it. Its semantic invocations use (`dec:execution:question-dimensions`) and (`dec:execution:question-adapter-default`), including their closing-duty alternatives; this binding introduces no additional invocation for registration. Its input position is the binding-description member prescribed by (`def:graphql:service-entry-inputs`). The direct-declaration grammar and inclusion remain unspecified under (`open:execution:question-schema-declarations`) and (`open:graphql:schema-declaration-family`); the exact-SDL route retains its specified entry. For an admitted CDDL query, `schema.request(query)` uses (`dec:graphql:contract-retrieval-operation`) and (`def:graphql:contract-retrieval-operands`); constructing those request operands does not itself acquire material.

**Decision (Reference request construction)** · `dec:graphql:reference-request-construction` Reference-form requests reuse exactly the source octets and operation name PNRetrieveContract of (`def:graphql:contract-retrieval-source`), because its complete result and finding selections already expose every route alternative under (`dec:graphql:retrieval-result-meaning`). The variables map has the single text key request, whose input object has name, material and contract in that order. Name is the complete PNName reconstructed from the reference position's declared procedure and name kind and its exact digest bytes, without recomputing a digest. Contract is native null: a reference alone asks for no namespace/version agreement, unlike (`def:graphql:contract-retrieval-operands`). Material is native text CBOR when the reference's declared target is a CBOR value or document, SDL when it is SDL source, and OPERATION when it is executable operation source. This uses the reference position's contract, not the digest or `.read_as` override, because following preserves that position's meaning under (`dec:operation:remote-follow`). Where that contract leaves more than one of those material categories possible, the caller supplies `.material(kind)` on `schema.request(reference)` or on `reference.follow(schema.via(wire))`; it is a member of the reference request description, not another root input. Kind is one of those three enum spellings and must agree with every material restriction of the declared position. A missing choice for an ambiguous position, an unknown kind or a conflicting explicit choice is an invalid description diagnosed on running before any wire invocation under (`dec:operation:description`). It ends as a finished disposition with no request, not as an independent stop, because it judges the request's validity (`[CONCEPT-def:execution:independent-operational-stop]`); no material is guessed from a blob name. A declared target that permits none of these categories finishes as unsupported under (`dec:operation:remote-follow`). An agreeing explicit choice for an already determined category leaves the generated request unchanged. Request preparation and remote following use this same construction, so their source, operation name and native variables agree for the same reference and material selection. These operands retain (`dec:graphql:retrieval-input`) and the enclosing request encoding; no extra contract expectation is inferred.

**Decision (Received result checking)** · `dec:graphql:retrieval-received-checks` Associate the reply with the exact retained request, expected name, material and contract expectation. Check returned flag/arm consistency, candidate payload names and direct-byte cohort consistency; duplicate set members and incompatible branches are contradictions, not repaired output. Remote VERIFIED, complete and scope values remain claims alongside local findings. The interpretation of remote claims follows (`def:composition:mechanisms-source-scope`). Missing selected material limits the local result rather than proving absence.

**Decision (Fixed-compatible bootstrap domain)** · `dec:graphql:retrieval-bootstrap-domain` The standard bootstrap uses locally prepared fixed definitions from this source roster and supported carrier/naming meanings. Accept a remote pin only when its requested namespace/version and checked named contract agree with that locally known definition; familiar type or field names do not establish compatibility. Reject substituted or incompatible pins from this domain, and retain unavailable interpretation when necessary conversion support is missing. This is the supported domain of (`dec:operation:bootstrap`) for the standard route; it accepts no remotely declared meaning as its own proof. See (`dec:graphql:schema-contract-association`), (`dec:graphql:scalar-forms-preparation`).

**Decision (Acquiring checking preparation)** · `dec:graphql:retrieval-checking-preparation` The caller selects pins and destination policy through (`dec:operation:prepare-checking`). Narrow returned-contract name/form/head agreement can establish a contract before the enclosing reply has enough evidence for complete GraphQL conformance. Retain the enclosing obligations as unavailable rather than demand circular full-reply proof or trust the reply unchecked. Additional references cannot enlarge the selected acquisition roster. Supplied-material preparation remains independently usable. See (`dec:graphql:schema-acquisition`).

**Definition (Evidence handoff)** · `def:graphql:retrieval-evidence-handoff` Downstream checking and execution receive exact retained bytes, their original source, the requested complete name, selected scope, every relevant occurrence finding and actual local completion evidence separately from remote claims. Typed follow preserves the reference's position contract and any separately selected local definition. Fixed response content and operation observations use the shared boundary; this route adds no progress driver or custody protocol (`dec:operation:remote-follow`), (`dec:operation:scoped-completion`). See (`dec:composition:foundation-reference-type-provider`), (`cav:documents:admission-target-dependency`).

**Table (Catalogue coverage)** · `tab:graphql:retrieval-questions` These are selections from (`tab:execution:question-catalogue`) and (`tab:execution:question-inclusion`). These purpose selections describe accounted questions. Independently requested held-value operations require facility classification, complete bounds and fitting signatures under (`[CONCEPT-def:execution:plain-held-value-operations]`), (`rule:execution:plain-value-extent`) and (`open:cbor:held-value-operations`); possession does not exempt interpretation, naming, following or delivery. See (`open:cbor:foundation-held-value-qualification`). Each row cites its complete Decision; the table indexes those statements by Purpose.

|Purpose|Decision|
|-------|--------|
|Prepare standard request|(`dec:graphql:retrieval-questions-prepare-standard-request`)|
|Serve by-name selection|(`dec:graphql:retrieval-questions-serve-by-name-selection`)|
|Examine received reply|(`dec:graphql:retrieval-questions-examine-received-reply`)|
|Remote typed follow|(`dec:graphql:retrieval-questions-remote-typed-follow`)|
|Acquire selected contracts|(`dec:graphql:retrieval-questions-acquire-selected-contracts`)|

**Decision (Retrieval catalogue coverage: Prepare standard request)** · `dec:graphql:retrieval-questions-prepare-standard-request` Purpose: Prepare standard request. Questions admitted: The Request preparation inclusion (`dec:execution:question-inclusion-request-preparation`). Checked schema preparation is also independently requestable; when a checking-preparation description supplies the schema input, its preparation is included at the place prescribed by that inclusion. Grounding and scope follow (`tab:graphql:retrieval-questions`).

**Decision (Retrieval catalogue coverage: Serve by-name selection)** · `dec:graphql:retrieval-questions-serve-by-name-selection` Purpose: Serve by-name selection. Questions admitted: The Execute and Live follow and typed read inclusions (`dec:execution:question-inclusion-execute`), (`dec:execution:question-inclusion-live-follow-and-typed-read`). Grounding and scope follow (`tab:graphql:retrieval-questions`).

**Decision (Retrieval catalogue coverage: Examine received reply)** · `dec:graphql:retrieval-questions-examine-received-reply` Purpose: Examine received reply. Questions admitted: The Resident examination inclusion (`dec:execution:question-inclusion-resident-examination`). Grounding and scope follow (`tab:graphql:retrieval-questions`).

**Decision (Retrieval catalogue coverage: Remote typed follow)** · `dec:graphql:retrieval-questions-remote-typed-follow` Purpose: Remote typed follow. Questions admitted: The Ask/check or remote typed follow inclusion (`dec:execution:question-inclusion-ask-check-or-remote-typed-follow`). Grounding and scope follow (`tab:graphql:retrieval-questions`).

**Decision (Retrieval catalogue coverage: Acquire selected contracts)** · `dec:graphql:retrieval-questions-acquire-selected-contracts` Purpose: Acquire selected contracts. Questions admitted: The Acquiring checking preparation inclusion (`dec:execution:question-inclusion-acquiring-checking-preparation`). Grounding and scope follow (`tab:graphql:retrieval-questions`).

## Qualification · `sec:graphql:retrieval-qualification`

**Verification (Route controls)** · `verif:graphql:retrieval-controls` Generate and independently decode every contract and query with real digest-linked carriers under (`[CONCEPT-cav:testing:independent-oracle]`). Check unknown naming support, ill-formed name identifiers, malformed widths, material/expectation mismatches and invalid UTF-8 before candidate handoff. Exercise unique absence, late conflicts in both profiles, false-flag empty/singleton sets, repeated identical bytes, mismatches and incomplete enumeration through Composition. Check full selections, optional omission, missing required core, aliases, unavailable runtime evidence and contradictory branch flags without adding fields to a received answer. Use hostile pins: same namespace with different named bytes, wrong version, altered carrier meaning and missing conversion; none qualifies by its spelling alone. Test narrow contract admission beside an incompletely checkable reply, retained remote claims without local End, exact byte/source handoff and acquisition-free supplied examination. Common operation controls remain (`tab:operation:witnesses`). A fixture chain of the standard route counts toward the carrier controls wherever it contains the carrier under test; a carrier the route does not exercise needs a vector of its own (`verif:transport:wire-form-controls`). Verify (`listing:graphql:contract-retrieval-operation`) against the published route SDL, including both fragment definitions, every abstract arm, exact alias bindings and all six contract checks. Check the helper source octets independently of its printer and reconstruct the native request from an independently specified query body and digest. Exercise version components above the GraphQL Int range but inside uint, and reject missing/null operands, stringified versions, literal PNName/PNVersion substitutions, wrong reference kinds and invalid widths under the selected support. Hold two query fields fixed while varying the third and verify its distinct request operand and agreement evidence. Preserve mismatching-name findings beside matching metadata, matching-name findings beside wrong kind or metadata, unavailable checks, scoped absence, unsupported naming and field-error outcomes. A returned text candidate or false uniqueness arm for the fixed CDDL request remains a contradiction despite the source selecting its fields. Compare exact generated source, operation name and native variables for declared CBOR, SDL and operation targets in both request preparation and remote follow. Exercise missing, conflicting and unknown material elections, requiring finished rejection at the bound-reference role with no request or wire call; an opaque target outside all three categories must finish unsupported. Count the by-name callable as the source invocation, with no preceding factory call, and preserve its FetchFailure disposition.

**Signature (Retrieval support binding)** · `sig:testing:retrieval-support` In this facility’s `test_support` module under (`dec:testing:support-selection`), `RetrievalCase = TestCase<RetrievalInput, RetrievalFault, RetrievalExpected>` and `RetrievalSnapshot = Snapshot<RetrievalFault, RetrievalBoundary, RetrievalEvidence>` instantiate (`sig:testing:case-carrier`) and (`sig:testing:snapshot-carrier`) through (`dec:testing:carrier-boundary`). RetrievalInput and RetrievalExpected are defined under (`def:testing:retrieval-support-records`), RetrievalBoundary and RetrievalEvidence under (`def:testing:retrieval-support-observation`). The owner bindings are RetrievalControl, RetrievalObserver, RetrievalSetupError and RetrievalObservationError under (`sig:testing:support-functions`), with roster `retrieval_cases()` and preparation function `prepare`. RetrievalFault is the closed enum HostilePin, MissingRequiredCore, WrongArm, FalseRemoteCompletion. The actual exercised boundary is: prepare_request, serve_by_name and check_reply use the actual standard retrieval route (`verif:graphql:retrieval-controls`). `inspect(predicates: &[RetrievalPredicate])` returns `Result<Inspection, RetrievalObservationError>`; the predicate variants are RequestBound, CandidateOriginal, ScopeHonest, with their state matrix under (`def:testing:retrieval-support-observation`).

**Definition (Retrieval support record fields)** · `def:testing:retrieval-support-records` RetrievalInput contains the admitted query, native request operands, selected scope and real source continuations, and independently named contracts, with the selected prepare_request, serve_by_name or check_reply operation; the subject of check_reply is the received reply under (`dec:graphql:retrieval-received-checks`), and a further operand of serve_by_name is the trusted host facts and application context under (`def:graphql:serving-entry-inputs`). RetrievalExpected retains the expected candidate/findings arms, expected product disposition, retained result fields and ordered observation boundaries. Each selected fault has exactly one neighbour; missing or duplicate neighbour selection is InvalidCase. These are the owner-typed parameters of (`sig:testing:retrieval-support`), using actual product values and handles under (`dec:testing:bounded-support-plans`) and independently authored expectations under (`def:testing:independent-case`).

**Definition (Retrieval observation and inspection)** · `def:testing:retrieval-support-observation` RetrievalBoundary identifies the semantic role boundaries that the operations and controls bound by (`sig:testing:retrieval-support`) reach; RetrievalEvidence retains the actual selected inputs and results at those boundaries in the corresponding owner types under (`def:testing:control-observation`). The inspection state matrix is Prepared: RequestBound; Held: RequestBound and CandidateOriginal; Terminal: ScopeHonest. Each violation retains its actual occurrence and the governing adopted invariant under (`def:testing:owner-inspection`); the common applicability and enforcement limits follow (`dec:testing:facility-support-bindings`). An incomplete or stopped state exposes only established evidence.
