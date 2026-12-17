# GraphQL over CBOR integration · `guide:graphql:integration`

**Document (Parser-first integration)** · `guide:graphql:integration-route` This guide covers the built parser helper and present consumer integration, not the complete library exchange. Consumer validation, cost admission and byte presentation in that integration are gaps relative to library ownership; domain meaning, resolver behavior, deployment, cancellation and wire remain consumer concerns (`rule:graphql:rules-ownership`), (`rule:execution:library-owned-async-first-execution`), (`rule:execution:consumer-executor-and-wire`).

## Checked document sequence · `sec:graphql:integration-sequence`

**Algorithm (Consumer parser sequence)** · `alg:graphql:consumer-sequence` The recorded parser sequence is a compatibility example for the current helper. It does not authorize exposing upstream syntax types in new contracts or delegating shared validation and cost admission permanently to consumers. The target consumer supplies operation, CBOR variables, schema declarations and stable CDDL meaning contracts, resolver behavior, executor and wire through library-owned interfaces; the admitted view's SDL is published as served (`rule:graphql:rules-ownership`), (`rule:execution:library-owned-async-first-execution`), (`rule:compatibility:engine-independent-public-vocabulary`).

**Example (A refusing neighbour)** · `ex:graphql:refusing-neighbour` Beside the admitted one-operation example, `mutation One { root { child } } mutation Two { root { child } }` selected with `Some("One")` must reach `DefaultDocument` after graph and count, before dependency validation. A source with a missing reached fragment instead refuses `MissingFragment` at graph, and a token ceiling one below the lexical need refuses `Limit(Tokens)` before parse. These neighbours distinguish document, graph and lexical causes without a resolver or schema (`rule:graphql:default-document`), (`verif:graphql:focused-controls`).

**Algorithm (Optional engine use)** · `alg:graphql:engine-use` The upstream import and macro path describe the current integration witness only. Target consumer declarations use the library's own execution, value and derive vocabulary; the response binds the exact faithful SDL of its admitted view, and stable CDDL contracts remain the authority for meaning. The old public paths lie outside the designed surface and are replaced by their owners' entries (`cav:compatibility:public-present-exports`); declared exchange semantics are preserved under the new boundary (`rule:graphql:sdl-published-as-served`), (`rule:compatibility:engine-independent-public-vocabulary`).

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
