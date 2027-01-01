# Dependency admission · `rec:extraction:dependencies`

**Fact (Locked closure)** · `fact:extraction:locked-closure` The selected root lock has the local transport packages, the local test-fixture package, 199 registry packages and four Git packages. The four Git packages are cli-common, pn-environment-context and pn-testkit from pn-common at `887b5d9d01ed853dc193c90a5214309453603b68`, and regexml 0.2.2 from the corrected fork at `3f9fe69c2d6364087409caac7aacee6d56b17f92`. The detached fuzz lock independently selects the same regexml Git source (`fact:extraction:source-tree`).

**Decision (Held source selection)** · `dec:extraction:held-revisions` Select each Git dependency by its full revision while the packages lack an admitted stable registry release. The hold fixes one reviewed source and feature graph for consumers; it ends with a stable release and renewed dependency admission, rather than a floating branch substitution. A new source or feature request requires the source, licence, compiler and operation evidence of (`[PEERNETWORK-rule:decomposition:stable-dependencies]`); regexml's fork maintenance and revision admission follow (`rule:vendor:regexml-maintenance`), (`rule:vendor:regexml`).

**Rule (Corrected regular-expression fork)** · `rule:vendor:regexml` The document engine is regexml 0.2.2 from `https://github.com/siedelweber/regexml`, pinned at revision `3f9fe69c2d6364087409caac7aacee6d56b17f92` on kept branch `patch-b7af9de2` (`fact:extraction:regexml-admission`). The pinned fork revision retains the anchored `Regex::is_full_match` matcher, operation budget, `Regex::is_full_match_bounded` and budget tests from the admitted anchored-plus-budget source (`rep:vendor:regexml-admission`). It retains the XSD count-preserving correction and private scalar aliases, with the bounded nullable-count test at the pinned revision (`fact:extraction:regexml-closure`), (`[PLAN-dec:xchg:counted-xsd-engine]`). Its admitted licence files and this repository's MPL-2.0 selection are recorded by (`fact:extraction:regexml-closure`); the engine is an exact Git dependency without a local copy or this workspace's lints. The endpoint search makes no upstream greedy-first preference promise, and captures inside repetitions may come from an explored path rather than the reported derivation; XPath retains the public fork traversal and its incorrect answers for nullable counts and repeated non-empty endpoints (`[PLAN-dec:xchg:counted-xsd-engine]`). pn-document reads membership, not captures (`[PLAN-dec:xchg:counted-xsd-engine]`). The correction and its evidence are recorded in (`[PLAN-dec:xchg:counted-xsd-engine]`). The exact source admission ended regexml's transitional local-copy hold (`rep:vendor:regexml-admission`). Subsequent fork revisions require renewed source, feature, licence, compiler and operation admission and retain the anchored matcher, operation budget, count-preserving endpoint search and notice obligations; the course ends at the first stable release when its successor is decided (`dec:extraction:held-revisions`).

**Rule (Regexml fork maintenance)** · `rule:vendor:regexml-maintenance` The pn-transport maintainer maintains `https://github.com/siedelweber/regexml` for pn-document, following `https://github.com/Paligo/regexml` branch `main` through kept patch series named `patch-` followed by the upstream base's short object id (`[PRACTICE-gate:practice:commit-publication]`). A branch named by a published pin is never rewritten, force-pushed or deleted; it may advance by fast-forward with patches, backports or records, preserving reachability of every published pinned commit. Rebasing a series onto a newer upstream head starts a new kept branch. A series selected for a new pn-transport pin is independently reviewed and signed before the pin moves. Each new pin meets the admission obligations of (`rule:vendor:regexml`); its hold and successor decision follow (`dec:extraction:held-revisions`). Upstream contributions require a separate recorded grant for that public act each time (`[PRACTICE-def:practice:acceptance-roles]`). The counted-repetition offer at `https://github.com/helping-kaiser/regexml/pull/1` and the anchored-matcher offer at `https://github.com/Paligo/regexml/pull/15` are followed by reading only; following them authorizes neither a contribution nor a pin change.

**Fact (Common support)** · `fact:extraction:common-admission` The three support packages use `https://github.com/siedelweber/pn-common` at `887b5d9d01ed853dc193c90a5214309453603b68`. cli-common enters as development support for pn-cbor-serde, and pn-testkit for pn-cbor-serde, pn-document and pn-interchange; pn-environment-context is present in the selected lock closure through support. The observation-test-hook and test-support features remain development-only; normal and build edges cannot request them (`dec:extraction:held-revisions`).

**Fact (Regexml selected source)** · `fact:extraction:regexml-admission` pn-document selects regexml 0.2.2 from `https://github.com/siedelweber/regexml` at full revision `3f9fe69c2d6364087409caac7aacee6d56b17f92`. A fresh examination on 2026-12-07 found upstream `https://github.com/Paligo/regexml` branch `main` still at the admitted base `b7af9de246d5dd8220469f0cbc88795b81e65199`; its head is an ancestor of the pinned fork revision. The fork's branches read at 2026-12-07T11:50:29Z list kept `patch-b7af9de2` at that pin and no `patched` branch, so the exact source is reachable through the kept branch. On 2026-12-07 the earlier fork maintainer committed to keep `patch-b7af9de2` at that pin for as long as any published pin named it, and stated that a kept branch was never moved or deleted. The earlier fork maintainer announced a rebased patch-set practice; peer-network-rs `1ced8a616489696479928e12f27a699f1242186e`, `adr/007-crate-decomposition.md:127`, described forward merges, while `a225bb52b61177163135a9ab92fec6d62e5c8224`, `adr/007-crate-decomposition.md:129`, permitted rebased kept series. The pn-transport maintainer maintains the fork under (`rule:vendor:regexml-maintenance`); source-selection evidence and its limits are (`rep:vendor:regexml-admission`), (`cav:extraction:fork-inputs`).

**Fact (Regexml closure and licences)** · `fact:extraction:regexml-closure` The fork package has the same five normal dependency requirements as the source's former local copy, declares no features, and adds no registry package or licence to the selected closure. Its source declares Apache-2.0 OR MPL-2.0 and carries both licence files, COPYRIGHT and CREDITS.txt; the selected licence is MPL-2.0. The fork contains the anchored matcher, operation budget, count-preserving endpoint search and scalar-alias correction admitted under (`rule:vendor:regexml`); its engine code differs from that former copy only in comments and expression formatting (`fact:extraction:regexml-admission`), (`rule:vendor:regexml`).

**Report (Regexml source admission)** · `rep:vendor:regexml-admission` The 2026-12-06 examination of upstream `https://github.com/Paligo/regexml` branch `main` at `b7af9de246d5dd8220469f0cbc88795b81e65199` and the selected fork at exact revision `3f9fe69c2d6364087409caac7aacee6d56b17f92` found the upstream head ancestral to the pinned fork revision; the producer root and detached fuzz locks select regexml 0.2.2 once from that fork (`fact:extraction:regexml-admission`), (`fact:extraction:locked-closure`). The fork declares the same five normal requirements and no features; the admitted closure adds no registry package or licence, and the source and carried files are recorded by (`fact:extraction:regexml-closure`). The historical engine comparison found only comments and expression formatting changed; anchored, budgeted and count-preserving document controls passed with this exact source under the maintained nightly compiler (`fact:extraction:regexml-closure`). The exact-source pin and those witnesses ended regexml's transitional local-copy hold; a later fork revision repeats the admission of source, features, licences, compiler and operations (`rule:vendor:regexml`). The present fork maintainer, also pn-transport's maintainer, wrote the [account of the admitted revision](https://github.com/siedelweber/regexml/blob/b7df69ab17b090eee383e20743fd196526db2c08/FORK.md), independently reviewed and signed before publication. It confirms the anchored matcher, operation budget and bounded API's ancestry from `feddb83dfdacceff2e81e86e7618ca31acccf910` at the pinned fork revision `3f9fe69c2d6364087409caac7aacee6d56b17f92`; the inherited budget tests include the counted-search correction's changed expectation and larger exhaustion control. It confirms twelve behaviour-preserving scalar alias substitutions, with one, two, three, two, three and one sites respectively in the fork's `regexml/src/analyze_string.rs`, `op_atom.rs`, `re_compiler.rs`, `re_matcher.rs`, `re_program.rs` and `regex.rs`. It records root optimization (`regexml/src/re_compiler.rs:1023`) enabling XSD search through `Repeat::optimize` (`regexml/src/op_repeat.rs:54–72`) and dispatch at `:92–94`, after the zero-maximum and exactly-once simplifications. Sequence optimization retains the route; each reachable position-and-count state expands once per invocation. The account was published after the pinned code revision and confirms its contents; it is not a fresh execution of the controls (`fact:extraction:regexml-closure`), (`[PLAN-dec:xchg:counted-xsd-engine]`).

**Caveat (Fork evidence limits)** · `cav:extraction:fork-inputs` An exact-revision and ancestry examination witnesses the observed availability and contents of a pinned commit, not a maintainer's historical conduct or future preservation of the branch; the preservation duty is (`rule:vendor:regexml-maintenance`), and the dated observations are (`fact:extraction:regexml-admission`).

**Fact (Producer evidence)** · `fact:extraction:producer-evidence` At the selected tree the isolated `ci/check.sh --launch` entry built every target of the seven and passed workspace Clippy with warnings denied, release and no-default checks, tests, doctests, example and benchmark compilation, the source entry's thirty package rows and the detached fuzz build with rustc 1.102.0-nightly (d25cb0721 2026-12-06) on x86_64-unknown-linux-gnu. Compared with (`fact:extraction:source-tree`), the package targets, the ordinary and ignored test and doctest names of the thirteen selections and of each package's defaults, the package-selected dependency and feature trees of all twenty-three selections, the fuzz targets and trees, and the retained lock identities were equal.

**Fact (Direct registry review)** · `fact:extraction:direct-registry-review` The public crates.io registry was examined from 2026-12-07T13:36:10Z through 2026-12-07T13:37:02Z for the eleven original direct workspace requirements, the detached fuzz package's libfuzzer-sys requirement and its separately locked arbitrary and jobserver selections. The parser release at 7.2.1 was examined in the public crates.io sparse registry index on 2026-12-10T14:48:42Z–2026-12-10T14:48:43Z. It is unyanked and was the latest stable release found; the index reports no Rust floor. Its archive manifest declares MIT OR Apache-2.0. All listed locked releases are unyanked. The table gives the twelve direct workspace requirements and the detached fuzz selections, each with its locked version, latest stable release found, licence expression and the locked release's declared Rust floor; "not declared" means the registry did not state one. In the syn row, 3.0.10 serves the direct `syn = "3"` requirement, while 2.0.119 is locked through other packages' syn 2 requirements; the latest-stable comparison applies to the direct line (`fact:extraction:registry-admission`), (`[PEERNETWORK-rule:decomposition:stable-dependencies]`).

**Table (Direct registry examination)** · `tab:extraction:direct-registry`

|Requirement|Locked version|Latest stable found|Licence expression|Rust floor|
|-----------|--------------|-------------------|------------------|----------|
|blake3|1.8.8|1.8.9|CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception|not declared|
|proptest|1.12.0|1.12.0|MIT OR Apache-2.0|1.88|
|criterion|0.8.2|0.8.2|Apache-2.0 OR MIT|1.86|
|serde|1.0.229|1.0.229|MIT OR Apache-2.0|1.56|
|serde_core|1.0.229|1.0.229|MIT OR Apache-2.0|1.56|
|serde_json|1.0.154|1.0.157|MIT OR Apache-2.0|1.71|
|thiserror|2.0.21|2.0.21|MIT OR Apache-2.0|1.77|
|tracing|0.1.44|0.1.44|MIT|1.65.0|
|syn|2.0.119, 3.0.10|3.0.10|MIT OR Apache-2.0|1.71|
|quote|1.0.47|1.0.47|MIT OR Apache-2.0|1.71|
|proc-macro2|1.0.107|1.0.107|MIT OR Apache-2.0|1.71|
|async-graphql-parser|7.2.1|7.2.1|MIT OR Apache-2.0|not declared|
|libfuzzer-sys|0.4.13|0.4.13|(MIT OR Apache-2.0) AND NCSA|not declared|
|arbitrary|1.4.2|1.5.0|MIT OR Apache-2.0|1.63.0|
|jobserver|0.1.35|0.1.35|MIT OR Apache-2.0|1.85|

**Decision (Held registry selections)** · `dec:extraction:registry-holds` Keep blake3 1.8.8, serde_json 1.0.154 and the detached fuzz lock's arbitrary 1.4.2 despite newer stable releases 1.8.9, 1.0.157 and 1.5.0. This import preserves the selected source commit's dependency versions, package trees and execution comparisons; the hold ends at the producer's first dependency refresh after publication. The source consumer's declared naming constants for work and auxiliary workspace are derived from blake3 1.8.8 (peer-network-rs `packages/domain-types/src/lib.rs` at the selected source commit); a producer change that raises the blake3 requirement therefore needs that consumer's re-derivation, and from the stable release notice under (`[PRACTICE-rule:practice:consumer-notice]`), (`fact:extraction:direct-registry-review`), (`fact:extraction:source-tree`).

**Decision (Selected requirement forms)** · `dec:extraction:requirement-forms` The selected tracing and measurement dependencies retain their recorded source constraints. Serde supplies traversal for the admitted codec/derive routes, not a second CBOR encoding or the complete native value vocabulary. Its present feature selection does not establish faithful rich-value conformance (`[DESIGN-rule:cbor:native-value-distinctions]`).

**Fact (Registry identities)** · `fact:extraction:registry-admission` The registry identities below retain every name, version and checksum from the selected source commit's locks (`fact:extraction:source-tree`) and add nine identities admitted under (`dec:graphql:parser-admission`). The root-lock rows are the complete 199-identity registry set in this root lock; the detached fuzz lock's arbitrary, jobserver and libfuzzer-sys identities join them for checksum admission. The isolated parser consumer's lock is a third checked lock input, and every registry identity it selects is in the root lock with the same checksum. Each source is `registry+https://github.com/rust-lang/crates.io-index`. The direct requirements and detached fuzz selections were separately examined against the public crates.io registry (`fact:extraction:direct-registry-review`), (`fact:extraction:locked-closure`), (`[PEERNETWORK-rule:decomposition:stable-dependencies]`).

**Decision (Bounded parser closure)** · `dec:graphql:parser-admission` Retain the selected upstream parser closure, including normal serde_json/value edges and source, compiler and licence evidence, only until the Rules source-parsing entry (`[DESIGN-dec:graphql:rules-entries]`), with its executable reader integration qualified under (`[DESIGN-rule:graphql:rules-syntax-binding]`), replaces it. That admission does not satisfy the pure-CBOR public value boundary or permit upstream syntax types as the target public contract; add no further upstream syntax exposure. Replacement requires renewed dependency evidence (`[DESIGN-rule:graphql:pure-cbor-exchange]`), (`[DESIGN-rule:compatibility:engine-independent-public-vocabulary]`).

**Fact (Bounded parser source examination)** · `fact:graphql:parser-evidence` The parser 7.2.1 archive declares MIT OR Apache-2.0, carries both licence files, has no build script and declares no Rust floor; the selected nightly compiler is newer than the transitive floors examined, including psm and ar_archive_writer at 1.88.0. The dependency grammar ignores the tested BOM and line-comment forms, accepts escaped block quotes and returns a typed recursion-depth refusal; its own depth guard follows grammar parsing and does not replace caller ceilings (`assum:graphql:parser-grammar`), (`[PLAN-verif:graphql:focused-controls]`). The selected x86_64 Linux closure compiles psm assembly through cc with target and ABI dispatch; psm exposes unsafe stack switching. stacker builds native support on Windows and uses unsafe stack growth and guard operations; pest_stack_guard's build script enables its native guard only for named target triples and reaches stacker and psm. object probes the compiler to set cfg and uses unsafe object-reading representations; ar_archive_writer has no build script, is compiled as psm's build dependency but runs only for a selected prebuilt assembly object such as wasm32, carries Apache-2.0 WITH LLVM-exception and has no src-level unsafe block in the examined archive. On the selected x86_64 Linux target, cc compiles and archives psm's assembly instead. This is a source and selected-build admission, not a total memory or parser-validation-time bound (`dec:graphql:parser-admission`), (`[PLAN-cav:graphql:resource-evidence]`).

**Table (Bounded parser closure)** · `tab:graphql:parser-closure` These nine new identities and 22 existing identities form the parser's 31-identity root-lock closure; their checksums are recorded in (`tab:extraction:registry-lock`). The existing normal and target identities are bytes, cfg-if, equivalent, hashbrown, indexmap, itoa, libc, memchr, serde, serde_core, serde_json, windows-link, windows-sys and zmij; the build and proc-macro identities are cc, find-msvc-tools, shlex, proc-macro2, quote, serde_derive, syn 3.0.10 and unicode-ident. Workspace resolution enables serde for bytes and indexmap, and serde_core for indexmap (`dec:graphql:parser-admission`).

|New registry identity|Role in selected closure|
|---------------------|------------------------|
|async-graphql-parser 7.2.1|Executable syntax and typed parser depth|
|async-graphql-value 7.2.1|Parser value representation|
|pest 2.9.6|Grammar parser|
|ucd-trie 0.1.7|Grammar character tables|
|pest_stack_guard 1.0.1|Parser stack guard|
|stacker 0.1.25|Native stack growth|
|psm 0.1.32|Assembly stack switch|
|object 0.39.1|Build-host object reading|
|ar_archive_writer 0.5.5|Compiled build dependency of psm; archive writing only for selected prebuilt assembly objects, not x86_64 Linux|

**Fact (Qualified standard tools)** · `fact:testing:admitted-tool-identities` On 2026-12-13 the exact tools below were qualified on the x86-64 Fedora CoreOS `45.20261118.3.1` compute environment against published commit `92944ce16fc6685d1c997dbb3d480d5dafb6d139`, tree `7037dd10d0018ef7e44e6a53efa1c722feebdaca`. Python comes from the Fedora system package. Ruff, ty and cargo-deny are installed in a user-local tool directory of the compute account: Ruff and ty as pinned, hashed PyPI wheels in a virtual environment made by `/usr/bin/python3.15 -m venv`, and cargo-deny as a locked crates.io source build. This user-local acquisition stands in until system packages provide these tools; the acquisition path then moves to those packages after their identity and configuration are qualified again. The two wheels were installed with pinned requirements, `--require-hashes`, `--no-deps` and `--only-binary=:all:`; their wheel metadata declares no `Requires-Dist` dependencies. Cargo-deny was built with Cargo stable 1.100.1 by `cargo +stable install cargo-deny --locked --version 0.22.3`, with its `--root`, build target and temporary directories in the same tool directory; its source lock fixes its build dependency closure. Tool executables do not enter the product dependency graph (`alg:practice:verification-tool-admission`), (`[PLAN-fact:practice:successor-tool-qualification-work]`).

**Table (Qualified tool artifacts)** · `tab:testing:admitted-tool-artifacts`

|Tool and release|Official artifact, licence and source digest|Qualified executable and SHA-256|
|----------------|--------------------------------------------|--------------------------------|
|Python 3.15.2|Fedora `python3-3.15.2-1.fc45.x86_64` from `python3.15-3.15.2-1.fc45.src.rpm`; Python-2.0.1|`/usr/bin/python3.15`; `6f933b660b600b922b7b77ea16a34f1dc336fbd567f728f13a7d7be07c418390`|
|Ruff 0.17.7|PyPI `ruff-0.17.7-py3-none-manylinux2014_x86_64.manylinux_2_17_x86_64.whl`; MIT; wheel SHA-256 `2efb76d650e55ea77211887e8ebfad1ba419e289fe17ec2db543bdc07553489f`|`venv/bin/ruff` in the tool directory; `c06846b33b1f86e0fcc07b03b175cb5c76e48b9e5476060ee5ce38bc4e570caf`|
|ty 1.4.0|PyPI `ty-1.4.0-py3-none-manylinux2014_x86_64.manylinux_2_17_x86_64.whl`; MIT; wheel SHA-256 `d5db51b0ca23f689e58617cdbe1fda5676208eb974f329f6bdc19e3a4fce9bef`|`venv/bin/ty` in the tool directory; `011cb6697d39ad58eb2d49db7f1ba97d405c9dc45254d6f0061cb234eaffbca3`|
|cargo-deny 0.22.3|crates.io `cargo-deny 0.22.3` source; MIT OR Apache-2.0; registry-index crate checksum `39c10a2c29076ff15e0d74433ec96de99e81b24b8d96d1d45dd9cea2b6cfd506`|`cargo/bin/cargo-deny` in the tool directory; `cc94e146da902ae298c54cfdb430da8a53faac23fb4da02bdc0d75e2c87a9bb5`|

**Report (Tool qualification)** · `rep:testing:tool-qualification` `/usr/bin/python3.15` started in isolated mode and decoded a known JSON object; it is the virtual environment's base interpreter. Ruff 0.17.7 accepted the proposed `py315`, `ALL`, `D203`, `D213`, `COM812` and `ISC001` settings in a configured check and format check. ty 1.4.0 accepted Python 3.15, `rules.all = "error"`, error-on-warning, strict equality and generic narrowing, and rejected each of four deliberately invalid equality, generic and ignore cases. Cargo-deny 0.22.3 was found through `cargo +nightly deny` with the user-local binary first on `PATH`. It accepts `--config` only before the `check` subcommand: given after `check`, `--config deny.toml` exited 2 with `unexpected argument '--config' found`. With a temporary configuration given before `check`, locked offline all-features `bans sources` passed on the root, detached fuzz and legacy re-export consumer graphs; the re-export and fuzz selections reported only that allowed Git sources absent from those graphs were unmatched. The selected compiler was `rustc 1.102.0-nightly (fb83c26bd 2026-12-12)`, commit `fb83c26bd62fa7807a969a71d8ef9f3e04b07921`, for `x86_64-unknown-linux-gnu`. The temporary configurations qualify tool parsing and these existing graphs; `deny.toml`, `pyproject.toml`, `ty.toml`, the two successor Python files and the gate's invocation of this Python executable receive their repository execution evidence when installed.

**Decision (Workspace and root admission)** · `dec:practice:workspace-and-root-admission` Admit `testing/fixtures` as workspace member `pn-transport-test-fixtures` and `testing/verification` as workspace member `pn-transport-verification`, each with `publish = false`, an explicit empty default feature set and no reserved future target. The fixture crate holds static primitive vector data and has no product, execution, runtime or testkit dependency. The verification crate owns `feature_graphs`, `consumer_compilation`, `prohibited_token` and `fuzz_seeds`, with no production facility imports; its intended development edges are the fixture crate, a JSON reader for Cargo metadata and a SHA-1 implementation for seed names. Actual package versions, lock checksums and manifest edges are joined to this record when those manifests are introduced. Neither crate is a product dependency. `.linter/owners.toml` assigns both paths to PNTRANSPORT; its root partition also admits `deny.toml`, `pyproject.toml` and `ty.toml`. Root `Cargo.toml` and `Cargo.lock` receive the two member paths and actual dependency edges when the manifests exist, preserving a resolvable present workspace. Admit `packages/transport-test-data` as workspace member `pn-transport-test-data` at `0.0.0` with `publish = false`, an empty default feature set and no dependencies. The package supplies shared transport test data so facilities can use the same carriers without depending on one another. Its local source inherits the workspace licence and lints and adds only its own identity to the root lock. `.linter/owners.toml` assigns its path to TRANSPORTTESTDATA. Admit `packages/operation-account` as workspace member `pn-operation-account` at `0.0.0` with `publish = false` and an empty default feature set. The package is for the shared operation vocabulary and the single production accounting implementation so facilities share the same types and meter without depending on one another (`[DESIGN-dec:operation:vocabulary-and-provider-home]`). The package has no dependencies inside or outside the repository except that its development selection may depend on `pn-transport-test-data` for the carriers of cases and snapshots (`[DESIGN-dec:testing:support-selection]`), (`[DESIGN-dec:testing:carrier-boundary]`). Its local source inherits the workspace licence and lints. Its own identity is the only addition to the root lock because the carrier package already belongs to the workspace. `.linter/owners.toml` assigns its path to OPERATIONACCOUNT. Admit `packages/sdl-serde` as workspace member `pn-sdl-serde` at `0.0.0` with `publish = false` and an empty default feature set. The package is for the syntax and models of the schema definition language and for reading and printing that language (`[DESIGN-def:compatibility:public-homes-pn-sdl-serde]`). The package has no dependencies inside or outside the repository except that it may depend on `pn-operation-account` for the shared operation vocabulary (`[DESIGN-dec:operation:vocabulary-and-provider-home]`) and its development selection may depend on `pn-transport-test-data` for the carriers of cases and snapshots (`[DESIGN-sig:testing:sdl-support]`), (`[DESIGN-dec:testing:carrier-boundary]`). Both packages already belong to the workspace, so the only addition to the root lock is the identity of `pn-sdl-serde`. Its local source inherits the workspace licence and lints. `.linter/owners.toml` assigns its path to SDLSERDE. Admit `packages/adapters` as workspace member `pn-adapters` at `0.0.0` with `publish = false` and an empty default feature set. The package is for source, sink and wire interfaces and byte delivery so facilities can use the same service bindings and delivery implementation (`[DESIGN-dec:compatibility:lower-facility-public-allocations]`). The package is also for the typed and erased supplied-hash binding (`[DESIGN-def:compatibility:public-homes-pn-adapters]`). The package has no dependencies inside or outside the repository except that it depends on `pn-operation-account` for the shared operation vocabulary (`[DESIGN-dec:operation:vocabulary-and-provider-home]`), (`[DESIGN-dec:compatibility:lower-facility-public-allocations]`), it may depend on `pn-hash` for the supplied-hash binding (`[DESIGN-dec:compatibility:lower-facility-public-allocations]`), and its development selection may depend on `pn-transport-test-data` for the carriers of cases and snapshots (`[DESIGN-sig:testing:service-support]`), (`[DESIGN-dec:testing:carrier-boundary]`). All three packages already belong to the workspace, so the only addition to the root lock is the identity of `pn-adapters`. Its local source inherits the workspace licence and lints. `.linter/owners.toml` assigns its path to ADAPTERS.

**Table (Admitted paths and installation boundary)** · `tab:practice:admitted-root-paths` An admitted package's sources and tests need no separate rows because they belong to that package. A nested package needs its own admission because it has its own dependency closure (`dec:practice:workspace-and-root-admission`), (`expl:xchg:refused-dependencies-context-5`).

|Path|Admitted purpose and installation boundary|
|----|------------------------------------------|
|`Cargo.toml`, `Cargo.lock`|Workspace membership, real dependency edges and their selected lock identities when both development manifests are created.|
|`testing/fixtures/Cargo.toml`, `testing/fixtures/src/lib.rs`|Unpublished fixture manifest and static primitive record roster; semantic package owners supply its independently reviewed literal content.|
|`packages/transport-test-data/Cargo.toml`, `packages/transport-test-data/src/lib.rs`|Unpublished manifest and data-only library for common carrier identity across facilities.|
|`packages/operation-account/Cargo.toml`, `packages/operation-account/src/lib.rs`|Unpublished manifest and library for the shared operation vocabulary and the single production accounting implementation.|
|`packages/sdl-serde/Cargo.toml`, `packages/sdl-serde/src/lib.rs`|Unpublished manifest and library for schema definition language syntax and models, reading and printing.|
|`packages/adapters/Cargo.toml`, `packages/adapters/src/lib.rs`|Unpublished manifest and library for shared source, sink and wire interfaces, byte delivery and supplied-hash binding.|
|`testing/verification/Cargo.toml`, `testing/verification/src/lib.rs`, `testing/verification/tests/{feature_graphs,consumer_compilation,prohibited_token,fuzz_seeds}.rs`|Unpublished verification manifest, descriptors and four focused targets when their tests are implemented.|
|`testing/verification/consumers/{cddl-serde,sdl-serde,rules-records,input-derive,manual-execution,facade-execution}/{Cargo.toml,Cargo.lock,src/lib.rs}`|Detached public consumers, each introduced only with an advertised facility and its own selected lock.|
|`deny.toml`, `clippy.toml`, `pyproject.toml`, `ty.toml`, `.linter/owners.toml`|Dependency, lint and ownership configuration; each path is admitted here, `.linter/owners.toml` carries the ownership entries now, and each policy file lands with its operative configuration.|
|`ci/measure.py`, `ci/invoke.py`|Successor measurement and invocation files; their paths are admitted without replacing the current entry.|

**Justification (Interchange dependency criteria)** · `just:xchg:dependency-argument` Dependencies support the scoped error interface, XSD interpretation and development evidence; each selected source and consumer closure requires its own admission. Historical versions and built-subset observations are bounded inventory (`[PLAN-tab:xchg:dependencies]`), not standing permission to expand a closure (`dec:xchg:refused-dependencies`).

**Explanation (Error dependency criterion)** · `expl:xchg:dependency-argument-context-1` The thiserror selection follows (`req:xchg:workspace-discipline`). Deriving the standard error interface without exposing the derive library in the public API keeps the implementation choice separate from the consumer interface; the inspected documentation claim retains its provenance in (`[PLAN-fact:practice:interchange-dependency-observations]`).

**Explanation (XSD engine admission criterion)** · `expl:xchg:dependency-argument-context-2` The regexml selection follows the XSD-native interpretation required by (`[PLAN-dec:xchg:counted-xsd-engine]`), through the restricted seam of (`[PLAN-dec:xchg:regexp-seam]`). It does not waive counted execution or runtime qualification (`[DESIGN-rule:execution:counted-library-work]`), (`[CONCEPT-inv:execution:exhaustion-cannot-masquerade-as-completion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`); reported provider-test claims remain bounded observations (`[PLAN-fact:practice:interchange-dependency-observations]`).

**Explanation (Property-testing dependency)** · `expl:xchg:dependency-argument-context-3` Keep proptest as a development-only dependency for the generated metatheorem evidence (`conv:xchg:metatheorems-as-tests`). Strategy-derived shrinking and recursive generators support small counterexamples and recursive values; these are the selection grounds, not a proof of every input or a new runtime dependency. The inspected library comparisons retain their source scope (`[PLAN-fact:practice:interchange-dependency-observations]`).

**Decision (Refused dependencies)** · `dec:xchg:refused-dependencies` Retain the refusal of an independent serde value model, a half-precision conversion crate and a hex-decoding crate for test vectors, and admit no second CBOR implementation to a production closure; a development closure that carries one decides no transport bytes. First-party binary16 conversions and vector decoding retain their correctness obligations. The derived profile of (`[PLAN-cav:xchg:sealed-declaration-subset]`) requires explicit admission of serde/serde_derive and the shared macro build-host closure; neither source extraction nor an admitted private subset admits broader derive, profile or consumer closures. Serde supplies an event protocol, not replacement byte decisions or a replacement for the complete value model. Existing mandatory predicate obligations remain operative until their explicit amendment under (`cav:testing:adoption-scope`).

**Explanation (First-party binary16 conversion)** · `expl:xchg:refused-dependencies-context-2` Keep binary16 narrowing and widening first-party so the shortest-form decision remains visible beside its correctness witnesses; a conversion dependency would not discharge those witnesses (`dec:xchg:refused-dependencies`).

**Explanation (First-party vector decoding)** · `expl:xchg:refused-dependencies-context-4` Keep hex decoding for test vectors first-party rather than add supply-chain surface for that small support function. First-party traversal and canonical encoding retain byte decisions; serde supplies the event protocol, not derive-selected field order or another byte implementation (`dec:xchg:refused-dependencies`).

**Explanation (Admission is per closure)** · `expl:xchg:refused-dependencies-context-5` Moving source or admitting one private execution does not admit another consumer closure. Broader forms, naming selections and build-host dependencies require their own admission (`dec:xchg:refused-dependencies`); built-subset descriptions remain revision-bounded inventory (`[PLAN-fact:practice:interchange-dependency-observations]`).

**Decision (Interchange dependency selection and refusals)** · `dec:extraction:interchange-dependency-policy` Adopt the dependency criteria and refusals in (`just:xchg:dependency-argument`), (`expl:xchg:dependency-argument-context-1`), (`expl:xchg:dependency-argument-context-2`), (`expl:xchg:dependency-argument-context-3`), (`dec:xchg:refused-dependencies`), (`expl:xchg:refused-dependencies-context-2`), (`expl:xchg:refused-dependencies-context-4`), (`expl:xchg:refused-dependencies-context-5`). Keeping byte decisions first-party and dependencies scoped to their admitted interface or development purpose makes supply-chain and consumer effects reviewable. Historical versions confer no fresh admission; retained extraction predicates and bounded evidence remain operative until their explicit amendments (`cav:testing:adoption-scope`).

**Explanation (XSD engine admission rationale)** · `expl:xchg:regexp-engine-context-2` For the interchange engine selection of (`[PLAN-dec:xchg:counted-xsd-engine]`) behind (`[PLAN-dec:xchg:regexp-seam]`), refuse the alternative of a linear-time mainstream engine with a first-party translator in front of it. Each dialect divergence in (`[PLAN-rep:xchg:xsd-divergences]`) is a place where translation could silently recognize a different language from either specification, adding another conformance responsibility. Selecting an XSD-native engine does not acquire a linear-time runtime guarantee or discharge the counted-work and qualification obligations of (`[DESIGN-rule:execution:counted-library-work]`), (`[CONCEPT-inv:execution:exhaustion-cannot-masquerade-as-completion]`), (`[DESIGN-rule:execution:distinct-exhaustion-error]`). This is the dependency-admission rationale for that scoped selection, not a universal ban on translation mechanisms in every faithful implementation.

**Decision (Scoped XSD engine admission rationale)** · `dec:extraction:xsd-engine-admission-rationale` Adopt (`expl:xchg:regexp-engine-context-2`) as the dependency-admission rationale for the scoped interchange engine selection. Keeping the dialect responsibility at the admitted XSD seam avoids a second interpretation whose conformance would need separate evidence; the selection still owes its runtime and qualification evidence. This Decision admits no new source or version, changes no language or execution guarantee, and claims no backend qualification. Existing seam, membership and runtime contracts retain their authority.

**Decision (Standard dependency admission)** · `dec:testing:dependency-tool` Use root `deny.toml` with cargo-deny's `bans.allow` entries restricted to exact admitted package versions and its source allowlists restricted to admitted registries and Git repositories. Local packages are explicitly admitted as needed; do not exclude unpublished graph roots. Run it on root, fuzz and each detached-consumer graph. Exact Git revisions, source overrides, workspace membership and architectural boundaries remain manifest/lock/configuration review. The admission record, not a tool-generated list, decides what is allowed (`fact:extraction:common-admission`), (`[PRACTICE-alg:practice:dependency-qualification]`), (`[PRACTICE-prin:practice:review-confidence]`). The standard configuration surfaces are [cargo-deny bans](https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html) and [sources](https://embarkstudios.github.io/cargo-deny/checks/sources/cfg.html).

**Caveat (Checksum and review boundary)** · `cav:testing:deny-limits` Cargo-deny's package/source allowlists do not compare a repository Markdown checksum table against Cargo.lock. Cargo checks a registry archive against the lock when it downloads and unpacks it, not on each offline build from an already unpacked cache, so the estate's cache provenance carries that consistency between fetches; review preserves the separate admission-record/lock checksum agreement. Exact Git pins and absence of source overrides are also reviewed rather than inferred from a URL allowlist. This is a deliberate replacement of bespoke evidence, requiring explicit amendments of retained predicate obligations under (`cav:testing:adoption-scope`); do not claim identical automatic coverage or write another checksum comparator (`[PRACTICE-alg:practice:dependency-qualification]`), (`cav:testing:adoption-scope`). See [Cargo lockfiles](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html) and the [cargo-deny command contract](https://embarkstudios.github.io/cargo-deny/cli/common.html).

**Decision (Dependency checks and replacement evidence)** · `dec:practice:dependency-replacement-evidence` Adopt (`[PLAN-expl:testing:discipline]`), (`[PLAN-tab:testing:discipline]`), (`dec:testing:dependency-tool`), (`[PRACTICE-alg:practice:dependency-qualification]`), (`cav:testing:deny-limits`) as the dependency-checking and replacement-evidence policy. Standard tools enforce their documented scope, review joins admission records to resolved sources and checksums, and public tests witness behavior; reproducing a source scanner would add a second authority without proving an architectural boundary (`[PRACTICE-prin:practice:review-confidence]`). These responsibilities preserve the distinction between historical evidence and newly executed evidence (`[PRACTICE-rule:practice:evidence-records]`). They adopt no identical-rejection claim and retire no mandatory extraction predicate or present-entry script: those changes require their explicit amendments and qualified cutover (`cav:testing:adoption-scope`), (`[PLAN-tab:testing:record-migration]`).

**Procedure (Engine fork maintenance)** · `alg:practice:engine-fork-maintenance` Retain the qualified upstream base of the engine integration branch without rebasing onto or merging later upstream history. Port a needed upstream correction as the fork's own reviewed change and record the upstream object it corresponds to. Pin the resulting integration object only after its source qualification. Record its exact upstream base, ancestry, licence, source and resolved feature closure. Establish correspondence between that object and the source exercised by the witness. Examine the actual diff and fixes rather than transferring an audit verdict from another object or inferring correctness from API/version agreement. Enable boxed only with the qualified arena-box pinning restriction. Keep collections, serde, allocator-api2 and benchmark features disabled in the resolved graph. Enable stable standard-allocator integration only for a concrete use that needs it. Qualify compiler APIs, bounds and forwarding on the recorded compiler rather than treating a target version as a result. Include the safe erasure functions and the non-retagging movement premise in the source audit, not only blocks containing unsafe. Record compatibility and memory-model evidence against the integrated source under (`[DESIGN-verif:execution:engine-allocator-ownership]`). Record the source, diff, fixes and feature closure examined, what the examination established and its limits. This maintenance method preserves the reviewed ownership foundation while allowing needed corrections to be examined as explicit changes (`[PRACTICE-alg:practice:dependency-qualification]`), (`[PLAN-alg:practice:engine-qualification-records]`).

**Procedure (Tool admission and provisioning)** · `alg:practice:verification-tool-admission` Admit each verification tool through the dependency/tool-admission record with the evidence in (`tab:practice:verification-tool-admission`) before the entry invokes it. Verify the selected executable in the environment in which the entry will run. Provision tools from the reviewed artifacts rather than installing or upgrading them in the invoker. Record admitted versions and configuration together. Record the selected tool's identity with the execution evidence. Keep gate tools out of product dependency closures. Exact artifact and compatibility evidence makes invocation reproducible without treating a version name as proof of the executable used.

**Table (Verification tool admission evidence)** · `tab:practice:verification-tool-admission` Record these joins for each tool before relying on its results.

|Admission subject|Duty|
|-----------------|----|
|Release/source|Record exact release, source and licence.|
|Artifact|Record executable or distribution checksum and acquisition/build provenance.|
|Compatibility|Verify host compatibility and support for the selected configuration.|
|Closure|Record any tool dependency closure.|
|Provisioning|Join provisioned artifacts to their reviewed provenance.|
|Execution|Record actual tool identity with the run rather than relying solely on the intended version.|

**Table (Selected registry lock identities)** · `tab:extraction:registry-lock`

|Registry package|Version|SHA-256 checksum|
|----------------|-------|----------------|
|ahash|0.8.12|5a15f179cd60c4584b8a8c596927aadc462e27f2ca70c04e0071964a73ba7a75|
|aho-corasick|1.1.5|c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba|
|alloca|0.4.0|e5a7d05ea6aea7e9e64d25b9156ba2fee3fdd659e34e41063cd2fc7cd020d7f4|
|anes|0.1.6|4b46cbb362ab8752921c97e041f5e366ee6297bd428a31275b9fcf1e380f7299|
|anstream|1.0.0|824a212faf96e9acacdbd09febd34438f8f711fb84e09a8916013cd7815ca28d|
|anstyle|1.0.14|940b3a0ca603d1eade50a4846a2afffd5ef57a9feac2c0e2ec2e14f9ead76000|
|anstyle-parse|1.0.0|52ce7f38b242319f7cabaa6813055467063ecdc9d355bbb4ce0c68908cd8130e|
|anstyle-query|1.1.5|40c48f72fd53cd289104fc64099abca73db4166ad86ea0b4341abe65af83dadc|
|anstyle-wincon|3.0.11|291e6a250ff86cd4a820112fb8898808a366d8f9f58ce16d1f538353ad55747d|
|anyhow|1.0.104|330a5ed07fa54e4702c9d6c4174f74427fc0ef6e214bbd677ae50a5099946470|
|ar_archive_writer|0.5.5|523e5e187fff36fcb8d1d19ccf0ca4ca43ec3d158316057f66dc6f72716bc5ec|
|arbitrary|1.4.2|c3d036a3c4ab069c7b410a2ce876bd74808d2d0888a82667669f8e783a898bf1|
|arrayvec|0.7.8|d3fb67a6e08acf24fdeccbac2cb6ac4305825bd1f117462e0e6f2f193345ad56|
|async-graphql-parser|7.2.1|e64ef70f77a1c689111e52076da1cd18f91834bcb847de0a9171f83624b07fbf|
|async-graphql-value|7.2.1|3e3ef112905abea9dea592fc868a6873b10ebd3f983e83308f995d6284e9ba41|
|async-trait|0.1.92|82f6aeea286b8eb4dd3431a1be1b59d290ace00f5bfd8e2a159bc2a05e2c1667|
|autocfg|1.5.1|f2032f911046de80f0a198e0901378627c33f59ea0ac00e363d481118bd70a53|
|bit-set|0.11.1|56d87354e4229f54a44f7bf2435906a4656dba36026ab6eaca629a2c436a691c|
|bit-vec|0.10.1|5727b15fa97d4f4fee0a3b7c3d550ed0269f54329207b86388de918604e31269|
|bitflags|2.13.2|3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06|
|blake3|1.8.8|64c0e36294adc8db531500e3f2b8ec75c4af9177271e9c6d33f93609d56e57cd|
|block-buffer|0.12.1|d2f6c7dbe95a6ed67ad9f18e57daf93a2f034c524b99fd2b76d18fdfeb6660aa|
|borsh|1.8.1|553c5d846a6ba5150c65e3b1b8ec073bcf1abc20f9b7220de384a4443ea4e20a|
|borsh-derive|1.8.1|12cdfe656708a01f89b451a7d36466e6fe6c414de0aa18fc54f864f6f9ca9f56|
|bumpalo|3.20.3|72f5acc6cb2ba439de613abc23857ec3d78374d8ed5ac84e9d11336e87da8649|
|bytes|1.12.1|fc652a48c352aef3ea3aed32080501cf3ef6ed5da78602a020c991775b0aff04|
|cast|0.3.0|37b2a672a2cb129a2e41c10b1224bb368f9f37a2b16b612598138befd7b37eb5|
|cc|1.10.0|86e055fa6e3e40ad6187ba25b6855eeb635d5271f8e0f0e1e9a5826b8d75bea0|
|cfg-if|1.0.5|4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600|
|cfg_aliases|0.2.2|f079e83a288787bcd14a6aea84cee5c87a67c5a3e660c30f557a3d24761b3527|
|chacha20|0.10.2|65c35e4b699c7e15ccbe7ee35c005e4fc0a278d22238a2857e6ce2dadeda1b06|
|ciborium|0.2.2|42e69ffd6f0917f5c029256a24d0161db17cea3997d185db0d35926308770f0e|
|ciborium-io|0.2.2|05afea1e0a06c9be33d539b876f1ce3692f4afea2cb41f740e7743225ed1c757|
|ciborium-ll|0.2.2|57663b653d948a338bfb3eeba9bb2fd5fcfaecb9e199e87e1eda4d9e8b240fd9|
|clap|4.6.7|aa8876b300ab35ba921adea3dfd70157a46249b33f95c9084ae5709785478946|
|clap_builder|4.6.7|ec0797fb7aeb1406c84efac526901f7ec3ead2124f946b494e72879d4b54704d|
|clap_derive|4.6.7|f9c751b79415d4e559e3d1fcf128e09e720eb673a06d26cf6f392d37d75b66e0|
|clap_lex|1.1.1|1c133bc6a41be0d194c306b5506d15e6feeea7b1d6604bd3f8310dfb2ca96486|
|colorchoice|1.0.5|1d07550c9036bf2ae0c684c4297d503f838287c83c53686d05370d0e139ae570|
|constant_time_eq|0.6.2|144e7f1de087984240b7816d47f698b414979faa6f40839c5b86d6bd47db57b7|
|core_detect|1.0.0|7f8f80099a98041a3d1622845c271458a2d73e688351bf3cb999266764b81d48|
|cpufeatures|0.3.1|5ca28b0ae3115b884660db4118d803791fd6756b6e88f39c0f3f7859060d7566|
|criterion|0.8.2|950046b2aa2492f9a536f5f4f9a3de7b9e2476e575e05bd6c333371add4d98f3|
|criterion-plot|0.8.2|d8d80a2f4f5b554395e47b5d8305bc3d27813bacb73493eb1001e8f76dae29ea|
|crunchy|0.2.4|460fbee9c2c2f33933d720630a6a0bac33ba7053db5344fac858d4b8952d77d5|
|crypto-common|0.2.2|ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453|
|digest|0.11.3|f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2|
|displaydoc|0.2.7|c6232dd377dcc64799954cbd3a9bb882e9cdc1308ccd87b1c098f1fb2eaf82a8|
|either|1.19.0|0e9c71c2167ca323c882b99918929403426e2373ea17242ff5653e0d5e1058be|
|enum_dispatch|0.3.13|aa18ce2bc66555b3218614519ac839ddb759a7d6720732f979ef8d13be147ecd|
|equivalent|1.0.3|00d174d5400e5e8fd687ad1049e2f578285fa914201b1af7e8b112a4546bd826|
|errno|0.3.14|39cab71617ae0d63f51a36d69f866391735b51691dbda63cf6f96d042b63efeb|
|fastrand|2.5.0|da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223|
|find-msvc-tools|0.1.15|1c66915cc5391097de7a2b0b972e8505aa33c0df401fd3a6811dbdb32881ba48|
|fnv|1.0.7|3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1|
|futures-channel|0.3.34|b1f9e3d69d39e4862ffed03ed071a76f9a13ba1d9109d355b0f0aa6b15e393c4|
|futures-core|0.3.34|92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e|
|futures-executor|0.3.34|031b47cf1a3c6cc8bc2fc76cd437f521619387907d469316e7c0bc278f1f5432|
|futures-macro|0.3.34|9fb9654ba8355388abeb8dcb4fc62f511300867002afc858860463bdd9fe0c44|
|futures-sink|0.3.34|1944426bf7d03f1d14f708785e4b33efd750b36d48a157b836b3efc15ede8e1d|
|futures-task|0.3.34|cd417de3d1d015fc3bfd2b1ea46dfc7bab72ef86f1cc7cc9c78e728b34a6d1fd|
|futures-util|0.3.34|0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc|
|getrandom|0.3.4|899def5c37c4fd7b2664648c28120ecec138e4d395b459e5ca34f9cce2dd77fd|
|getrandom|0.4.3|300e883d756b2e4ec94e02791f39b04b522276138852cfc41d9fb7e904106099|
|half|2.7.1|6ea2d84b969582b4b1864a92dc5d27cd2b77b622a8d79306834f1be5ba20d84b|
|hashbrown|0.17.1|ed5909b6e89a2db4456e54cd5f673791d7eca6732202bbf2a9cc504fe2f9b84a|
|heck|0.5.0|2304e00983f87ffb38b55b444b5e3b60a884b5d30c0fca7d82fe33449bbe55ea|
|http|1.5.0|918d3568bebf352712bc2ef3d46a8bcf1a75b373be6539de198e9105cbbf9ce0|
|httpdate|1.0.3|df3b46402a9d5adb4c86a0cf463f42e19994e3ee891101b1841f30a545cb49a9|
|hybrid-array|0.4.15|27f864f10dfb56725ce5ce5472bc52252c8f93a4ab86327122cebf62c5f59a17|
|icu_casemap|1.5.1|9ff0c8ae9f8d31b12e27fc385ff9ab1f3cd9b17417c665c49e4ec958c37da75f|
|icu_casemap_data|1.5.1|02bd9f6276270c85a5cd54611adbbf94e993ec464a2a86a452a6c565b7ded5d9|
|icu_collections|1.5.0|db2fa452206ebee18c4b5c2274dbf1de17008e874b4dc4f0aea9d01ca79e4526|
|icu_locid|1.5.0|13acbb8371917fc971be86fc8057c41a64b521c184808a698c02acc242dbf637|
|icu_locid_transform|1.5.0|01d11ac35de8e40fdeda00d9e1e9d92525f3f9d887cdd7aa81d727596788b54e|
|icu_locid_transform_data|1.5.1|7515e6d781098bf9f7205ab3fc7e9709d34554ae0b21ddbcb5febfa4bc7df11d|
|icu_properties|1.5.1|93d6020766cfc6302c15dbbc9c8778c37e62c14427cb7f6e601d849e092aeef5|
|icu_properties_data|1.5.1|85fb8799753b75aee8d2a21d7c14d9f38921b54b3dbda10f5a3c7a7b82dba5e2|
|icu_provider|1.5.0|6ed421c8a8ef78d3e2dbc98a973be2f3770cb42b606e3ab18d6237c4dfde68d9|
|icu_provider_macros|1.5.0|1ec89e9337638ecdc08744df490b221a7399bf8d164eb52a665454e60e075ad6|
|indexmap|2.14.2|cc4e190f5d26ca7051642629da2c52fc03bde85a03197c99408dcd291734c855|
|is_terminal_polyfill|1.70.2|a6cb138bb79a146c1bd460005623e142ef0181e3d0219cb493e02f7d08a35695|
|itertools|0.13.0|413ee7dfc52ee1a4949ceeb7dbc8a33f2d6c088194d9f922fb8318faf1f01186|
|itoa|1.0.18|8f42a60cbdf9a97f5d2305f08a87dc4e09308d1276d28c869c684d7777685682|
|jobserver|0.1.35|1c00acbd29eabad4a2392fa0e921c874934dbbf4194312ad20f04a0ed67a3cb3|
|js-sys|0.3.106|7883d941dae510fb2d978fc3fe018c71c9e2892fd38854de3e8b92c2e5ad9cc5|
|lazy_static|1.5.1|20870f649af7073d53e38067b2a84312175d56ea15217e1b15bc83506ec50afb|
|libc|0.2.191|65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a|
|libfuzzer-sys|0.4.13|a9fd2f41a1cba099f79a0b6b6c35656cf7c03351a7bae8ff0f28f25270f929d2|
|linux-raw-sys|0.12.1|32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53|
|litemap|0.7.5|23fb14cb19457329c82206317a5663005a4d404783dc74f4252769b0d5f42856|
|log|0.4.34|f9f8bd3e56ce4dfc153cf470fffbfa98c7620958b312ca5c3a4b8d5181fd13c6|
|matchers|0.2.0|d1525a2a28c7f4fa0fc98bb91ae755d1e2d1505079e05539e35bc876b5d65ae9|
|memchr|2.8.3|cf8baf1c55e62ffcace7a9f06f4bd9cd3f0c4beb022d3b367256b91b87513d98|
|metrics|0.24.6|89550ee9f79e88fef3119de263694973a8adb26c21d75322164fb8c493039fe2|
|nu-ansi-term|0.50.3|7957b9740744892f114936ab4a57b3f487491bbeafaf8083688b16841a4240e5|
|num-traits|0.2.19|071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841|
|object|0.39.1|2e5a6c098c7a3b6547378093f5cc30bc54fd361ce711e05293a5cc589562739b|
|once_cell|1.21.4|9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50|
|once_cell_polyfill|1.70.2|384b8ab6d37215f3c5301a95a4accb5d64aa607f1fcb26a11b5303878451b4fe|
|oorandom|11.1.5|d6790f58c7ff633d8771f42965289203411a5e5c68388703c06e14f24770b41e|
|opentelemetry|0.33.1|8c1f1a6ac9c875a4941e4c7c085b61e8f4daa326de03b4701768c3491a6ad9ee|
|opentelemetry-http|0.33.1|302249bd8ee804789faaa7b5b2cbf79bc61cb864714079c644e3828af5b7e811|
|opentelemetry-otlp|0.33.1|0756af24841e367128ef31c831999937b8b5c5197d47914590d8f4e2e88c2e1a|
|opentelemetry-proto|0.33.1|d576f5dddc3299341bcd85a04be17b2564844c0c9563214f02d85f2524d1afae|
|opentelemetry_sdk|0.33.1|372a912db2974d1990207006fd0e3aa0ef3fd4ad3be43c65cfaadf2206866061|
|page_size|0.6.0|30d5b2194ed13191c1999ae0704b7839fb18384fa22e49b57eeaa97d79ce40da|
|percent-encoding|2.3.2|9b4f627cb1b25917193a259e49bdad08f671f8d9708acfd5fe0a8c1455d87220|
|pest|2.9.6|5ec53fd1d256900a9a771bf2720d42cef6f8bc91b4e25065fbd291e3e7222576|
|pest_stack_guard|1.0.1|9ac6154fd4418b8f0b82532c59c26f303f9ca59a64c883e8ce3971fd82733439|
|pin-project-lite|0.2.17|a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd|
|portable-atomic|1.15.0|05c8b63e8d9609db387f0324918f81d68fe27748f084ef092fb35954d0539a85|
|ppv-lite86|0.2.21|85eae3c4ed2f50dcfe72643da4befc30deadb458a9b590d720cde2f2b1e97da9|
|proc-macro-crate|3.5.0|e67ba7e9b2b56446f1d419b1d807906278ffa1a658a8a5d8a39dcb1f5a78614f|
|proc-macro2|1.0.107|985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9|
|proptest|1.12.0|b8530004ccb15eae51c7e40009fbe317f341f804db54dc033eec1c50be28cfa0|
|prost|0.14.4|528ac67416ff8646872a3c02cad9cc4ee5dc9f9540c9b10771855c95cb2e5ae1|
|prost-derive|0.14.4|b570b25f7617e43d59005d0990ccb79e950a423952cea19671b7a876da390adf|
|psm|0.1.32|4dcd034599e63b970727f70d79e02d62390a4a84f7c6b827c27c46d5ac3fa622|
|quick-error|1.2.3|a1d01941d82fa2ab50be1e79e6714289dd7cde78eba4c074bc5a4374f650dfe0|
|quote|1.0.47|1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001|
|r-efi|5.3.0|69cdb34c158ceb288df11e18b4bd39de994f6657d83847bdffdbd7f346754b0f|
|r-efi|6.0.0|f8dcc9c7d52a811697d2151c701e0d08956f92b0e24136cf4cf27b57a6a0d9bf|
|rand|0.10.3|65c9fb96cbc91e3478eaae79a69fcd3f1ae4ad052e471fe6732fff548984b4af|
|rand|0.9.5|b9ef1d0d795eb7d84685bca4f72f3649f064e6641543d3a8c415898726a57b41|
|rand_chacha|0.9.0|d3022b5f1df60f26e1ffddd6c66e8aa15de382ae63b3a0c1bfc0e4d3e3f325cb|
|rand_core|0.10.1|63b8176103e19a2643978565ca18b50549f6101881c443590420e4dc998a3c69|
|rand_core|0.9.5|76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c|
|rand_xorshift|0.5.0|60aa6af80be32871323012e02e6e65f8a7cc7890931ae421d217ad8fe0df2ccf|
|rapidhash|4.5.1|5da7e78a036ce858e8d55b7e7dc8ba3a88b78350fd2155d3591bbd966b58589e|
|regex|1.13.1|f020237b6c8eed93db2e2cb53c00c60a8e1bc73da7d073199a1180401450218d|
|regex-automata|0.4.18|ad8553b9b26413251cbf30e620595c7a41b3887f03da04579c0e6b0d6a06b4b2|
|regex-syntax|0.8.11|d6f6ff9a378485b298a5286656da665ba74413d36db0979633275d2e708145d4|
|rustix|1.1.6|e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa|
|rustversion|1.0.23|cf54715a573b99ac80df0bc206da022bcd442c974952c7b9720069370852e21f|
|rusty-fork|0.3.1|cc6bf79ff24e648f6da1f8d1f011e9cac26491b619e6b9280f2b47f1774e6ee2|
|same-file|1.0.6|93fc1dc3aaa9bfed95e02e6eadabb4baf7e3078b0bd1b4d7b6b0b68378900502|
|secrecy|0.10.3|e891af845473308773346dc847b2c23ee78fe442e0472ac50e22a18a93d3ae5a|
|serde|1.0.229|4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba|
|serde_core|1.0.229|67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48|
|serde_derive|1.0.229|e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348|
|serde_json|1.0.154|e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6|
|sha2|0.11.1|47d7069beb7d6ac7b9acd1039986e73443f24234f41074da099d6f994ac9ad19|
|sharded-slab|0.1.7|f40ca3c46823713e0d4209592e8d6e826aa57e928f09752619fc696c499637f6|
|shlex|2.0.1|f8fadd59c855ef2080decdef8ff161eb6661b86933c9d82e5ba29dc602a55aba|
|slab|0.4.12|0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5|
|smallvec|1.16.3|5b3dc8af474f516a851ff4bd12db780f948b9250ad37211e4eec0bccea54e01b|
|stable_deref_trait|1.2.1|6ce2be8dc25455e1f91df71bfa12ad37d7af1092ae736f3a6cd0e37bc7810596|
|stacker|0.1.25|707f49d46706bacf8a2b00d51dace3f9de527c13eec3778f570c411f89e69967|
|strsim|0.11.1|7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f|
|syn|2.0.119|872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297|
|syn|3.0.10|4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79|
|synstructure|0.13.2|728a70f3dbaf5bab7f0c4b1ac8d7ae5ea60a4b5549c8a5914361c99147a709d2|
|synstructure|0.14.0|901704edd0dfe137f1987838ee4f259e4e063c31371bdb423f7ae38ec6f77f02|
|tempfile|3.27.0|32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd|
|thiserror|2.0.21|09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e|
|thiserror-impl|2.0.21|fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524|
|thread_local|1.1.10|1ad99c4c6d32803332c548b1af0540b357b3f5fc0be8f6c6bfe8b2e6ae784070|
|tinystr|0.7.6|9117f5d4db391c1cf6927e7bea3db74b9a1c1add8f7eda9ffd5364f40f57b82f|
|tinytemplate|1.2.1|be4d6b5f19ff7664e8c98d03e2139cb510db9b0a60b55f8e8709b689d939b6bc|
|toml_datetime|1.1.3+spec-1.1.0|173f25c883cd2176a2d8212155638c0a60d484a9d84546d270866f40f56b6e49|
|toml_edit|0.25.17+spec-1.1.0|e3641d5bbb5349a79e1020a242d251efbc546ad8048d133958323ce9c40a9c9c|
|toml_parser|1.1.5+spec-1.1.0|baa693a8032d7e1cada7d0041e96126df243179ff061456783ac7f12bda4744c|
|tracing|0.1.44|63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100|
|tracing-attributes|0.1.31|7490cfa5ec963746568740651ac6781f701c9c5ea257c58e057f3ba8cf69e8da|
|tracing-core|0.1.36|db97caf9d906fbde555dd62fa95ddba9eecfd14cb388e4f491a66d74cd5fb79a|
|tracing-log|0.2.0|ee855f1f400bd0e5c02d150ae5de3840039a3f54b025156404e34c23c03f47c3|
|tracing-serde|0.2.0|704b1aeb7be0d0a84fc9828cae51dab5970fee5088f83d1dd7ee6f6246fc6ff1|
|tracing-subscriber|0.3.23|cb7f578e5945fb242538965c2d0b04418d38ec25c79d160cd279bf0731c8d319|
|typenum|1.20.1|b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20|
|ucd-trie|0.1.7|2896d95c02a80c6d6a5d6e953d479f5ddf2dfdb6a244441010e373ac0fb88971|
|unarray|0.1.4|eaea85b334db583fe3274d12b4cd1880032beab409c0d774be044d4480ab9a94|
|unicode-ident|1.0.27|a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563|
|utf8parse|0.2.2|06abde3611657adf66d383f00b093d7faecc7fa57071cce2578660c9f1010821|
|valuable|0.1.1|ba73ea9cf16a25df0c8caa16c51acb937d5712a8429db78a3ee29d5dcacd3a65|
|version_check|0.9.5|0b928f33d975fc6ad9f86c8f283853ad26bdd5b10b7f1542aa2fa15e2289105a|
|wait-timeout|0.2.1|09ac3b126d3914f9849036f826e054cbabdc8519970b8998ddaf3b5bd3c65f11|
|walkdir|2.5.0|29790946404f91d9c5d06f9874efddea1dc06c5efe94541a7d6863108e3a5e4b|
|wasip2|1.0.4+wasi-0.2.12|b67efb37e106e55ce722a510d6b5f9c17f083e5fc79afc2badeb12cc313d9487|
|wasm-bindgen|0.2.129|9bb54f33acc68fd454578d9820b0bde1a1a3d17aa17bb7b6595806d02886d409|
|wasm-bindgen-macro|0.2.129|2e29d0c35b16e224a7eeb5cd2d25e3e1968fbd65604117b44d3b789d00ee8535|
|wasm-bindgen-macro-support|0.2.129|6f501a8bc3719dba86ef8ae4728879c08001bea749eb1333ac5b91e040e2a6b7|
|wasm-bindgen-shared|0.2.129|23f0c9c52aa7cd7d77769a4cfe2a9adb1b331f489a41d912ce14513d5ab995c6|
|winapi|0.3.9|5c839a674fcd7a98952e593242ea400abe93992746761e38641405d28b00f419|
|winapi-i686-pc-windows-gnu|0.4.0|ac3b87c63620426dd9b991e5ce0329eff545bccbbb34f3be09ff6fb6ab51b7b6|
|winapi-util|0.1.11|c2a7b1c03c876122aa43f3020e6c3c3ee5c05081c9a00739faf7503aeba10d22|
|winapi-x86_64-pc-windows-gnu|0.4.0|712e227841d057c1ee1cd2fb22fa7e5a5461ae8e48fa2ca79ec42cfc1931183f|
|windows-link|0.2.1|f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5|
|windows-sys|0.61.2|ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc|
|winnow|1.0.4|23b97319f7b8343df12cc98938e5c3eb436064524c8d2b4e30a1d3a36eecdf81|
|wit-bindgen|0.57.1|1ebf944e87a7c253233ad6766e082e3cd714b5d03812acc24c318f549614536e|
|writeable|0.5.5|1e9df38ee2d2c3c5948ea468a8406ff0db0b29ae1ffde1bcf20ef305bcc95c51|
|yoke|0.7.5|120e6aef9aa629e3d4f52dc8cc43a015c7724194c97dfaf45180d2daf2b77f40|
|yoke-derive|0.7.5|2380878cad4ac9aac1e2435f3eb4020e8374b5f13c296cb75b4620ff8e229154|
|zerocopy|0.8.63|e5fe1f8f1b06191a00962174c61aa5005e0bb391a6d80d07e24d115c01a92ed8|
|zerocopy-derive|0.8.63|863ad3ac83293fb4d740aedbfdc9240dd8d1a50c1099acd76ce80ce7c7230c7f|
|zerofrom|0.1.8|0ec05a11813ea801ff6d75110ad09cd0824ddba17dfe17128ea0d5f68e6c5272|
|zerofrom-derive|0.1.8|f75b4683f6c7f45248d4d64056a24298c6281e0993356d7d1b4a1a962ef10d4a|
|zeroize|1.9.1|e13084392c5e4bc371903e2935a5eaeed24905a7511356b883835e18a78f6879|
|zerovec|0.10.4|aa2b893d79df23bfb12d5461018d408ea19dfafe76c2c7ef6d4eba614f8ff079|
|zerovec-derive|0.10.4|3e3c6377872d72510393f688a555d7097b0f741995c7a00f0407f786dd486b2d|
|zmij|1.0.23|29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b|
