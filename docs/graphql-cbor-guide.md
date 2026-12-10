# GraphQL over CBOR integration · `guide:graphql:integration`

**Document (Parser-first integration)** · `guide:graphql:integration-route` This guide describes the built pn-graphql-cbor parser boundary. A consumer supplies finite `Limits`, runs the ordered stages of (`sig:graphql:bounds-api`), maps their typed refusals at its own boundary and validates only the returned `Admitted` document. It retains schema, resolver, edition, cancellation, deadline, cost, byte presentation and HTTP decisions (`dec:graphql:library-direction`), (`cav:graphql:scope`).

## Checked document sequence · `sec:graphql:integration-sequence`

**Algorithm (Consumer parser sequence)** · `alg:graphql:consumer-sequence` For a neutral source such as `mutation One { root { child } }`, set explicit nonzero source, token, nesting, selection-depth, root, field, alias and fragment-work ceilings. Observe the consumer's cancellation/deadline boundary, call `lexical(source, &limits)`, observe again, then `parse`, `select(&parsed, Some("One"))`, `graph`, `count` with bounded flag observation, and `check_default`, observing the consumer boundary between calls. Use only `Admitted::source`, `document`, `operation`, `counts` and `reaches` for later validation; pass the admitted source and selected operation name to the engine request, which parses that source again. The checked result carries the original source and one limit set. The consumer maps a `Limit(Tokens)` to its own lexical_tokens key and a typed `ParserDepth` to Unsupported with no key; the library supplies neither message (`sig:graphql:bounds-api`), (`tab:graphql:refusals`), (`rule:graphql:phase-order`).

**Example (A refusing neighbour)** · `ex:graphql:refusing-neighbour` Beside the admitted one-operation example, `mutation One { root { child } } mutation Two { root { child } }` selected with `Some("One")` must reach `DefaultDocument` after graph and count, before dependency validation. A source with a missing reached fragment instead refuses `MissingFragment` at graph, and a token ceiling one below the lexical need refuses `Limit(Tokens)` before parse. These neighbours distinguish document, graph and lexical causes without a resolver or schema (`rule:graphql:default-document`), (`verif:graphql:focused-controls`).

**Algorithm (Optional engine use)** · `alg:graphql:engine-use` When the optional `engine` selection is admitted, depend on pn-graphql-cbor with default features off and `engine` enabled, import schema types and `Object` and `SimpleObject` macros through `pn_graphql_cbor::engine`, value types through `pn_graphql_cbor::value` and syntax through `pn_graphql_cbor::parser`. The engine already re-exports those derive macros; no separate derive path is needed. Give the macros the absolute `crate = "::pn_graphql_cbor::engine"` option. Build the schema and attach any extension in the consumer; use `engine::async_trait::async_trait` for its extension implementation. This re-export selects one family pin and does not provide byte entry, resolver policy or HTTP service (`sig:graphql:engine-api`), (`verif:graphql:reexport-consumer`).

## Verification route · `sec:graphql:integration-verification`

**Algorithm (Verifying the integration)** · `alg:graphql:verification` At the parser commit, run the focused lexical, graph, expansion, default-document and typed-refusal controls, including each exact and one-below allowance; then run the producer's full entry with the new package selected. At the re-export commit, run the separate consumer test, formatting and warning-denied lint selections with the engine feature, plus package-alone metadata for both feature states. At consumer uptake, compare its old and new byte, message class, ceiling key and refusal-order witnesses before replacing direct family dependencies (`verif:graphql:focused-controls`), (`verif:graphql:reexport-consumer`), (`rule:practice:consumer-notice`).

**Table (Verification batteries)** · `tab:graphql:batteries` The parser, engine and independent witness rows run for the built eighth member and its isolated consumer (`alg:graphql:verification`).

|Selection|Command|
|---------|-------|
|Parser build|`cargo build --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features`|
|Parser lint|`cargo clippy --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --no-deps -- -D warnings`|
|Parser tests and docs|`cargo test --offline --locked --profile gate -p pn-graphql-cbor --no-default-features` and `cargo test --offline --locked --profile gate -p pn-graphql-cbor --no-default-features --doc`|
|Engine selection|The corresponding build, lint, test and doc commands with `--no-default-features --features engine`|
|Independent re-export|`cargo test --offline --locked --manifest-path packages/graphql-cbor/tests/reexport-consumer/Cargo.toml` and its formatting and warning-denied Clippy rows|
