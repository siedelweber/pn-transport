#!/usr/bin/env bash
# The entry selects a declared checkout, Cargo home, tools and output root before isolating the gate.
set -u
TIMEFORMAT=$'OWN-TIME user=%3U sys=%3S'

if [[ ${1:-} == --launch || ${1:-} == --probe-env || ${1:-} == --probe-outside-path || ${1:-} == --probe-symlink-path || ${1:-} == --probe-read ]]; then
    root=$(pwd -P)
    output=${2:-}
    if [[ -z $output || $output != /* || ! -d $output || ! -d $root/.git ]]; then
        printf 'ENTRY-REFUSAL checkout or absolute output root absent\n' >&2
        exit 2
    fi
    if [[ -z ${HOME:-} ]]; then
        printf 'ENTRY-REFUSAL HOME is absent\n' >&2
        exit 2
    fi
    resolved_selection() {
        local value=$1 label=$2 resolved
        if ! resolved=$(realpath -e -- "$value" 2>/dev/null); then
            printf 'ENTRY-REFUSAL %s cannot resolve\n' "$label" >&2
            return 2
        fi
        printf '%s\n' "$resolved"
    }
    cargo_home=${PN_TRANSPORT_CARGO_HOME-$HOME/.cargo}
    if [[ $cargo_home != /* ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME is empty or relative\n' >&2
        exit 2
    fi
    if [[ ! -d $cargo_home ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME is absent\n' >&2
        exit 2
    fi
    if [[ ! -x $cargo_home ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME is not searchable\n' >&2
        exit 2
    fi
    cargo_real=$(resolved_selection "$cargo_home" PN_TRANSPORT_CARGO_HOME) || exit 2
    home_real=$(resolved_selection "$HOME" HOME) || exit 2
    output_real=$(resolved_selection "$output" 'output root') || exit 2
    if [[ $cargo_real == / ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME is filesystem root\n' >&2
        exit 2
    fi
    if [[ $cargo_real == "$home_real" ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME is HOME\n' >&2
        exit 2
    fi
    if [[ $home_real == "$cargo_real"/* ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME contains HOME\n' >&2
        exit 2
    fi
    if [[ $root == "$cargo_real" || $root == "$cargo_real"/* ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME contains checkout\n' >&2
        exit 2
    fi
    if [[ $output_real == "$cargo_real" || $output_real == "$cargo_real"/* ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME contains output root\n' >&2
        exit 2
    fi
    if [[ ! -w $cargo_home ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_CARGO_HOME is not writable\n' >&2
        exit 2
    fi
    toolchain_bin=${PN_TRANSPORT_TOOLCHAIN_BIN-/usr/local/bin}
    if [[ $toolchain_bin != /* ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN is empty or relative\n' >&2
        exit 2
    fi
    if [[ ! -d $toolchain_bin ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN is absent\n' >&2
        exit 2
    fi
    if [[ ! -x $toolchain_bin ]]; then
        printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN is not searchable\n' >&2
        exit 2
    fi
    toolchain_real=$(resolved_selection "$toolchain_bin" PN_TRANSPORT_TOOLCHAIN_BIN) || exit 2
    tool_programs=(cargo rustc rustdoc rustfmt cargo-fmt cargo-clippy)
    tool_resolved=()
    for program in "${tool_programs[@]}"; do
        path=$toolchain_bin/$program
        if [[ ! -e $path ]]; then
            printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s is absent\n' "$program" >&2
            exit 2
        fi
        if [[ ! -f $path || ! -x $path ]]; then
            printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s is not executable\n' "$program" >&2
            exit 2
        fi
        hop=$toolchain_real/$program
        hops=0
        while [[ -L $hop ]]; do
            hops=$((hops + 1))
            if (( hops > 40 )); then
                printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s link exceeds 40 hops\n' "$program" >&2
                exit 2
            fi
            if ! target=$(readlink -- "$hop"); then
                printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s link cannot resolve\n' "$program" >&2
                exit 2
            fi
            if [[ $target == /* ]]; then
                case $target in
                    /usr/*|/var/usrlocal/*|/bin/*|/lib/*|/lib64/*) hop=$target; break ;;
                    *) printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s absolute link outside system binds\n' "$program" >&2; exit 2 ;;
                esac
            fi
            if ! next=$(realpath -m -s -- "$(dirname -- "$hop")/$target" 2>/dev/null); then
                printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s link cannot resolve\n' "$program" >&2
                exit 2
            fi
            case $next in
                "$toolchain_real"/*) hop=$next ;;
                *) printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s relative link leaves selected directory\n' "$program" >&2; exit 2 ;;
            esac
        done
        resolved=$(resolved_selection "$path" "PN_TRANSPORT_TOOLCHAIN_BIN $program") || exit 2
        case $resolved in
            "$toolchain_real"/*|/usr/*|/var/usrlocal/*|/bin/*|/lib/*|/lib64/*) ;;
            *) printf 'ENTRY-REFUSAL PN_TRANSPORT_TOOLCHAIN_BIN %s resolves outside sandbox binds\n' "$program" >&2; exit 2 ;;
        esac
        tool_resolved+=("$program=$resolved")
    done
    rustup_home=${PN_TRANSPORT_RUSTUP_HOME-}
    rustup_bind=()
    rustup_env=()
    rustup_real=none
    if [[ -n ${PN_TRANSPORT_RUSTUP_HOME+x} ]]; then
        if [[ $rustup_home != /* ]]; then
            printf 'ENTRY-REFUSAL PN_TRANSPORT_RUSTUP_HOME is empty or relative\n' >&2
            exit 2
        fi
        if [[ ! -d $rustup_home ]]; then
            printf 'ENTRY-REFUSAL PN_TRANSPORT_RUSTUP_HOME is absent\n' >&2
            exit 2
        fi
        if [[ ! -x $rustup_home ]]; then
            printf 'ENTRY-REFUSAL PN_TRANSPORT_RUSTUP_HOME is not searchable\n' >&2
            exit 2
        fi
        rustup_real=$(resolved_selection "$rustup_home" PN_TRANSPORT_RUSTUP_HOME) || exit 2
        rustup_bind=(--ro-bind "$rustup_home" /toolchain/rustup)
        rustup_env=(--setenv RUSTUP_HOME /toolchain/rustup)
    fi
    linter=${LINTER_BIN:-}
    if [[ $linter != /* ]]; then
        printf 'ENTRY-REFUSAL LINTER_BIN is empty or relative\n' >&2
        exit 2
    fi
    if [[ ! -f $linter ]]; then
        printf 'ENTRY-REFUSAL LINTER_BIN is absent\n' >&2
        exit 2
    fi
    if [[ ! -x $linter ]]; then
        printf 'ENTRY-REFUSAL LINTER_BIN is not executable\n' >&2
        exit 2
    fi
    linter_real=$(resolved_selection "$linter" LINTER_BIN) || exit 2
    linter_provenance=()
    if [[ -f $linter.provenance ]]; then
        linter_provenance=(--ro-bind "$linter.provenance" /tooling/superloop-lint.provenance)
    fi
    commit=$(git rev-parse HEAD) || exit 2
    if [[ -n $(git status --porcelain --untracked-files=no) ]]; then
        printf 'ENTRY-REFUSAL tracked checkout differs from %s\n' "$commit" >&2
        exit 2
    fi
    mkdir -p "$output/observations"
    extra=()
    inner=--inside
    case $1 in
        --probe-env) extra=(--setenv PN_UNDECLARED_PATH /cargo/private) ;;
        --probe-outside-path) extra=(--setenv PN_OBSERVE_ARTIFACT_DIR /cargo/private) ;;
        --probe-symlink-path) ln -sfn /cargo "$output/observations-link"; extra=(--setenv PN_OBSERVE_ARTIFACT_DIR /output/observations-link) ;;
        --probe-read) inner=--probe-read-inside; extra=(--setenv PN_PROBE_PATH "${3:-/var/home/unavailable}") ;;
    esac
    printf 'LAUNCH-CARGO-HOME host=%s real=%s inside=/cargo\n' "$cargo_home" "$cargo_real"
    printf 'LAUNCH-TOOLCHAIN-BIN host=%s real=%s inside=/toolchain/bin\n' "$toolchain_bin" "$toolchain_real"
    for resolved in "${tool_resolved[@]}"; do printf 'LAUNCH-TOOL host=%s\n' "$resolved"; done
    rustup_inside=none
    if [[ -n $rustup_home ]]; then rustup_inside=/toolchain/rustup; fi
    printf 'LAUNCH-RUSTUP-HOME host=%s real=%s inside=%s\n' "${rustup_home:-none}" "$rustup_real" "$rustup_inside"
    printf 'LAUNCH-LINTER host=%s real=%s inside=/tooling/superloop-lint\n' "$linter" "$linter_real"
    exec bwrap --die-with-parent --new-session --unshare-net --unshare-pid --unshare-uts --unshare-ipc \
        --clearenv --ro-bind /usr /usr --dir /var --ro-bind /var/usrlocal /var/usrlocal \
        --ro-bind /etc /etc --ro-bind /sys /sys \
        --ro-bind /bin /bin --ro-bind /lib /lib --ro-bind /lib64 /lib64 \
        --dir /toolchain --dir /tooling \
        --bind "$root" /work --bind "$cargo_home" /cargo --bind "$output" /output \
        --ro-bind "$toolchain_bin" /toolchain/bin "${rustup_bind[@]}" \
        --ro-bind "$linter" /tooling/superloop-lint "${linter_provenance[@]}" \
        --proc /proc --dev /dev --tmpfs /tmp --setenv HOME /work --setenv CARGO_HOME /cargo \
        --setenv CARGO_TARGET_DIR /output/target --setenv TMPDIR /tmp \
        --setenv RUSTC /toolchain/bin/rustc --setenv RUSTDOC /toolchain/bin/rustdoc \
        --setenv LINTER_BIN /tooling/superloop-lint "${rustup_env[@]}" \
        --setenv PATH /toolchain/bin:/usr/bin:/bin --setenv LANG C.UTF-8 \
        --setenv PN_TRANSPORT_ISOLATED yes --setenv PN_OBSERVE_ARTIFACT_DIR /output/observations \
        "${extra[@]}" --chdir /work /usr/bin/bash ci/check.sh "$inner"
fi

if [[ ${1:-} != --inside && ${1:-} != --probe-read-inside ]] || [[ ${PN_TRANSPORT_ISOLATED:-} != yes || $PWD != /work || ! -d /output || ! -d /cargo ]]; then
    printf 'ENTRY-REFUSAL use the isolated launcher\n' >&2
    exit 2
fi
if [[ -e /var/home || -e /home || -e /run/user || ! -e /proc/self/mountinfo ]]; then
    printf 'ENTRY-REFUSAL external home visible or mount evidence absent\n' >&2
    exit 2
fi
if [[ ${1:-} == --probe-read-inside ]]; then
    python3 -B -c 'import os; from pathlib import Path; path=Path(*Path(os.environ["PN_PROBE_PATH"]).parts); path.read_bytes()'
    exit $?
fi
for name in ${!PN_@}; do
    case $name in PN_TRANSPORT_ISOLATED|PN_OBSERVE_ARTIFACT_DIR) ;; *) printf 'ENTRY-REFUSAL undeclared runtime variable %s\n' "$name" >&2; exit 2 ;; esac
done
artifact=$(realpath -m "${PN_OBSERVE_ARTIFACT_DIR:-/missing}")
if [[ $artifact != /output/* || ! -d $artifact ]]; then
    printf 'ENTRY-REFUSAL artifact path outside declared output: %s\n' "$artifact" >&2
    exit 2
fi
if [[ ${LINTER_BIN:-} != /* || ! -x ${LINTER_BIN:-/missing} ]]; then
    printf 'ENTRY-REFUSAL executable LINTER_BIN absent\n' >&2
    exit 2
fi
set -o pipefail
source ci/gate_resources.sh
commit=$(git rev-parse HEAD) || exit 2
printf 'COMMIT=%s\n' "$commit"
printf 'ISOLATION=filesystem-allowlist,network-disabled checkout=/work cache=/cargo output=/output\n'
printf 'CARGO_HOME=%s TOOLCHAIN_BIN=%s RUSTC=%s RUSTDOC=%s RUSTUP_HOME=%s LINTER_BIN=%s\n' "$CARGO_HOME" /toolchain/bin "$RUSTC" "$RUSTDOC" "${RUSTUP_HOME:-none}" "$LINTER_BIN"
printf 'LINTER_BIN=%s\n' "$LINTER_BIN"
printf 'LINTER_VERSION=%s\n' "$("$LINTER_BIN" --version 2>&1)"
sha256sum "$LINTER_BIN"
if [[ -f $LINTER_BIN.provenance ]]; then
    printf 'LINTER_PROVENANCE_BEGIN=%s\n' "$LINTER_BIN.provenance"
    cat "$LINTER_BIN.provenance"
    printf 'LINTER_PROVENANCE_END\n'
else
    printf 'LINTER_PROVENANCE=unavailable\n'
fi
mkdir -p /output/target
export CARGO_NET_OFFLINE=true
export PN_TRANSPORT_METADATA=/output/resolution.json
export PN_TEST_WORKSPACE_METADATA=/output/metadata.json
root=$(gate_cgroup_root)
start=$(date -u +%s.%N)
gate_resource_sample /output/gate-resource-start.raw "$root"
times > /output/gate-cpu-start.raw
gate_resource_sample /output/gate-quiet-before-start.raw "$root"
sleep 1
gate_resource_sample /output/gate-quiet-before-end.raw "$root"
: > /output/gate-steps.tsv
failed=0

step() {
    local name=$1 status begun ended
    shift
    begun=$(date -u +%s.%N)
    gate_resource_sample "/output/gate-${name}-resource-start.raw" "$root"
    printf 'BATTERY=%s START=%s\n' "$name" "$begun"
    if { time nice -n 19 "$@"; } > "/output/gate-${name}.log" 2>&1; then status=0; else status=$?; failed=1; fi
    ended=$(date -u +%s.%N)
    gate_resource_sample "/output/gate-${name}-resource-end.raw" "$root"
    printf '%s\t%s\t%s\t%s\n' "$name" "$status" "$begun" "$ended" >> /output/gate-steps.tsv
    printf 'BATTERY=%s STATUS=%s WALL=%s LOG=/output/gate-%s.log\n' "$name" "$status" "$(awk -v a="$begun" -v b="$ended" 'BEGIN {printf "%.6f", b-a}')" "$name"
    if [[ $status != 0 ]]; then tail -n 30 "/output/gate-${name}.log"; fi
}

step compiler-identity /usr/bin/bash -c 'rustc -vV; rustc --print sysroot; cargo -V; cargo clippy -V; rustfmt -V'
if [[ $failed == 0 ]]; then step metadata /usr/bin/bash -c 'cargo metadata --no-deps --locked --offline --format-version=1 > /output/metadata.json'; fi
if [[ $failed == 0 ]]; then python3 -m json.tool /output/metadata.json > /dev/null || failed=1; fi
if [[ $failed == 0 ]]; then step resolution /usr/bin/bash -c 'cargo metadata --locked --offline --format-version=1 > /output/resolution.json'; fi
if [[ $failed == 0 ]]; then step graphql-off-resolution /usr/bin/bash -c 'cargo metadata --manifest-path packages/graphql-cbor/Cargo.toml --no-default-features --locked --offline --format-version=1 > /output/graphql-off-resolution.json'; fi
if [[ $failed == 0 ]]; then step graphql-engine-resolution /usr/bin/bash -c 'cargo metadata --manifest-path packages/graphql-cbor/Cargo.toml --no-default-features --features engine --locked --offline --format-version=1 > /output/graphql-engine-resolution.json'; fi
if [[ $failed == 0 ]]; then step fuzz-resolution /usr/bin/bash -c 'cargo metadata --manifest-path packages/interchange/fuzz/Cargo.toml --locked --offline --format-version=1 > /output/fuzz-resolution.json'; fi
if [[ $failed == 0 ]]; then step discipline python3 -B ci/discipline.py; fi
if [[ $failed == 0 ]]; then step feature-guard python3 -B ci/testkit_guard.py /output/resolution.json; fi
if [[ $failed == 0 ]]; then step launcher-controls bash ci/launcher_settings_controls.sh; fi
if [[ $failed == 0 ]]; then step boundary-controls python3 -B ci/discipline.py --controls; fi
if [[ $failed == 0 ]]; then step network-control /usr/bin/bash -c 'route=$(python3 -B -c "import socket; connection=socket.socket(); print(connection.connect_ex((\"1.1.1.1\",443)))"); curl --noproxy "*" -kfsS --connect-timeout 2 --max-time 3 https://1.1.1.1/ > /output/network-probe.body 2> /output/network-probe.error; status=$?; if [[ $status == 7 && ( $route == 101 || $route == 113 ) ]]; then printf "NETWORK-PROBE refusal=network-unreachable socket-errno=%s curl-status=%s\n" "$route" "$status"; else cat /output/network-probe.error; printf "NETWORK-PROBE unexpected socket-errno=%s curl-status=%s\n" "$route" "$status"; exit 2; fi'; fi
if [[ $failed == 0 ]]; then step linter "$LINTER_BIN" check --root .; fi
if [[ $failed == 0 ]]; then step markdown "$LINTER_BIN" fmt --check README.md CONTRIBUTING.md AGENTS.md adr/README.md adr/001-extraction.md adr/002-dependency-admission.md adr/003-document-foundations.md adr/004-interchange-obligations.md adr/008-interchange-conventions.md adr/009-interchange-concept.md adr/010-interchange-design.md adr/011-interchange-audit.md adr/012-interchange-commissioning.md adr/013-graphql-cbor-concept.md docs/design/extraction.md docs/design/graphql-cbor.md docs/extraction-guide.md docs/graphql-cbor-guide.md packages/cbor-serde/README.md packages/cddl-serde/README.md packages/document/README.md packages/document-derive/README.md packages/envelope/README.md packages/interchange/README.md packages/hash/README.md packages/graphql-cbor/README.md docs/design/transport-interface.md docs/design/transport-execution.md docs/design/transport-graphql.md docs/design/transport-composition.md docs/design/transport-documents.md docs/design/transport-design-status.md docs/design/transport-engine-storage.md docs/design/transport-accounting.md docs/design/transport-operations.md docs/design/transport-adapters.md docs/design/transport-native-values.md docs/design/transport-cddl-serde.md docs/design/transport-sdl-serde.md docs/design/transport-foundation.md docs/design/transport-constraints.md docs/design/transport-document-admission.md docs/design/transport-names.md docs/design/transport-sealed-access.md docs/design/transport-graphql-rules.md docs/design/transport-graphql-schema.md docs/design/transport-graphql-scalars.md docs/design/transport-wire-forms.md docs/design/transport-composition-mechanisms.md docs/design/transport-faithful-records.md docs/design/transport-graphql-retrieval.md docs/design/transport-request-admission.md docs/design/transport-graphql-engine.md docs/design/transport-graphql-exchange.md docs/design/transport-public-boundaries.md docs/design/transport-testing.md docs/concept/transport-testing.md docs/design/transport-values.md docs/concept/transport-invariants.md docs/concept/transport-principles.md adr/014-transport-basis.md docs/concept/transport-vision.md; fi
if [[ $failed == 0 ]]; then step rustfmt cargo +nightly fmt --all -- --check; fi
if [[ $failed == 0 ]]; then step build cargo +nightly build --workspace --all-targets --offline --locked --profile gate; fi
if [[ $failed == 0 ]]; then step release-check cargo +nightly check --workspace --release --offline --locked; fi
if [[ $failed == 0 ]]; then step no-default-check cargo +nightly check --workspace --no-default-features --offline --locked --profile gate; fi
if [[ $failed == 0 ]]; then step clippy cargo +nightly clippy --workspace --all-targets --offline --locked --profile gate -- -D warnings; fi
if [[ $failed == 0 ]]; then step clippy-all-features-gate cargo +nightly clippy --workspace --all-targets --all-features --offline --locked --profile gate -- -D warnings; fi
if [[ $failed == 0 ]]; then step clippy-all-features-release cargo +nightly clippy --workspace --all-targets --all-features --offline --locked --release -- -D warnings; fi
if [[ $failed == 0 ]]; then step tests cargo +nightly test --workspace --lib --bins --tests --offline --locked --profile gate; fi
if [[ $failed == 0 ]]; then step doctests cargo +nightly test --workspace --doc --offline --locked --profile gate; fi
if [[ $failed == 0 ]]; then step bench-examples cargo +nightly check --workspace --benches --examples --offline --locked --profile gate; fi
if [[ $failed == 0 ]]; then step lint-interchange-lib cargo clippy -p pn-interchange --lib --no-deps \
    --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-hash-bare cargo clippy -p pn-hash --all-targets --no-default-features --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-hash-backend cargo clippy -p pn-hash --all-targets --no-default-features --features blake3 --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-hash-adapter cargo clippy -p pn-hash --all-targets --no-default-features --features std-adapter --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step test-hash-options cargo test -p pn-hash --no-default-features --features blake3,std-adapter --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step lint-cbor-bare cargo clippy -p pn-cbor-serde --all-targets --no-default-features --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-cbor-alloc-bare cargo clippy -p pn-cbor-serde --all-targets --no-default-features --features alloc --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-cbor-value cargo clippy -p pn-cbor-serde --all-targets --no-default-features --features value --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-cddl-notation cargo clippy -p pn-cddl-serde --all-targets --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-cbor-serde cargo clippy -p pn-cbor-serde --all-targets --no-default-features --features serde --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-cbor-alloc cargo clippy -p pn-cbor-serde --all-targets --no-default-features --features serde,alloc --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-cbor-derive cargo clippy -p pn-cbor-serde --all-targets --no-default-features --features serde,derive --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step test-cbor-serde-only cargo test -p pn-cbor-serde --no-default-features --features serde --test profiles --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-cbor-profiles cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-cbor-account cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive,test-support --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-cbor-profiles-release cargo test -p pn-cbor-serde --no-default-features --features serde,alloc,value,derive --offline --locked --release
fi
if [[ $failed == 0 ]]; then step lint-document cargo clippy -p pn-document --all-targets --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-document-naming cargo clippy -p pn-document --all-targets --no-default-features --features naming --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-document-native cargo clippy -p pn-document --all-targets --no-default-features --features hash-protocol --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-document-hash-support cargo clippy -p pn-document --all-targets --no-default-features --features hash-protocol,test-support --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-document-blake3 cargo clippy -p pn-document --all-targets --no-default-features --features blake3,test-support --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-document-derive cargo clippy -p pn-document --all-targets --features derive --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step test-document-native cargo test -p pn-document --no-default-features --features hash-protocol --lib --test native --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-native-release cargo test -p pn-document --no-default-features --features hash-protocol --lib --test native --offline --locked --release
fi
if [[ $failed == 0 ]]; then step test-document-hash-supplier cargo test -p pn-document --no-default-features --features hash-protocol --test public_supplier --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-hash-support cargo test -p pn-document --no-default-features --features hash-protocol,test-support --lib --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-hash-support-release cargo test -p pn-document --no-default-features --features hash-protocol,test-support --lib --offline --locked --release
fi
if [[ $failed == 0 ]]; then step test-document-hash-blake3 cargo test -p pn-document --no-default-features --features blake3,test-support --lib --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-hash-blake3-release cargo test -p pn-document --no-default-features --features blake3,test-support --lib --offline --locked --release
fi
if [[ $failed == 0 ]]; then step test-document-native-doc cargo test -p pn-document --no-default-features --features hash-protocol --doc --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-naming cargo test -p pn-document --no-default-features --features naming --lib --test native --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-naming-doc cargo test -p pn-document --no-default-features --features naming --doc --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-declarations cargo test -p pn-document --features derive --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-document-declarations-release cargo test -p pn-document --features derive --test declarations --offline --locked --release
fi
if [[ $failed == 0 ]]; then step lint-envelope cargo clippy -p pn-envelope --all-targets --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step lint-envelope-declarations cargo clippy -p pn-envelope --all-targets --no-default-features --features derive --no-deps --offline --locked --profile gate -- -D warnings
fi
if [[ $failed == 0 ]]; then step test-envelope-declarations cargo test -p pn-envelope --no-default-features --features derive,naming --offline --locked --profile gate
fi
if [[ $failed == 0 ]]; then step test-envelope-declarations-release cargo test -p pn-envelope --no-default-features --features derive,naming --offline --locked --release --test declarations_release --test declarations
fi
if [[ $failed == 0 ]]; then step build-graphql-cbor cargo build --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features; fi
if [[ $failed == 0 ]]; then step lint-graphql-cbor cargo clippy --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --no-deps -- -D warnings; fi
if [[ $failed == 0 ]]; then step test-graphql-cbor cargo test --offline --locked --profile gate -p pn-graphql-cbor --no-default-features; fi
if [[ $failed == 0 ]]; then step doc-graphql-cbor cargo test --offline --locked --profile gate -p pn-graphql-cbor --no-default-features --doc; fi
if [[ $failed == 0 ]]; then step build-graphql-cbor-engine cargo build --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --features engine; fi
if [[ $failed == 0 ]]; then step lint-graphql-cbor-engine cargo clippy --offline --locked --profile gate -p pn-graphql-cbor --all-targets --no-default-features --features engine --no-deps -- -D warnings; fi
if [[ $failed == 0 ]]; then step test-graphql-cbor-engine cargo test --offline --locked --profile gate -p pn-graphql-cbor --no-default-features --features engine; fi
if [[ $failed == 0 ]]; then step doc-graphql-cbor-engine cargo test --offline --locked --profile gate -p pn-graphql-cbor --no-default-features --features engine --doc; fi
if [[ $failed == 0 ]]; then step test-graphql-cbor-reexport cargo test --offline --locked --manifest-path packages/graphql-cbor/tests/reexport-consumer/Cargo.toml; fi
if [[ $failed == 0 ]]; then step fmt-graphql-cbor-reexport cargo +nightly fmt --manifest-path packages/graphql-cbor/tests/reexport-consumer/Cargo.toml -- --check; fi
if [[ $failed == 0 ]]; then step lint-graphql-cbor-reexport cargo clippy --offline --locked --manifest-path packages/graphql-cbor/tests/reexport-consumer/Cargo.toml --all-targets --no-deps -- -D warnings; fi
if [[ $failed == 0 ]]; then step fuzz-bins cargo +nightly build --manifest-path packages/interchange/fuzz/Cargo.toml --bins --locked --offline; fi
gate_resource_sample /output/gate-quiet-after-start.raw "$root"
sleep 1
gate_resource_sample /output/gate-quiet-after-end.raw "$root"
gate_resource_sample /output/gate-resource-end.raw "$root"
times > /output/gate-cpu-end.raw
end=$(date -u +%s.%N)
wall=$(awk -v a="$start" -v b="$end" 'BEGIN {printf "%.6f", b-a}')
python3 -B ci/gate_resources.py /output "$wall"
printf 'GATE-END status=%s wall=%ss commit=%s\n' "$failed" "$wall" "$commit"
exit "$failed"
