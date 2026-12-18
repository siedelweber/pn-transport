# Bounded GraphQL over CBOR · `spec:graphql:bounded-parser-design`

**Specification (First-cut parser design)** · `spec:graphql:bounded-parser-scope` This document describes the existing bounded parser and upstream re-export integration. It is not the completed design for the library-owned CBOR-native value, rules, execution or checking boundary; target obligations are in the transport basis and layer requirements, and the executable rules boundary is specified by (`spec:graphql:executable-rules-design`).

## Stage and limits API · `sec:graphql:bounds-api`

**Signature (Bounded parser stages)** · `sig:graphql:bounds-api` The existing parser stages and eight finite limits are a local bounded API, not the complete execution/check allowance. Honor an explicitly supplied allowance, including exhaustion; fallback defaults apply only when none is supplied. The target interface uses library-owned types and outcomes; how local counters participate remains accounting design work (`rule:execution:caller-allowance-and-fallback`), (`rule:compatibility:engine-independent-public-vocabulary`).

**Algorithm (Lexical source walk)** · `alg:graphql:lexical-walk` Precheck source bytes, then scan the whole source before parsing. Follow the admitted grammar's BOM, line-comment, block-string and escaped-delimiter forms; at each position preserve lexical error or closer, token and nesting order. Check before each push or charge, refuse incomplete tokens and unclosed delimiters at end, and use the same `Limits` carried by all later stages (`rule:graphql:source-accounting`), (`assum:graphql:parser-grammar`).

**Algorithm (Reachable fragment graph)** · `alg:graphql:fragment-graph` Select the operation first. Walk only its syntactically reachable fragment spreads with active-cycle detection, completed-fragment memoization, a token-bounded stack and fallible reservations. A missing definition or active cycle refuses before recursive expansion; an unreachable definition is left for the default-document restriction rather than independently validated (`rule:graphql:phase-order`), (`rule:graphql:default-document`).

**Algorithm (Unpruned expansion)** · `alg:graphql:expansion` Count every reached occurrence of a field, alias, root and repeated spread before merging fields or applying directive pruning. Roots have depth one and inline fragments add none. Charge the limits before work, call the nonfallible inspection hook at the selected directive and field positions, and do not perform schema or scalar validation inside the count (`rule:graphql:selection-counting`), (`def:graphql:limits`).

**Algorithm (Default-document check)** · `alg:graphql:document-bound` After graph and expansion checks, compare the selected operation with the document's operation and fragment definitions: one operation and every fragment syntactically reachable are required. The consuming `check_default` produces the only `Admitted`; a caller cannot substitute another limit set or expose an uncounted document through the checked route. This ordered result supports the bounded-validation argument without claiming linear validation or interruptibility (`rule:graphql:default-document`), (`arg:graphql:validation-bound`).

## Refusals and evidence · `sec:graphql:refusals`

**Table (Typed parser refusals)** · `tab:graphql:refusals` The library reports these causes without consumer message classes or ceiling keys; the current node maps them at its call boundary under (`[PEERNETWORK-amend:api:control-message-errors]`), (`rule:graphql:phase-order`).

|Library cause|Current consumer mapping|
|-------------|------------------------|
|LexicalSyntax, ParserSyntax|Malformed, null ceiling|
|ParserDepth, DefaultDocument|Unsupported, null ceiling|
|Limit(SourceBytes, Tokens, SourceNesting, SelectionDepth, RootSelections, Fields, Aliases, FragmentWork)|Unsupported with the corresponding declared ceiling key|
|OperationSelection, MissingFragment, FragmentCycle, GraphWalkLimit|Invalid, null ceiling|
|Allocation|ResourceLimit, null ceiling|

**Verification (Focused parser controls)** · `verif:graphql:focused-controls` The parser commit owes a neutral lexical agreement control for BOM, CR/LF comments and escaped block strings; cap/excess and an earlier malformed closer before later excess; typed parser-depth refusal and admitted neighbour; missing and cyclic fragments before expansion, a selected extra operation followed by default refusal and an admitted one-operation neighbour, and unreachable-definition refusal; repeated spreads, aliases and directive-pruning examples that count before pruning with hook order and exact/one-below limits. The consumer retains its byte messages, cancellation, cost, validation, directive flags and execution witnesses; these controls alone establish no engine execution (`alg:graphql:lexical-walk`), (`alg:graphql:fragment-graph`), (`alg:graphql:expansion`).

**Caveat (Resource evidence)** · `cav:graphql:resource-evidence` Existing reservation controls cover only the named parser stacks and vectors. Dependency parsing, inspection callbacks and other uncounted work prevent a whole-library allowance claim; library-owned work must receive accounting coverage. Any callback-interior exclusion beyond resolver internals requires an explicit boundary (`rule:execution:counted-library-work`).

**Verification (Closure admission before code)** · `verif:graphql:closure-admission` Source, licence, compiler, native/unsafe-operation and closure checks remain required when the GraphQL parser family changes. Such evidence does not establish a CBOR-native value boundary, and an exposed normal serde_json representation edge is not justified by the absence of a JSON serializer. Check the parser selection for public upstream-type leakage (`rule:graphql:pure-cbor-exchange`), (`rule:compatibility:engine-independent-public-vocabulary`).

## Parser syntax exposure · `sec:graphql:parser-exposure`

**Signature (Parser syntax exposure)** · `sig:graphql:parser-api` The parser re-export and Admitted accessors expose upstream syntax types. The target public interface exposes library-owned contracts, with one internal CBOR-native engine pin and replaceable execution. The public upstream syntax paths remain migration debt until the Rules source-parsing entry (`dec:graphql:rules-entries`), with its executable reader integration qualified under (`open:graphql:rules-syntax-binding`), replaces them (`rule:compatibility:engine-independent-public-vocabulary`), (`cav:compatibility:public-present-exports`).

**Verification (Independent parser consumer)** · `verif:graphql:reexport-consumer` The isolated consumer witnesses the upstream parser re-export and its parse result. Replacement-boundary evidence shows library-owned declarations without execution-internal types or conventions, with native value contracts and the response bound to the exact SDL of its admitted view. This parser witness does not prove the new boundary (`rule:compatibility:engine-independent-public-vocabulary`).
