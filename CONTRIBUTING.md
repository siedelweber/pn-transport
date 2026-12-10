# Contributing · `guide:practice:contributing`

**Preamble (A change has a reason)** · `pref:practice:change-with-reasons` Begin with what a change is meant to establish and the evidence it needs. Keep that reason in the labelled text and in the account of the accepted change, so a later reader can follow it (`goal:practice:shared-transport`), (`alg:practice:change`).

## Make the reasoning visible · `sec:practice:reasoning`

**Principle (Review is the main check)** · `prin:practice:review-confidence` Review examines why a claim holds, where its premises enter and what its evidence does not establish. Tests and label checking expose particular faults; neither proves the argument or a domain boundary (`obs:practice:linter-boundary`), (`prin:practice:domain-boundary`).

**Argument (Separation makes review local)** · `arg:practice:local-reasoning` The crate split separates CBOR bytes, CDDL notation, evaluation, envelope acceptance and consumer meaning (`dec:practice:crate-plan`). A byte-level change can then be examined at the layer that owns it, while a domain claim remains with the consumer. Blurring that division makes a shared transport decision depend on an application premise that another consumer may not share (`prin:practice:domain-boundary`).

**Rule (Transport decisions)** · `rule:practice:transport-decisions` Keep consumer domain facts out of transport decisions. When a crate would need such a fact to choose bytes, acceptance or a refusal, place that choice with the consumer and leave the shared transport boundary explicit (`prin:practice:domain-boundary`), (`arg:practice:local-reasoning`).

**Rule (Consumer notice before landing)** · `rule:practice:consumer-notice` Tell every known consumer before landing a change that alters, relative to the published commit it pins, bytes, names, refusals, bounds or charges it relies on. Identify the old and proposed behavior, the pinned published commit and the proposed change's reviewed tree; its signed public ID follows at publication. Identify required adaptation and let each consumer judge its own domain consequences. This applies to hashing selections and framing as well as schema and codec behavior (`outlook:practice:consumer-pins`), (`fact:practice:hash-selection`).

**Requirement (Outside hashers)** · `req:practice:outside-hasher` Keep the 32-byte Hash and Hasher protocol usable as a public contract by an outside implementation. Its generic byte-writing interface must not require the optional BLAKE3 backend; production document-name selection remains a consumer choice (`sig:xchg:hash-pair-api`), (`dec:practice:hash-selection-point`).

## How the work grows · `sec:practice:development`

**Definition (Document stages)** · `def:practice:document-stages` A concept fixes meaning, premises and boundaries; a design assigns responsibilities and mechanisms; a guide makes the designed boundary buildable. The stages name different questions, not file formats (`rule:practice:development-order`).

**Rule (Development order)** · `rule:practice:development-order` Finish a domain's labelled, cross-referenced concept set before its design set, and its design set before guides. Implementation begins after the first domain guide is finished. Apply the same order to the shared boundaries among transport layers; these root documents finish none of those stages (`def:practice:document-stages`), (`crit:practice:finished-set`).

**Decision (Entry of existing crates)** · `dec:practice:moved-crates` The seven packages enter with their source citations through the bounded bridge in (`dec:extraction:record-bridge`). Debug assertions testing PEERNETWORK-owned invariants, such as (`[PEERNETWORK-inv:observe:noninterference]`), keep their source citations through that bridge; those testing the adopted library invariants cite them locally under (`rule:practice:invariant-routes`). Consumer records remain PEERNETWORK-owned; the project owner adopts the nineteen library invariants and four extensions in (`dec:extraction:invariant-adoption`) and does not bypass the ordinary order for future local concept, design and guide sets (`rule:practice:development-order`), (`rule:practice:invariant-adoption`).

**Criterion (A finished set)** · `crit:practice:finished-set` A set is ready for its next stage when each statement has a fitting kind and a route to its grounds, consequences, example or limit, or explains why it stands alone. Citations resolve, open choices name who decides and what waits, and the set's entry document records the examination (`rule:practice:completion-record`). A clean label check is one part of that evidence (`gate:practice:label-check`).

**Rule (Recording completion)** · `rule:practice:completion-record` Name the covered documents in the set's entry document and record their examination against (`crit:practice:finished-set`). Record open decisions and what waits on them so a later stage does not silently treat an open choice as settled.

**Fact (Declared document homes)** · `fact:practice:document-homes` [.linter/owners.toml](.linter/owners.toml) admits adr/ for records, docs/ for documents and the eight built package trees for their owners, including pn-graphql-cbor for GRAPHQLCBOR. It also covers the isolated entry and root configuration; an unowned tracked path fails the current check (`dec:practice:code-home`).

**Decision (Code home)** · `dec:practice:code-home` The original seven package paths retain their CBORSERDE, CDDLSERDE, DOCMODEL, DOCDERIVE, ENVELOPE, INTERCHANGE and HASH partitions; the built pn-graphql-cbor package has the exclusive GRAPHQLCBOR partition. Their Rust comments, tests, examples, benches and fuzz targets receive the applicable owner policy, with selected item-local exceptions kept in the source blobs (`fact:practice:document-homes`), (`dec:extraction:package-ownership`), (`obs:practice:linter-boundary`).

## Give each statement a home · `sec:practice:statement-homes`

**Motivation (Memory of reasons)** · `mot:practice:label-memory` Labels let a later change find the reason it is about to disturb. A definition can lead to the argument that uses it, a warning to the case that exposes it and a decision to its limits (`intuit:foundation:kind-is-the-thinking`).

**Rule (Paragraph and display mints)** · `rule:practice:paragraph-mint` Give each prose paragraph one non-structural mint at its bold head. Titles and sections have separate structural mints; introduce each list, table or fence with a headed paragraph and give the display its own structural mint. Split unlike claims into unlike paragraphs so the kind says what each asks of a reader (`mot:practice:label-memory`), (`verif:practice:paragraph-census`).

**Notation (Label forms)** · `ntn:practice:label-forms` A label has lowercase ``kind:area:name`` form; the name may contain hyphens (`[PEERNETWORK-lang:labels:label-language]`). A single-backtick label at a head mints; parentheses around it cite this owner; a bracketed registered owner prefix cites an import (`[PEERNETWORK-inf:labels:same-owner-citation]`), (`[PEERNETWORK-inf:labels:imported-citation]`). Double backticks and fences display spellings without participating.

**Criterion (A fitting kind)** · `crit:practice:kind-fit` Ask what the reader is asked to accept: a fact, premise, definition, requirement, choice, evidence or open question. Choose from the declared registry (`[PEERNETWORK-sig:kinds:registry-data]`). If another kind would leave the question unchanged, examine the sentence again; counting kinds is a prompt for review, not a target (`intuit:foundation:kind-is-the-thinking`).

**Convention (Areas and stable names)** · `conv:practice:areas` Name an area for the subject of its first definition, not the current file. These root documents use practice for repository work and foundation for the kind insight. Keep a label with its statement across file moves; rename only for a deliberate change of subject or meaning, and update citations together (`mot:practice:label-memory`).

**Fact (Imported registry)** · `fact:practice:imported-registry` [.linter/imports/peer-network.toml](.linter/imports/peer-network.toml) is peer-network-rs's exported registry at its recorded `source.commit`; [.linter/owners.toml](.linter/owners.toml) registers PEERNETWORK and permits PNTRANSPORT citations to it. Resolution identifies a source statement, not its truth or adoption as a local rule (`cav:practice:citation-and-adoption`).

**Fact (Imported source location)** · `fact:practice:source-location` The public source for (`fact:practice:imported-registry`) is [peer-network-rs](https://github.com/siedelweber/peer-network-rs). The export's `source.commit` selects the revision to read; renewing it follows (`alg:practice:registry-renewal`).

**Caveat (A citation is not adoption)** · `cav:practice:citation-and-adoption` Read the imported source before relying on its meaning. A resolving citation establishes a place in the export, while argument and local adoption still need review (`fact:practice:imported-registry`), (`prin:practice:review-confidence`).

**Procedure (Renewing the import)** · `alg:practice:registry-renewal` Replace the whole export and the environment relation from the same selected peer-network-rs commit. Check changed meanings even under retained labels and check for local labels that equal imported ones; update any changed owner prefix and citations together, then run (`gate:practice:label-check`). The commit identifies the old and new full source commits and any changed reliance (`conv:practice:commit-locators`).

## Put preserved properties to the test · `sec:practice:preserved-properties`

**Rule (Adopting an invariant)** · `rule:practice:invariant-adoption` Before asserting a property as an invariant, write its statement with kind `inv`, argue premises and limits, and obtain the project's owner's adoption in a labelled decision beside it or in adr/. Cite the invariant and decision reciprocally. An assertion tests an adopted choice; it does not adopt one (`[PEERNETWORK-rule:foundation:assertion-labels]`), (`rule:practice:assertion-labels`).

**Observation (Current invariants)** · `obs:practice:current-invariants` The project owner has adopted nineteen library invariants in (`dec:extraction:invariant-adoption`): four in [conventions](adr/008-interchange-conventions.md), fourteen in [design](adr/010-interchange-design.md), and document-name correspondence in [foundations](adr/003-document-foundations.md). Consumer invariants remain under the PEERNETWORK bridge (`rule:practice:invariant-routes`).

**Rule (Invariant routes)** · `rule:practice:invariant-routes` When an adopted invariant first appears in a place, add a route to that place here in the same change; remove a route when its place retains no invariant. The current routes are [conventions](adr/008-interchange-conventions.md), [design](adr/010-interchange-design.md) and [foundations](adr/003-document-foundations.md) (`obs:practice:current-invariants`).

**Rule (Labelled assertions and tests)** · `rule:practice:assertion-labels` Every debug assertion cites the adopted `inv` statement it tests, not this rule. Review whether its expression checks that property, and exercise a deliberately broken condition that must fail, including unusual paths made reachable by controlled test inputs (`rule:practice:invariant-adoption`), (`[PEERNETWORK-rule:foundation:invariant-tests]`).

**Caveat (What a mock establishes)** · `cav:practice:mock-evidence` A mock shows the response to the condition it supplies. It does not show that a real dependency supplies that condition or behaves like the mock; record that limit when interpreting a test (`prin:practice:review-confidence`).

## Definitions fixed in the program · `sec:practice:compiled-definitions`

**Rule (Compiled definitions)** · `rule:practice:compiled-definitions` Review immutable definitions fixed in the executable alone and together, and retain compile-time checks. Where compilation cannot establish consistency, check the selected definition once at first use in a debug assertion citing its adopted invariant, with a test that reaches that use. Release use needing a total representation waits for one rather than hiding a fallible construction; until then an existing fallible construction remains and is described as current. Outside values, including earlier output of the same program, retain public-contract validation (`[PEERNETWORK-rule:foundation:compiled-definitions]`).

**Justification (A fixed defect is not caller input)** · `just:practice:definition-fault` A caller cannot repair a disagreement between definitions fixed in the executable. Treating it as a malformed input, fallback or cached refusal conceals the defect and what the result relied on (`rule:practice:compiled-definitions`).

## Remember why it changed · `sec:practice:commits`

**Definition (A commit's reason)** · `def:practice:commit-reason` A labelled statement records a reason in a tree; a commit explains why that tree differs from its parent. The subject locates the change, and the body gives its warrant, evidence and limits. Git records publication identity and time; the message does not repeat them (`mot:practice:label-memory`).

**Definition (Acceptance roles)** · `def:practice:acceptance-roles` The project's owner decides repository policy. A maintainer is that owner or a delegate authorized to publish accepted work; the author produces a change and a separate reviewer examines it. The maintainer's Git identity and signature mark publication, not authorship of every line (`gate:practice:commit-publication`).

**Rule (Who writes the commit)** · `rule:practice:commit-writer` The reviewer, someone other than the work's author, writes the final message and creates the unsigned commit under the maintainer's Git identity. The author may propose wording and evidence. A maintainer may also be the author or reviewer, but an author cannot become an independent reviewer by changing roles; without another reviewer, publication waits (`def:practice:acceptance-roles`), (`prin:practice:review-confidence`).

**Rule (One significant reason)** · `rule:practice:commit-unit` Give each commit one significant reason, with the files and citations needed to make it whole. Each independently intelligible commit passes the current check (`gate:practice:label-check`). Reversal is another coherent change, not erasure of the earlier reason.

**Convention (Message form)** · `conv:practice:commit-message` Use `type(area): concrete action`, a blank line and a body saying what changes, why, and what the evidence does and does not establish (`def:practice:commit-reason`). The body stands on its merits: include no date or name of a person, agent, loop, model, machine, step, review or letter, and use nobody's word as the reason. Use docs, feat, fix, refactor, chore or revert according to the primary purpose; mark an incompatible public contract change and identify affected consumers. Avoid generic “update” subjects and attribution trailers.

**Convention (Authority locators)** · `conv:practice:commit-locators` An invariant adoption message points to the invariant and decision labels; an import renewal names its owner and old and new full source commits; a label rename maps old and new owner-qualified spellings. The message locates the written decision rather than making it (`rule:practice:invariant-adoption`), (`alg:practice:registry-renewal`).

**Rule (Integration history)** · `rule:practice:integration-history` Before a public stable release, main advances by fast-forwarding an examined signed sequence. Do not rewrite public main. A moved base or conflict resolution changes the result being examined, so the reviewer re-examines its diff, tree and message and reruns the checks before signing (`gate:practice:commit-publication`). The later transition is (`dec:practice:merge-transition`).

**Decision (Merge-only integration at public stability)** · `dec:practice:merge-transition` At the project's public stable release, main changes to merge-only integration. A merge preserves the examined branch base while its combined tree still needs examination and signing under (`rule:practice:integration-history`) and (`gate:practice:commit-publication`).

**Verification (Signed correspondence)** · `verif:practice:signed-correspondence` Signing creates a new commit object. Check that the signed tree and exact message match the reviewed unsigned commit and that its parents, in order, are the intended signed parents; a changed base returns to (`rule:practice:integration-history`). Later historical references use the signed public ID.

**Gate (Publishing history)** · `gate:practice:commit-publication` The maintainer signs only after independent examination and an unsigned commit under (`rule:practice:commit-writer`). Verify signed correspondence before publication (`verif:practice:signed-correspondence`). A correction or reversal is another examined commit under (`rule:practice:commit-unit`), not an amendment to public history.

## Complete the change · `sec:practice:change`

**Decision (Deferred code licence text)** · `dec:practice:licence-text` The full AGPL-3.0-only code licence text is deferred until before the project's public stable release; [LICENSE-CODE](LICENSE-CODE) carries its notice and address for now (`fact:practice:licences`). This release item remains with the project's owner (`def:practice:acceptance-roles`).

**Procedure (Review the change)** · `alg:practice:change` Read affected rules and imported sources, revise reasons and citations together, examine the complete diff and its licence effects, notify affected consumers under (`rule:practice:consumer-notice`), and run (`gate:practice:label-check`). Review the argument, kinds and deliberate failure evidence before accepting each significant commit (`prin:practice:review-confidence`), (`rule:practice:commit-unit`).

**Gate (Current label check)** · `gate:practice:label-check` From the repository root run the deployed label linter's `check --root .` on the tracked tree, then its `fmt` in check form for changed Markdown. A clean result, manual paragraph census and kind examination are required for label changes; the checker has the limits in (`obs:practice:linter-boundary`).

**Rule (Documentation verification)** · `rule:practice:documentation-verification` A change whose whole difference from a tree that passed the verification entry lies in documentation-only paths is verified on its committed clean tree by the entry's resolution, graphql-off-resolution, graphql-engine-resolution, discipline, boundary-controls, linter and markdown steps in that order, without rerunning the full entry. They run with the entry's environment: its selected Cargo home bound at `/cargo`, selected toolchain and linter binds, the resolution steps' outputs at `/output` including the root output as `PN_TRANSPORT_METADATA`, and a writable output root at `/output`, as the isolated launcher provides. Documentation-only paths are root README.md, CONTRIBUTING.md and AGENTS.md, Markdown under adr/ and docs/, the eight package READMEs and .linter/ declarations and imports: every entry reader of those paths is among these seven steps, including discipline's tracked-file scan and its direct reading of adr/002-dependency-admission.md and both GraphQL resolution outputs, and boundary-controls' reading of that record and the engine resolution. The battery uses the commands, Cargo home, metadata outputs and explicit Markdown file list of those steps as currently defined in ci/check.sh, rather than a second maintained list. Every other path, including code, manifests, locks, ci/, toolchain files, fixtures and corpora, takes the full entry. For a change confined to the stated class, only checks that read its changed paths can fail; rebuilding and retesting unchanged code spends shared compute time without establishing a new property. The class holds only while that is so; a change that adds another entry reader of these paths takes the full entry and amends this class in the same commit.

**Observation (What the linter cannot decide)** · `obs:practice:linter-boundary` The linter checks declared ownership, mint and head agreement, kind conformance, uniqueness and citation resolution. It can still pass a prose paragraph without a mint, a false argument with resolving citations or an assertion that tests the wrong property. It cannot verify consumer notice, code behavior or unbuilt crate interfaces (`prin:practice:review-confidence`).

**Verification (Paragraph census)** · `verif:practice:paragraph-census` Count prose blocks against their non-structural paragraph mints and structural mints separately by title, section and display. Check each display's introducing paragraph, then examine the fit of each kind and citation (`rule:practice:paragraph-mint`), (`crit:practice:kind-fit`).

**Convention (Source lines)** · `conv:practice:prose-form` Keep each Markdown paragraph, list item and table row on one source line so the unit of change stays visible in review (`rule:practice:paragraph-mint`).
