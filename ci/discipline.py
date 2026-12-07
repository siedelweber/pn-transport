"""Check selected transport sources, local inputs and package discipline."""

import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parent.parent
PACKAGES = {"pn-cbor-serde", "pn-cddl-serde", "pn-document", "pn-document-derive", "pn-envelope", "pn-interchange", "pn-hash"}
COMMON_REV = "887b5d9d01ed853dc193c90a5214309453603b68"
REGEX_REV = "3f9fe69c2d6364087409caac7aacee6d56b17f92"
GIT_SOURCES = {
    "cli-common": ("https://github.com/siedelweber/pn-common", COMMON_REV),
    "pn-environment-context": ("https://github.com/siedelweber/pn-common", COMMON_REV),
    "pn-testkit": ("https://github.com/siedelweber/pn-common", COMMON_REV),
    "regexml": ("https://github.com/siedelweber/regexml", REGEX_REV),
}


def fail(message):
    raise ValueError(message)


def tracked():
    result = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True)
    return [ROOT / os.fsdecode(name) for name in result.stdout.split(b"\0") if name]


def shown(path):
    return path.relative_to(ROOT) if path.is_relative_to(ROOT) else path


def admitted_registry():
    document = (ROOT / "adr/002-dependency-admission.md").read_text()
    section = document.partition("**Table (Selected registry lock identities)** · `tab:extraction:registry-lock`")[2]
    if not section:
        fail("registry admission table absent")
    rows = {}
    for line in section.splitlines():
        if not line.startswith("|") or line.startswith("|Registry package|") or re.fullmatch(r"\|[-|]+\|", line):
            continue
        fields = line.strip("|").split("|")
        if len(fields) != 3 or not re.fullmatch(r"[0-9a-f]{64}", fields[2]):
            fail(f"malformed registry admission row: {line}")
        identity = (fields[0], fields[1])
        if identity in rows:
            fail(f"duplicate registry admission: {identity}")
        rows[identity] = fields[2]
    if not rows:
        fail("registry admission table empty")
    return rows


def registry_lock(packages, admitted):
    for package in packages:
        if not package.get("source", "").startswith("registry+"):
            continue
        identity = (package["name"], package["version"])
        if admitted.get(identity) != package.get("checksum"):
            fail(f"unadmitted registry package or checksum: {package['name']} {package['version']}")


def lock_inputs(paths, admitted):
    for lock_path in paths:
        lock = tomllib.loads(lock_path.read_text())
        for package in lock["package"]:
            source = package.get("source", "")
            if source and not source.startswith("registry+https://github.com/rust-lang/crates.io-index"):
                expected = GIT_SOURCES.get(package["name"])
                if expected is None or source != f"git+{expected[0]}?rev={expected[1]}#{expected[1]}":
                    fail(f"unreviewed lock source: {package['name']} {source}")
        registry_lock(lock["package"], admitted)


def manifest_inputs(paths, config_paths=None):
    for path in paths:
        if path.name != "Cargo.toml":
            continue
        data = tomllib.loads(path.read_text())
        if "patch" in data or "replace" in data:
            fail(f"Cargo source override in {shown(path)}")
        tables = [data.get("dependencies", {}), data.get("dev-dependencies", {}), data.get("build-dependencies", {})]
        tables.extend(table.get(kind, {}) for table in data.get("target", {}).values() for kind in ("dependencies", "dev-dependencies", "build-dependencies"))
        if path == ROOT / "Cargo.toml":
            tables.append(data.get("workspace", {}).get("dependencies", {}))
        for table in tables:
            for name, dependency in table.items():
                if not isinstance(dependency, dict):
                    continue
                if "git" in dependency:
                    if (dependency["git"], dependency.get("rev")) != GIT_SOURCES.get(name):
                        fail(f"unreviewed Cargo source for {name} in {shown(path)}")
                if "registry" in dependency:
                    fail(f"unreviewed Cargo source for {name} in {shown(path)}")
                if "path" in dependency and not (path.parent / dependency["path"]).resolve().is_relative_to(ROOT):
                    fail(f"external Cargo path for {name} in {shown(path)}")
    configs = config_paths if config_paths is not None else [ROOT / ".cargo/config.toml", ROOT / ".cargo/config", Path(os.environ["CARGO_HOME"]) / "config.toml", Path(os.environ["CARGO_HOME"]) / "config"]
    for config in configs:
        if not config.exists():
            continue
        value = tomllib.loads(config.read_text())
        if "patch" in value or "source" in value or "paths" in value or "registries" in value:
            fail(f"Cargo configuration override: {config}")
    lock_inputs((ROOT / "Cargo.lock", ROOT / "packages/interchange/fuzz/Cargo.lock"), admitted_registry())


def resolved_graph(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    if root != ROOT:
        fail("metadata workspace differs from checked checkout")
    packages = {package["id"]: package for package in metadata["packages"]}
    members = set(metadata["workspace_members"])
    if {packages[member]["name"] for member in members} != PACKAGES:
        fail("transport workspace members differ")
    for package in packages.values():
        source = package.get("source")
        if source is not None and not source.startswith("registry+https://github.com/rust-lang/crates.io-index"):
            expected = GIT_SOURCES.get(package["name"])
            if expected is None or source != f"git+{expected[0]}?rev={expected[1]}#{expected[1]}":
                fail(f"dependency source is not admitted: {package['name']} {source}")
        manifest = Path(package["manifest_path"]).resolve()
        if source is None and not manifest.is_relative_to(root):
            fail(f"external local package: {package['name']}")
        if source is None and package["name"] not in PACKAGES:
            fail(f"unexpected local package: {package['name']}")
    for node in metadata["resolve"]["nodes"]:
        if node["id"] not in packages:
            fail(f"unmapped resolved package: {node['id']}")
        for edge in node["deps"]:
            if edge["pkg"] not in packages:
                fail(f"unmapped resolved edge: {edge['pkg']}")
            if packages[node["id"]]["source"] is not None and edge["pkg"] in members:
                fail(f"reverse dependency from {packages[node['id']]['name']} to {packages[edge['pkg']]['name']}")


def rust_code(source):
    """Mask comments and literals while preserving byte offsets and newlines."""
    pattern = re.compile(r'//[^\n]*|/\*|(?:br|cr|r)(\#*)"|(?:b|c)?"|\'(?:\\.|[^\'\\\n])\'')
    chars = list(source)
    offset = 0
    while match := pattern.search(source, offset):
        start, end = match.span()
        token = match.group()
        if token == "/*":
            depth = 1
            while depth and end < len(source):
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif match.group(1) is not None:
            terminator = '"' + match.group(1)
            closing = source.find(terminator, end)
            end = len(source) if closing < 0 else closing + len(terminator)
        elif token.endswith('"'):
            while end < len(source):
                if source[end] == "\\":
                    end += 2
                elif source[end] == '"':
                    end += 1
                    break
                else:
                    end += 1
        for index in range(start, min(end, len(source))):
            if chars[index] != "\n":
                chars[index] = " "
        offset = end
    return "".join(chars)


def item_end(code, start):
    brackets = parentheses = 0
    for index in range(start, len(code)):
        token = code[index]
        brackets += (token == "[") - (token == "]")
        parentheses += (token == "(") - (token == ")")
        if brackets == parentheses == 0 and token == "{":
            depth = 1
            end = index + 1
            while depth and end < len(code):
                depth += (code[end] == "{") - (code[end] == "}")
                end += 1
            return end
    return len(code)


def redirected_streams(code):
    """Keep explicit child sinks while leaving parent-stream access visible."""
    for match in reversed(list(re.finditer(r"\.(stdout|stderr)\s*\(", code))):
        depth = 1
        end = match.end()
        while end < len(code) and depth:
            depth += (code[end] == "(") - (code[end] == ")")
            end += 1
        argument = code[match.end():end - 1].strip()
        pipe = r"(?:std\s*::\s*process\s*::\s*)?Stdio\s*::\s*(?:piped|null)\s*\(\s*\)"
        file = r"(?:std\s*::\s*fs\s*::\s*)?File\s*::\s*(?:create|open)\s*\(.*\)\s*(?:\.\s*unwrap\s*\(\s*\)|\?)"
        if depth == 0 and re.fullmatch(pipe + "|" + file, argument, re.S):
            start, stop = match.span(1)
            code = code[:start] + " " * (stop - start) + code[stop:]
    return code


def printing_findings(path, source):
    code = redirected_streams(rust_code(source))
    pattern = r"\b(?:print|println|eprint|eprintln|dbg)\s*!|\b(?:exit|stdout|stderr|inherit)\s*(?:\(|\bas\b)|\b(?:process|io)\s*::\s*(?:exit|stdout|stderr)\b"
    imports = re.finditer(r"\buse\s+[^;]+;", code)
    bad_import = any(re.search(r"\b(?:exit|stdout|stderr|print|println|eprint|eprintln|dbg)\b|\b(?:process|io)\s*::\s*\*", item.group()) for item in imports)
    bad_call = any(not (match.group().startswith("exit") and re.search(r"\bfn\s+$", code[:match.start()])) for match in re.finditer(pattern, code))
    if bad_import or bad_call:
        fail(f"uncontrolled printing, stream handle or exit: {path}")


def source_inputs(paths):
    forbidden = ("<" + "char" + ">").encode()
    for path in paths:
        if forbidden in path.read_bytes():
            fail(f"prohibited token: {shown(path)}")
        if path.suffix not in {".rs", ".py", ".sh"}:
            continue
        source = path.read_text()
        relative = shown(path)
        if path.suffix == ".rs":
            code = rust_code(source)
            printing_findings(relative, source)
            for match in re.finditer(r"\b(?:include|include_str|include_bytes)\s*!\s*\(\s*\"([^\"]+)\"", source):
                literal = match.group(1)
                if not (path.parent / literal).resolve().is_relative_to(ROOT):
                    fail(f"external compile-time input: {relative}:{source[:match.start()].count(chr(10))+1}")
            for match in re.finditer(r"#\s*\[\s*(?:allow|expect)\s*\([^]]+\)\s*\]", source):
                before = source[:match.start()].rstrip().splitlines()
                if not before or not re.fullmatch(r"\s*// Justified: .+\.\s*", before[-1]):
                    fail(f"unjustified suppression: {relative}:{source[:match.start()].count(chr(10))+1}")
            if re.search(r"\b(?:peer-network-rs|pn-transport)\b", code):
                fail(f"consumer input in Rust code: {relative}")


def main():
    if sys.argv[1:] == ["--controls"]:
        return negative_controls()
    try:
        paths = tracked()
        metadata = json.loads(Path(os.environ["PN_TRANSPORT_METADATA"]).read_text())
        manifest_inputs(paths)
        resolved_graph(metadata)
        source_inputs(paths)
    except (OSError, ValueError, KeyError, IndexError, subprocess.CalledProcessError) as error:
        print(f"DISCIPLINE-REFUSAL {error}", file=sys.stderr)
        return 2
    print("DISCIPLINE selected transport sources, inputs and suppressions accepted")
    return 0


def negative_controls():
    probe = Path("/output/discipline-probes")
    probe.mkdir(parents=True, exist_ok=True)
    manifest = probe / "Cargo.toml"
    config = probe / "config.toml"
    cases = {
        "consumer-git": ("manifest", '[dependencies]\nreverse = { package = "pn", git = "https://github.com/siedelweber/peer-network-rs" }\n', "Cargo source"),
        "consumer-git-ssh": ("manifest", '[dependencies]\nregexml = { git = "ssh://git@github.com/siedelweber/regexml", rev = "3f9fe69c2d6364087409caac7aacee6d56b17f92" }\n', "unreviewed Cargo source"),
        "reverse-target-only": ("manifest", '[target.\'cfg(unix)\'.dependencies]\nreverse = { package = "pn-envelope", git = "https://github.com/siedelweber/pn-transport" }\n', "Cargo source"),
        "reverse-target-dev": ("manifest", '[target.\'cfg(unix)\'.dev-dependencies]\nreverse = { package = "pn-envelope", git = "https://github.com/siedelweber/pn-transport" }\n', "Cargo source"),
        "reverse-target-build": ("manifest", '[target.\'cfg(unix)\'.build-dependencies]\nreverse = { package = "pn-envelope", git = "https://github.com/siedelweber/pn-transport" }\n', "Cargo source"),
        "regexml-other-revision": ("manifest", '[dependencies]\nregexml = { git = "https://github.com/siedelweber/regexml", rev = "0000000000000000000000000000000000000000" }\n', "unreviewed Cargo source"),
        "external-path": ("manifest", '[dependencies]\nforeign = { path = "/var/home/consumer" }\n', "external Cargo path"),
        "patch-override": ("manifest", '[patch.crates-io]\nserde = { path = "/var/home/consumer" }\n', "Cargo source override"),
        "replace-override": ("manifest", '[replace]\n"serde:1.0.0" = { path = "/var/home/consumer" }\n', "Cargo source override"),
        "source-replacement": ("config", '[source.crates-io]\nreplace-with = "foreign"\n', "configuration override"),
        "paths-override": ("config", 'paths = ["/var/home/consumer"]\n', "configuration override"),
        "static-consumer-read": ("rust", 'const CONTENT: &str = include_str!("/var/home/consumer/Cargo.toml");\n', "external compile-time input"),
        "uncontrolled-output": ("rust", 'fn report() { println!("outside emitter"); }\n', "uncontrolled printing"),
    }
    failures = []
    try:
        for name, (kind, content, expected) in cases.items():
            target = manifest if kind == "manifest" else config if kind == "config" else probe / "probe.rs"
            target.write_text(content)
            try:
                if kind == "manifest":
                    manifest_inputs([target])
                elif kind == "config":
                    manifest_inputs([], [target])
                else:
                    source_inputs([target])
            except ValueError as error:
                if expected not in str(error):
                    failures.append(f"{name}: wrong refusal: {error}")
                else:
                    print(f"PROBE={name} REFUSED={error}")
            else:
                failures.append(f"{name}: accepted")
            target.unlink()
        symlink = probe / "escape"
        symlink.symlink_to("/cargo")
        manifest.write_text('[dependencies]\nforeign = { path = "escape" }\n')
        try:
            manifest_inputs([manifest])
        except ValueError as error:
            if "external Cargo path" in str(error):
                print(f"PROBE=symlink-path REFUSED={error}")
            else:
                failures.append(f"symlink-path: wrong refusal: {error}")
        else:
            failures.append("symlink-path: accepted")
        registry = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
        admitted = admitted_registry()
        try:
            registry_lock(registry, admitted)
            print("PROBE=registry-admitted ACCEPTED=selected lock and checksums")
        except ValueError as error:
            failures.append(f"registry-admitted: wrong refusal: {error}")
        unreviewed = [{"name": "unreviewed-consumer", "version": "0.1.0", "source": "registry+https://github.com/rust-lang/crates.io-index", "checksum": "0" * 64}]
        try:
            registry_lock([*registry, *unreviewed], admitted)
        except ValueError as error:
            if "unadmitted registry package or checksum" in str(error):
                print(f"PROBE=registry-unadmitted REFUSED={error}")
            else:
                failures.append(f"registry-unadmitted: wrong refusal: {error}")
        else:
            failures.append("registry-unadmitted: accepted")
        fuzz_lock = ROOT / "packages/interchange/fuzz/Cargo.lock"
        try:
            lock_inputs((fuzz_lock,), admitted)
            print("PROBE=fuzz-lock-admitted ACCEPTED=selected sources and checksums")
        except ValueError as error:
            failures.append(f"fuzz-lock-admitted: wrong refusal: {error}")
        fuzz_probe = probe / "fuzz-Cargo.lock"
        fuzz_probe.write_text(fuzz_lock.read_text().replace(REGEX_REV, "0" * 40, 1))
        try:
            lock_inputs((fuzz_probe,), admitted)
        except ValueError as error:
            if "unreviewed lock source: regexml" in str(error):
                print(f"PROBE=fuzz-lock-source REFUSED={error}")
            else:
                failures.append(f"fuzz-lock-source: wrong refusal: {error}")
        else:
            failures.append("fuzz-lock-source: accepted")
        fuzz_probe.write_text(fuzz_lock.read_text().replace("c3d036a3c4ab069c7b410a2ce876bd74808d2d0888a82667669f8e783a898bf1", "0" * 64, 1))
        try:
            lock_inputs((fuzz_probe,), admitted)
        except ValueError as error:
            if "unadmitted registry package or checksum: arbitrary 1.4.2" in str(error):
                print(f"PROBE=fuzz-lock-checksum REFUSED={error}")
            else:
                failures.append(f"fuzz-lock-checksum: wrong refusal: {error}")
        else:
            failures.append("fuzz-lock-checksum: accepted")
        local = [
            {"id": name, "name": name, "source": None, "manifest_path": str(ROOT / "packages" / directory / "Cargo.toml")}
            for name, directory in (("pn-cbor-serde", "cbor-serde"), ("pn-cddl-serde", "cddl-serde"), ("pn-document", "document"), ("pn-document-derive", "document-derive"), ("pn-envelope", "envelope"), ("pn-interchange", "interchange"), ("pn-hash", "hash"))
        ]
        registry_source = "registry+https://github.com/rust-lang/crates.io-index"
        consumer = {"id": "third-party", "name": "unrelated-consumer", "source": registry_source, "manifest_path": "/cargo/registry/unrelated-consumer/Cargo.toml"}
        relay = {"id": "relay", "name": "relay", "source": registry_source, "manifest_path": "/cargo/registry/relay/Cargo.toml"}
        for name, chain, kind in (
            ("other-consumer-direct", False, "normal"),
            ("other-consumer-transitive", True, "normal"),
            ("other-consumer-development", False, "dev"),
            ("other-consumer-build", False, "build"),
        ):
            next_id = "relay" if chain else "pn-envelope"
            nodes = [{"id": package["id"], "deps": []} for package in local]
            nodes.append({"id": consumer["id"], "deps": [{"pkg": next_id, "dep_kinds": [{"kind": kind, "target": None}]}]})
            packages = local + [consumer]
            if chain:
                packages.append(relay)
                nodes.append({"id": relay["id"], "deps": [{"pkg": "pn-envelope", "dep_kinds": [{"kind": "normal", "target": None}]}]})
            synthetic = {"workspace_root": str(ROOT), "workspace_members": [package["id"] for package in local], "packages": packages, "resolve": {"nodes": nodes}}
            try:
                resolved_graph(synthetic)
            except ValueError as error:
                if "reverse dependency" in str(error):
                    print(f"PROBE={name} REFUSED={error}")
                else:
                    failures.append(f"{name}: wrong refusal: {error}")
            else:
                failures.append(f"{name}: accepted")
    finally:
        shutil.rmtree(probe, ignore_errors=True)
    for finding in failures:
        print(f"PROBE-FAILURE {finding}", file=sys.stderr)
    return bool(failures)


if __name__ == "__main__":
    sys.exit(main())
