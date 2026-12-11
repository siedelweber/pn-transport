# Transport invariants · `spec:transport:transport-invariants-record`

**Document (Scope and grounds)** · `guide:transport:transport-invariants-scope` This record states and argues the first fourteen adopted target properties. Their counterexamples and proposed observations describe what would test them; they are not claims of completed implementation evidence.

## A name keeps its declared promise · `sec:transport:transport-invariants-a-name-keeps-its-declared-promise`

**Argument (A name keeps its declared promise grounds)** · `arg:representation:a-name-keeps-its-declared-promise-grounds` A digest alone cannot tell a reader whether retained bytes are the object of the claim or whether a value can reproduce them; confusing those promises makes a successful check misleading. Equal decoded meanings do not make different named bytes identical.

**Invariant (A name keeps its declared promise)** · `inv:representation:a-name-keeps-its-declared-promise` Every library naming or name-checking claim concerns exact byte identity under its declared name kind, and promises reproduction from a value only under an identified deterministic profile that covers that value (`arg:representation:a-name-keeps-its-declared-promise-grounds`), (`dec:transport:invariant-contract`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`), (`prin:evidence:make-evidence-inspectable-without-enlarging-its-claim`), (`sec:transport:transport-vision-1-the-vision`), (`sec:transport:vision-four-dependencies`).

**Counterexample (A name keeps its declared promise violation)** · `cex:representation:a-name-keeps-its-declared-promise-violation` A reader sees sorted map bytes with a blob name and reports that decoding and re-encoding the value will reproduce the name, although no reproducible form was declared.

**Verification (A name keeps its declared promise observation)** · `verif:representation:a-name-keeps-its-declared-promise-observation` Exercise blob and reproducible names with the same digest, and check that their reported promises remain distinct; attempt value-based checking with an absent or unsupported profile and confirm that no reproducibility claim is made.

## Faithful representation retains presentation · `sec:transport:transport-invariants-faithful-representation-retains-presentation`

**Argument (Faithful representation retains presentation grounds)** · `arg:representation:faithful-representation-retains-presentation-grounds` Faithful encoding loses its purpose if representation handling silently sorts or reshapes a producer's value, especially where its shape is not a compiled application type.

**Invariant (Faithful representation retains presentation)** · `inv:representation:faithful-representation-retains-presentation` Faithful representation handling preserves the producer's order and shape, including dynamically shaped values, without imposing a deterministic form on them (`arg:representation:faithful-representation-retains-presentation-grounds`), (`dec:transport:invariant-contract`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:presentation:preserve-the-presentation-of-an-answer`), (`sec:transport:transport-vision-1-the-vision`), (`sec:transport:vision-four-dependencies`).

**Counterexample (Faithful representation retains presentation violation)** · `cex:representation:faithful-representation-retains-presentation-violation` A faithful map supplied in the order `title`, `payload`, `evidence` is emitted alphabetically, or an unfamiliar nested shape is flattened because no compiled type represents it.

**Verification (Faithful representation retains presentation observation)** · `verif:representation:faithful-representation-retains-presentation-observation` Pass ordered, dynamically shaped values through the faithful representation boundary and compare order and structure; compare values and presentation rather than demanding identical bytes from every faithful re-encoding.

## Admitted values survive the native boundary · `sec:transport:transport-invariants-admitted-values-survive-the-native-boundary`

**Argument (Admitted values survive the native boundary grounds)** · `arg:graphql:admitted-values-survive-the-native-boundary-grounds` A native value contract is ineffective if execution or tooling can only carry it by silently discarding tags, byte-string identity or numeric information.

**Invariant (Admitted values survive the native boundary)** · `inv:graphql:admitted-values-survive-the-native-boundary` Every value admitted by its declared contract retains that contract's value distinctions across the library's public value, execution and representation boundaries (`arg:graphql:admitted-values-survive-the-native-boundary-grounds`), (`dec:transport:invariant-contract`), (`prin:graphql:native-representation-serves-graphql-meaning`), (`prin:representation:deterministic-spelling-preserves-distinctions`), (`sec:transport:transport-vision-1-the-vision`).

**Counterexample (Admitted values survive the native boundary violation)** · `cex:graphql:admitted-values-survive-the-native-boundary-violation` An admitted exact decimal becomes an inexact float inside execution, or a byte string becomes indistinguishable from an ordinary text string on output.

**Verification (Admitted values survive the native boundary observation)** · `verif:graphql:admitted-values-survive-the-native-boundary-observation` Supply byte strings, tagged values, large integers and exact decimals through declared custom-scalar contracts and compare their admitted distinctions at the boundaries, accounting separately for explicitly required coercion and numeric-union selection.

## Representation does not change operation meaning · `sec:transport:transport-invariants-representation-does-not-change-operation-meaning`

**Argument (Representation does not change operation meaning grounds)** · `arg:graphql:representation-does-not-change-operation-meaning-grounds` Native encodings are useful only if validation, coercion, null propagation and error interpretation still describe the GraphQL operation the caller supplied.

**Invariant (Representation does not change operation meaning)** · `inv:graphql:representation-does-not-change-operation-meaning` The library's admission and completion of an operation preserve GraphQL's semantic distinctions and the declared scalar boundaries, independently of the richer CBOR representations available inside those boundaries (`arg:graphql:representation-does-not-change-operation-meaning-grounds`), (`dec:transport:invariant-contract`), (`prin:graphql:native-representation-serves-graphql-meaning`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:architecture:replaceable-parts-serve-one-centre`), (`sec:transport:transport-vision-1-the-vision`), (`sec:transport:vision-four-dependencies`).

**Counterexample (Representation does not change operation meaning violation)** · `cex:graphql:representation-does-not-change-operation-meaning-violation` CBOR undefined is treated as an omitted variable, explicit null is treated as absence, or an integer accepted for a Float input causes a Float result to be emitted as an integer.

**Verification (Representation does not change operation meaning observation)** · `verif:graphql:representation-does-not-change-operation-meaning-observation` Compare omission with null, pre-execution failure with root-null execution failure, and source locations with response paths; check coercion, result types, error extensions and rejection of richer shapes outside declared scalar or document boundaries.

## Every SDL-defined type has its pinned meaning contract · `sec:transport:transport-invariants-every-sdl-defined-type-has-its-pinned-meaning-contract`

**Argument (Every SDL-defined type has its pinned meaning contract grounds)** · `arg:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract-grounds` A type defined by the published SDL without a contract leaves readers unable to interpret its values; limiting contracts to scalars leaves object, interface, union, enum and input-object meanings unbound. Built-in scalars and introspection types instead obtain their meaning from the GraphQL specification through the library's fixed forms, avoiding a second specification departure or a contract not pinned by the SDL's name.

**Invariant (Every SDL-defined type has its pinned meaning contract)** · `inv:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract` Every named type the published SDL defines, including the library's opt-in scalars, has an identified CDDL meaning contract pinned through its published SDL, and contract discovery preserves that binding (`arg:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract-grounds`), (`dec:transport:invariant-contract`), (`prin:graphql:native-representation-serves-graphql-meaning`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`), (`sec:transport:transport-vision-1-the-vision`), (`sec:transport:vision-four-dependencies`).

**Counterexample (Every SDL-defined type has its pinned meaning contract violation)** · `cex:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract-violation` A schema is accepted with a contractless consumer object type, or discovery substitutes another contract version for the one pinned by the type's CDDL query document.

**Verification (Every SDL-defined type has its pinned meaning contract observation)** · `verif:graphql:every-sdl-defined-type-has-its-pinned-meaning-contract-observation` Remove the CDDL query document from each kind of named type defined by the published SDL and confirm schema refusal; compare each remaining query document's namespace, three-part version and CDDL document name with the fetched document and its directives, using scalar introspection when available and published SDL for non-scalars. Confirm that built-in scalars and introspection types require no CDDL query document and retain their specification-defined meaning and decided encodings through the library's fixed forms.

## The consumer contract is independent of the engine · `sec:transport:transport-invariants-the-consumer-contract-is-independent-of-the-engine`

**Argument (The consumer contract is independent of the engine grounds)** · `arg:execution:the-consumer-contract-is-independent-of-the-engine-grounds` Replacing the interim engine cannot preserve consumers if engine-specific types or derive conventions have become the public contract they depend on.

**Invariant (The consumer contract is independent of the engine)** · `inv:execution:the-consumer-contract-is-independent-of-the-engine` Consumer use of the library's public execution, value and derive contracts requires no dependence on the interim engine's internal types or conventions (`arg:execution:the-consumer-contract-is-independent-of-the-engine-grounds`), (`dec:transport:invariant-contract`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:architecture:replaceable-parts-serve-one-centre`), (`prin:compatibility:compatibility-promises-have-distinct-subjects`), (`sec:transport:transport-vision-1-the-vision`), (`sec:transport:vision-how-parts-fit`).

**Counterexample (The consumer contract is independent of the engine violation)** · `cex:execution:the-consumer-contract-is-independent-of-the-engine-violation` A consumer resolver must name an interim-engine-only value type, so replacing that engine requires rewriting the consumer's schema code.

**Verification (The consumer contract is independent of the engine observation)** · `verif:execution:the-consumer-contract-is-independent-of-the-engine-observation` Inspect the public contract and representative consumer declarations for required engine-specific dependencies; compare what the same declarations require under two implementations of the library boundary, without requiring identical resolver side effects.

## Published SDL pins layout and meaning contracts · `sec:transport:transport-invariants-published-sdl-pins-layout-and-meaning-contracts`

**Argument (Published SDL pins layout and meaning contracts grounds)** · `arg:execution:published-sdl-pins-layout-and-meaning-contracts-grounds` An engine printer must not rename an unchanged schema, while a changed meaning contract must not hide behind an unchanged layout; published SDL pins layout directly and exact meanings through its CDDL query documents.

**Invariant (Published SDL pins layout and meaning contracts)** · `inv:execution:published-sdl-pins-layout-and-meaning-contracts` Every schema the library executes against or binds to an answer uses published SDL as the authority for types and layout, with consumer types and resolver declarations consistent with it and meaning for the types the published SDL defines supplied by the CDDL contracts it pins through its query documents (`arg:execution:published-sdl-pins-layout-and-meaning-contracts-grounds`), (`dec:transport:invariant-contract`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`), (`prin:evidence:make-evidence-inspectable-without-enlarging-its-claim`), (`prin:architecture:replaceable-parts-serve-one-centre`), (`sec:transport:vision-four-dependencies`), (`sec:transport:vision-how-parts-fit`).

**Counterexample (Published SDL pins layout and meaning contracts violation)** · `cex:execution:published-sdl-pins-layout-and-meaning-contracts-violation` A printer replaces the kept SDL during engine replacement, or a type's CDDL meaning changes without updating its pinned query document and therefore the published SDL's identity.

**Verification (Published SDL pins layout and meaning contracts observation)** · `verif:execution:published-sdl-pins-layout-and-meaning-contracts-observation` Hold published SDL and pinned contracts fixed across engine replacement and compare bindings; reject type or resolver-declaration mismatches, and change a pinned contract while retaining layout to check that the updated query document changes the SDL's bytes and name.

## The allowance bounds library work and resolver calls · `sec:transport:transport-invariants-the-allowance-bounds-library-work-and-resolver-calls`

**Argument (The allowance bounds library work and resolver calls grounds)** · `arg:execution:the-allowance-bounds-library-work-and-resolver-calls-grounds` A caller's allowance cannot bound the library if its work or calls escape accounting, but a resolver's internal I/O and loops remain the consumer's responsibility rather than work the library controls.

**Invariant (The allowance bounds library work and resolver calls)** · `inv:execution:the-allowance-bounds-library-work-and-resolver-calls` All of the library's own work for a requested execution or check, including fetches, checks and every resolver call it makes, is counted against and constrained by the caller-supplied allowance or, where none was supplied, the library default, with no further resolver calls once that allowance is spent (`arg:execution:the-allowance-bounds-library-work-and-resolver-calls-grounds`), (`dec:transport:invariant-contract`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:composition:compose-documents-without-dissolving-their-boundaries`), (`sec:transport:vision-four-dependencies`).

**Counterexample (The allowance bounds library work and resolver calls violation)** · `cex:execution:the-allowance-bounds-library-work-and-resolver-calls-violation` The library issues another resolver call after exhaustion, or performs repeated contract fetches without charging its work and calls to the caller's allowance.

**Verification (The allowance bounds library work and resolver calls observation)** · `verif:execution:the-allowance-bounds-library-work-and-resolver-calls-observation` Compare the library's work and resolver-call counts with the applicable allowance and confirm that exhaustion prevents further calls; separately exercise a resolver that performs I/O or loops within one call, without claiming that the library bounds, cancels or accounts for those internal actions.

## Exhaustion cannot masquerade as completion · `sec:transport:transport-invariants-exhaustion-cannot-masquerade-as-completion`

**Argument (Exhaustion cannot masquerade as completion grounds)** · `arg:execution:exhaustion-cannot-masquerade-as-completion-grounds` Resource limits say what work could be completed, not whether a resolver's domain answer is false or whether unfinished evidence is sufficient.

**Invariant (Exhaustion cannot masquerade as completion)** · `inv:execution:exhaustion-cannot-masquerade-as-completion` Any result curtailed by allowance exhaustion is distinguishable as exhaustion and is never represented as a domain error or a complete answer (`arg:execution:exhaustion-cannot-masquerade-as-completion-grounds`), (`dec:transport:invariant-contract`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:composition:compose-documents-without-dissolving-their-boundaries`), (`prin:evidence:make-evidence-inspectable-without-enlarging-its-claim`), (`sec:transport:vision-four-dependencies`), (`sec:transport:vision-how-parts-fit`), (`sec:transport:transport-vision-4-tensions-and-limits`).

**Counterexample (Exhaustion cannot masquerade as completion violation)** · `cex:execution:exhaustion-cannot-masquerade-as-completion-violation` Exhaustion during evidence retrieval is returned as “report does not exist,” or an unfinished result is returned with the ordinary complete-answer claim.

**Verification (Exhaustion cannot masquerade as completion observation)** · `verif:execution:exhaustion-cannot-masquerade-as-completion-observation` Trigger exhaustion before and during execution and reference checking, then examine the outcome and completeness claims; compare them with genuine domain errors and completed responses, without prescribing whether partial diagnostic material accompanies exhaustion.

## Deployment remains supplied by the consumer · `sec:transport:transport-invariants-deployment-remains-supplied-by-the-consumer`

**Argument (Deployment remains supplied by the consumer grounds)** · `arg:execution:deployment-remains-supplied-by-the-consumer-grounds` Shared execution cannot remain independent of deployment if invoking it inherently selects the library's own executor or service lifecycle.

**Invariant (Deployment remains supplied by the consumer)** · `inv:execution:deployment-remains-supplied-by-the-consumer` The library's execution contract requires neither a library-chosen async runtime nor library ownership of the consumer's wire or service lifecycle (`arg:execution:deployment-remains-supplied-by-the-consumer-grounds`), (`dec:transport:invariant-contract`), (`prin:execution:own-shared-execution-leave-meaning-with-consumers`), (`prin:architecture:replaceable-parts-serve-one-centre`), (`sec:transport:transport-vision-1-the-vision`).

**Counterexample (Deployment remains supplied by the consumer violation)** · `cex:execution:deployment-remains-supplied-by-the-consumer-violation` Calling the public execution interface necessarily starts a particular runtime and listener chosen by the library.

**Verification (Deployment remains supplied by the consumer observation)** · `verif:execution:deployment-remains-supplied-by-the-consumer-observation` Examine the execution contract for required runtime and service dependencies and exercise it with a consumer-supplied executor and delivery integration; no particular number of supported runtimes is implied.

## Reproducible spelling preserves the admitted typed value · `sec:transport:transport-invariants-reproducible-spelling-preserves-the-admitted-typed-value`

**Argument (Reproducible spelling preserves the admitted typed value grounds)** · `arg:representation:reproducible-spelling-preserves-the-admitted-typed-value-grounds` Reproduction fails if an admitted value has competing spellings under the same contract, while fidelity fails if choosing a spelling changes its value or its schema-determined type.

**Invariant (Reproducible spelling preserves the admitted typed value)** · `inv:representation:reproducible-spelling-preserves-the-admitted-typed-value` Under a fixed schema/type contract and declared deterministic profile, each admitted typed value has one reproducible byte spelling that preserves its admitted value distinctions (`arg:representation:reproducible-spelling-preserves-the-admitted-typed-value-grounds`), (`dec:transport:invariant-contract`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:graphql:native-representation-serves-graphql-meaning`), (`prin:representation:deterministic-spelling-preserves-distinctions`), (`sec:transport:vision-four-dependencies`).

**Counterexample (Reproducible spelling preserves the admitted typed value violation)** · `cex:representation:reproducible-spelling-preserves-the-admitted-typed-value-violation` A field declared as a big integer emits ordinary integer 5, float 1.0 becomes integer 1, or negative zero becomes positive zero to save bytes.

**Verification (Reproducible spelling preserves the admitted typed value observation)** · `verif:representation:reproducible-spelling-preserves-the-admitted-typed-value-observation` Compare independent encodings under the same contract and decode them back to the admitted typed values; include typed big integers, numeric unions, integer/float pairs, negative zero and profile-admitted NaN, and check rejection rather than normalization of excluded NaNs.

## A reader checks bytes and never rewrites them · `sec:transport:transport-invariants-a-reader-checks-bytes-and-never-rewrites-them`

**Argument (A reader checks bytes and never rewrites them grounds)** · `arg:representation:a-reader-checks-bytes-and-never-rewrites-them-grounds` A checker that repairs bytes and then accepts its repair has changed the named object instead of establishing the received object's conformance.

**Invariant (A reader checks bytes and never rewrites them)** · `inv:representation:a-reader-checks-bytes-and-never-rewrites-them` A deterministic-profile check reports on the received byte sequence and never produces or accepts a rewritten substitute: a nonconforming sequence is rejected, never normalized, whether silently or with notice (`arg:representation:a-reader-checks-bytes-and-never-rewrites-them-grounds`), (`dec:transport:invariant-contract`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:representation:deterministic-spelling-preserves-distinctions`), (`prin:evidence:make-evidence-inspectable-without-enlarging-its-claim`), (`sec:transport:vision-four-dependencies`).

**Counterexample (A reader checks bytes and never rewrites them violation)** · `cex:representation:a-reader-checks-bytes-and-never-rewrites-them-violation` A reader shortens an over-wide integer or reorders map keys, then reports that the original document conformed to its profile, even if it announces the normalization.

**Verification (A reader checks bytes and never rewrites them observation)** · `verif:representation:a-reader-checks-bytes-and-never-rewrites-them-observation` Supply alternate spellings of the same apparent value, retain the original bytes and compare the reported finding with them; nonconforming spellings must be rejected, and conforming named bytes must remain the object of the check.

## Reading declarations remain attached to their object · `sec:transport:transport-invariants-reading-declarations-remain-attached-to-their-object`

**Argument (Reading declarations remain attached to their object grounds)** · `arg:documents:reading-declarations-remain-attached-to-their-object-grounds` A reader cannot know the contract of an independent document if its declarations disappear when the file is renamed or the carrier metadata is lost.

**Invariant (Reading declarations remain attached to their object)** · `inv:documents:reading-declarations-remain-attached-to-their-object` The reading contract of every accepted document is determined by declarations bound to that document or its schema context, independently of carrier metadata (`arg:documents:reading-declarations-remain-attached-to-their-object-grounds`), (`dec:transport:invariant-contract`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:graphql:native-representation-serves-graphql-meaning`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`), (`sec:transport:vision-four-dependencies`).

**Counterexample (Reading declarations remain attached to their object violation)** · `cex:documents:reading-declarations-remain-attached-to-their-object-violation` A standalone canonical document's form and edition appear only in its file name, so copying the bytes into a bundle loses the information needed to check it.

**Verification (Reading declarations remain attached to their object observation)** · `verif:documents:reading-declarations-remain-attached-to-their-object-observation` Remove file names and carrier metadata and examine the document's own declarations or bound type contract; for canonical standalone documents, verify that the declarations lie inside the named bytes, without assuming an unavailable schema has been fetched.

## Declaration roles do not collapse into one another · `sec:transport:transport-invariants-declaration-roles-do-not-collapse-into-one-another`

**Argument (Declaration roles do not collapse into one another grounds)** · `arg:documents:declaration-roles-do-not-collapse-into-one-another-grounds` A digest, edition or release number cannot safely stand in for all the independent choices a reader needs to select the relevant interpretation and check.

**Invariant (Declaration roles do not collapse into one another)** · `inv:documents:declaration-roles-do-not-collapse-into-one-another` Name kind, algorithm, profile and document/schema/version declarations retain their distinct meanings in every library interpretation and reported check (`arg:documents:declaration-roles-do-not-collapse-into-one-another-grounds`), (`dec:transport:invariant-contract`), (`prin:representation:strict-where-bytes-must-be-reproduced-faithful-elsewhere`), (`prin:documents:declare-what-a-reader-needs-to-distinguish`), (`prin:compatibility:compatibility-promises-have-distinct-subjects`), (`sec:transport:vision-four-dependencies`).

**Counterexample (Declaration roles do not collapse into one another violation)** · `cex:documents:declaration-roles-do-not-collapse-into-one-another-violation` Two names with the same digest are treated as the same promise despite one being a blob name and the other reproducible, or a library release number is treated as the schema edition.

**Verification (Declaration roles do not collapse into one another observation)** · `verif:documents:declaration-roles-do-not-collapse-into-one-another-observation` Vary each declaration while holding the others fixed and inspect interpretation and unsupported-form outcomes; unknown identifiers must not inherit a supported algorithm or profile merely because a digest has a familiar length.
