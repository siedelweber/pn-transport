"""Check selected transport sources, local inputs and package discipline."""

import json
import copy
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parent.parent
PACKAGES = {"pn-adapters", "pn-cbor-serde", "pn-cddl-serde", "pn-document", "pn-document-derive", "pn-envelope", "pn-interchange", "pn-hash", "pn-graphql-cbor", "pn-operation-account", "pn-sdl-serde", "pn-transport-test-data", "pn-transport-test-fixtures"}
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
    lock_inputs((ROOT / "Cargo.lock", ROOT / "packages/interchange/fuzz/Cargo.lock", ROOT / "packages/graphql-cbor/tests/reexport-consumer/Cargo.lock"), admitted_registry())


def graphql_codec(metadata):
    packages = {package["id"]: package["name"] for package in metadata["packages"]}
    for node in metadata["resolve"]["nodes"]:
        name = packages[node["id"]]
        if name == "serde_cbor":
            fail("graphql-codec: independent serde CBOR codec resolved")
        if name in ("async-graphql", "async-graphql-derive"):
            fail(f"graphql-codec: upstream engine crate resolved: {name}")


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


def xchg_package(metadata, name):
    matches = [package for package in metadata.get("packages", []) if package.get("name") == name and package.get("source") is None]
    if len(matches) != 1:
        fail(f"xchg-layout: expected one local {name} package")
    return matches[0]


def xchg_layout(root, facade, metadata, root_path):
    workspace = root.get("workspace", {})
    if workspace.get("package", {}).get("edition") != "2024":
        fail("xchg-layout: workspace edition")
    package = facade.get("package", {})
    if package.get("name") != "pn-interchange" or package.get("edition") != {"workspace": True}:
        fail("xchg-layout: package identity or inherited edition")
    if "rust-version" in package or package.get("default-run") is not None:
        fail("xchg-layout: rust floor or default run")
    if "bin" in facade or "example" in facade:
        fail("xchg-layout: bin or example target")
    library = facade.get("lib", {})
    if not isinstance(library, dict) or set(library) - {"name", "path", "crate-type"}:
        fail("xchg-layout: library declaration")
    if library.get("name", "pn_interchange") != "pn_interchange" or library.get("path", "src/lib.rs") != "src/lib.rs" or library.get("crate-type", ["lib"]) != ["lib"]:
        fail("xchg-layout: library identity or kind")
    if package.get("build") not in (None, False) or facade.get("features", {}) != {}:
        fail("xchg-layout: custom build or feature map")
    current = xchg_package(metadata, "pn-interchange")
    if current.get("manifest_path") != str(root_path / "packages/interchange/Cargo.toml") or current.get("edition") != "2024" or current.get("rust_version") is not None:
        fail("xchg-layout: metadata identity, edition or rust floor")
    targets = current.get("targets", [])
    libraries = [target for target in targets if target.get("kind") == ["lib"]]
    if len(libraries) != 1 or any(target.get("kind") not in (["lib"], ["test"], ["bench"]) for target in targets):
        fail("xchg-layout: metadata bin or library target")
    lib = libraries[0]
    if lib.get("name") != "pn_interchange" or lib.get("crate_types") != ["lib"] or lib.get("src_path") != str(root_path / "packages/interchange/src/lib.rs"):
        fail("xchg-layout: metadata library identity or kind")
    if current.get("features") != {}:
        fail("xchg-layout: metadata feature map")
    derive = xchg_package(metadata, "pn-document-derive")
    derive_targets = derive.get("targets", [])
    proc_macros = [target for target in derive_targets if target.get("kind") == ["proc-macro"]]
    if len(proc_macros) != 1 or proc_macros[0].get("crate_types") != ["proc-macro"] or any(target.get("kind") not in (["proc-macro"], ["test"], ["bench"]) for target in derive_targets):
        fail("xchg-layout: derive proc-macro target")


XCHG_FACADE_EDGES = {
    "dependencies": {"pn-cbor-serde": (["value"], False), "pn-document": ([], True), "pn-envelope": ([], True), "tracing": ([], True), "thiserror": ([], True)},
    "dev-dependencies": {"pn-cbor-serde": (["value", "test-support"], False), "pn-testkit": ([], True), "proptest": ([], True), "serde_json": ([], True), "criterion": ([], False)},
}
XCHG_MEMBER_DIRS = {"cbor-serde", "cddl-serde", "document", "document-derive", "envelope", "interchange", "hash"}
XCHG_REFUSED = {"half", "indexmap", "hashbrown", "hex"}


def xchg_dependency_tables(manifest):
    yield from (manifest.get(kind, {}) for kind in ("dependencies", "dev-dependencies", "build-dependencies"))
    for target in manifest.get("target", {}).values():
        yield from (target.get(kind, {}) for kind in ("dependencies", "dev-dependencies", "build-dependencies"))


def xchg_dependencies(root, manifests, metadata, root_path):
    workspace = root.get("workspace", {}).get("dependencies", {})
    facade = manifests["interchange"]
    if facade.get("build-dependencies", {}) or facade.get("target", {}):
        fail("xchg-dependencies: build or target-qualified edge")
    current = xchg_package(metadata, "pn-interchange")
    expected_metadata = []
    for kind, expected in XCHG_FACADE_EDGES.items():
        declared = facade.get(kind, {})
        if not isinstance(declared, dict) or set(declared) != set(expected):
            fail(f"xchg-dependencies: {kind} edge set")
        for name, (features, defaults) in expected.items():
            value = declared[name]
            inherited = workspace.get(name)
            if not isinstance(value, dict) or value.get("workspace") is not True or set(value) - {"workspace", "features", "default-features"} or inherited is None:
                fail(f"xchg-dependencies: {name} inheritance, alias or unrecognised field")
            if not isinstance(inherited, (dict, str)) or (isinstance(inherited, dict) and inherited.get("package", name) != name):
                fail(f"xchg-dependencies: {name} workspace identity")
            effective = value.get("default-features", inherited.get("default-features", True) if isinstance(inherited, dict) else True)
            if effective is not defaults or sorted(value.get("features", [])) != sorted(features):
                fail(f"xchg-dependencies: {name} features or defaults")
            if name in {"pn-cbor-serde", "pn-document", "pn-envelope"}:
                wanted = {"pn-cbor-serde": "packages/cbor-serde", "pn-document": "packages/document", "pn-envelope": "packages/envelope"}[name]
                if not isinstance(inherited, dict) or inherited.get("path") != wanted:
                    fail(f"xchg-dependencies: {name} local source")
            elif name == "pn-testkit":
                if not isinstance(inherited, dict) or inherited.get("git") != "https://github.com/siedelweber/pn-common" or inherited.get("rev") != COMMON_REV:
                    fail("xchg-dependencies: pn-testkit source")
            elif not (isinstance(inherited, str) or "version" in inherited):
                fail(f"xchg-dependencies: {name} registry source")
            inherited_features = inherited.get("features", []) if isinstance(inherited, dict) else []
            expected_metadata.append((name, None if kind == "dependencies" else "dev", sorted(set(features) | set(inherited_features)), defaults))
    actual = current.get("dependencies", [])
    if len(actual) != len(expected_metadata):
        fail("xchg-dependencies: metadata edge count")
    for name, kind, features, defaults in expected_metadata:
        matching = [edge for edge in actual if edge.get("name") == name and edge.get("kind") == kind]
        if len(matching) != 1:
            fail(f"xchg-dependencies: {name} metadata identity or kind")
        edge = matching[0]
        if edge.get("rename") is not None or edge.get("target") is not None or edge.get("optional") is not False or edge.get("uses_default_features") is not defaults or sorted(edge.get("features", [])) != features:
            fail(f"xchg-dependencies: {name} metadata alias, target or features")
        if name in {"pn-cbor-serde", "pn-document", "pn-envelope"}:
            directory = {"pn-cbor-serde": "cbor-serde", "pn-document": "document", "pn-envelope": "envelope"}[name]
            if edge.get("source") is not None or edge.get("path") != str(root_path / "packages" / directory):
                fail(f"xchg-dependencies: {name} metadata local source")
        elif name == "pn-testkit":
            if not str(edge.get("source", "")).startswith(f"git+https://github.com/siedelweber/pn-common?rev={COMMON_REV}"):
                fail("xchg-dependencies: pn-testkit metadata source")
        elif not str(edge.get("source", "")).startswith("registry+"):
            fail(f"xchg-dependencies: {name} metadata registry source")
    for directory in XCHG_MEMBER_DIRS:
        manifest = manifests[directory]
        for table in xchg_dependency_tables(manifest):
            if not isinstance(table, dict):
                fail("xchg-dependencies: member dependency table")
            for key, value in table.items():
                identity = value.get("package", key) if isinstance(value, dict) else key
                if isinstance(value, dict) and value.get("workspace") is True:
                    inherited = workspace.get(key)
                    if isinstance(inherited, dict):
                        identity = inherited.get("package", identity)
                if identity in XCHG_REFUSED:
                    fail(f"xchg-dependencies: refused member edge {identity}")


XCHG_VALUE_DECLARATION = "#[derive(Eq)] pub enum Value { Unsigned(u64), Negative(Negative), Bytes(Bytes), Text(Text), Array(Array), Map(Map), Tag(Tag), Bool(bool), Null, Simple(Simple), Float(Float), }"


def xchg_value(source):
    code = rust_code(source)
    matches = [match for match in re.finditer(r"\bpub\s+enum\s+Value\b", code) if code[:match.start()].count("{") == code[:match.start()].count("}")]
    if len(matches) != 1:
        fail("xchg-value: one top-level public Value enum required")
    start = max(code.rfind(";", 0, matches[0].start()), code.rfind("}", 0, matches[0].start())) + 1
    declaration = code[start:item_end(code, matches[0].start())]
    if re.sub(r"\s+", "", declaration) != re.sub(r"\s+", "", XCHG_VALUE_DECLARATION):
        fail("xchg-value: exhaustive Value attributes, variants or payloads")


def xchg_std(facade, sources):
    if facade.get("features", {}) != {}:
        fail("xchg-std: nonempty facade feature map")
    for path, source in sources.items():
        code = rust_code(source)
        if re.search(r"\bno_(?:std|core)\b", code):
            fail(f"xchg-std: conditional or direct no_std in {path}")
        for match in re.finditer(r"\bextern\s+crate\s+(?:std|alloc|core)\b", code):
            prefix = code[max(code.rfind(";", 0, match.start()), code.rfind("}", 0, match.start())) + 1:match.start()]
            if re.search(r"#\s*\[\s*cfg(?:_attr)?\b", prefix):
                fail(f"xchg-std: conditional extern crate in {path}")


def xchg_inputs(base):
    root = tomllib.loads((base / "Cargo.toml").read_text())
    manifests = {name: tomllib.loads((base / "packages" / name / "Cargo.toml").read_text()) for name in XCHG_MEMBER_DIRS}
    value = (base / "packages/cbor-serde/src/value.rs").read_text()
    sources = {str(path.relative_to(base)): path.read_text() for path in (base / "packages/interchange/src").rglob("*.rs")}
    return root, manifests, value, sources


def xchg_checks(root, manifests, value, sources, metadata, root_path, announce=True):
    xchg_layout(root, manifests["interchange"], metadata, root_path)
    if announce:
        print("XCHG-ACCEPT xchg-layout")
    xchg_dependencies(root, manifests, metadata, root_path)
    if announce:
        print("XCHG-ACCEPT xchg-dependencies")
    xchg_value(value)
    if announce:
        print("XCHG-ACCEPT xchg-value")
    xchg_std(manifests["interchange"], sources)
    if announce:
        print("XCHG-ACCEPT xchg-std")


def main():
    if sys.argv[1:] == ["--controls"]:
        return negative_controls()
    try:
        paths = tracked()
        metadata = json.loads(Path(os.environ["PN_TRANSPORT_METADATA"]).read_text())
        manifest_inputs(paths)
        resolved_graph(metadata)
        graphql_codec(json.loads(Path("/output/graphql-off-resolution.json").read_text()))
        source_inputs(paths)
        xchg_checks(*xchg_inputs(ROOT), metadata, ROOT)
    except (OSError, ValueError, KeyError, IndexError, AttributeError, TypeError, subprocess.CalledProcessError) as error:
        print(f"DISCIPLINE-REFUSAL {error}", file=sys.stderr)
        return 2
    print("DISCIPLINE selected transport sources, inputs and suppressions accepted")
    return 0


def xchg_control_cases(probe, failures):
    metadata = json.loads(Path(os.environ["PN_TRANSPORT_METADATA"]).read_text())
    cases = (
        ("xchg-layout-name", "layout"),
        ("xchg-layout-bin-toml", "layout"),
        ("xchg-layout-bin-metadata", "layout"),
        ("xchg-layout-floor-toml", "layout"),
        ("xchg-layout-floor-metadata", "layout"),
        ("xchg-layout-edition", "layout"),
        ("xchg-dependency-extra", "dependencies"),
        ("xchg-dependency-optional", "dependencies"),
        ("xchg-dependency-alias", "dependencies"),
        ("xchg-dependency-package-field", "dependencies"),
        ("xchg-dependency-metadata-optional", "dependencies"),
        ("xchg-dependency-dev", "dependencies"),
        ("xchg-dependency-member", "dependencies"),
        ("xchg-dependency-features", "dependencies"),
        ("xchg-dependency-defaults", "dependencies"),
        ("xchg-value-open-before", "value"),
        ("xchg-value-open-after", "value"),
        ("xchg-value-above-doc", "value"),
        ("xchg-value-variant-add", "value"),
        ("xchg-value-variant-delete", "value"),
        ("xchg-value-variant-payload", "value"),
        ("xchg-value-conditional-enum", "value"),
        ("xchg-value-conditional-variant", "value"),
        ("xchg-std-feature", "std"),
        ("xchg-std-source-direct", "std"),
        ("xchg-std-source-conditional", "std"),
        ("xchg-std-source-bracketed", "std"),
        ("xchg-std-extern", "std"),
    )

    def replace_one(path, old, new):
        source = path.read_text()
        if source.count(old) != 1:
            fail(f"xchg-control fixture mismatch: {path.name}: {old}")
        path.write_text(source.replace(old, new, 1))

    def fixture(name):
        base = probe / name
        base.mkdir()
        shutil.copyfile(ROOT / "Cargo.toml", base / "Cargo.toml")
        for directory in XCHG_MEMBER_DIRS:
            target = base / "packages" / directory
            target.mkdir(parents=True)
            shutil.copyfile(ROOT / "packages" / directory / "Cargo.toml", target / "Cargo.toml")
        value = base / "packages/cbor-serde/src/value.rs"
        value.parent.mkdir()
        shutil.copyfile(ROOT / "packages/cbor-serde/src/value.rs", value)
        source_dir = base / "packages/interchange/src"
        shutil.copytree(ROOT / "packages/interchange/src", source_dir)
        return base

    def run(base, selected, resolved, expected=None):
        inputs = xchg_inputs(base)
        if selected == "all":
            action = lambda: xchg_checks(*inputs, resolved, ROOT, announce=False)
        elif selected == "layout":
            action = lambda: xchg_layout(inputs[0], inputs[1]["interchange"], resolved, ROOT)
        elif selected == "dependencies":
            action = lambda: xchg_dependencies(inputs[0], inputs[1], resolved, ROOT)
        elif selected == "value":
            action = lambda: xchg_value(inputs[2])
        else:
            action = lambda: xchg_std(inputs[1]["interchange"], inputs[3])
        try:
            action()
        except (ValueError, AttributeError, TypeError) as error:
            if expected is None or not str(error).startswith(f"xchg-{expected}:"):
                failures.append(f"{base.name}: wrong refusal: {error}")
            else:
                print(f"PROBE={base.name} REFUSED={error}")
        else:
            if expected is None:
                print(f"PROBE={base.name} ACCEPTED=all interchange predicates")
            else:
                failures.append(f"{base.name}: accepted")

    for name in ("xchg-positive-baseline", "xchg-positive-comments", "xchg-positive-whitespace", "xchg-positive-inline", "xchg-positive-extern"):
        base = fixture(name)
        if name == "xchg-positive-comments":
            with (base / "packages/interchange/src/lib.rs").open("a") as output:
                output.write("\n// no_std extern crate alloc are harmless comments.\n")
        elif name == "xchg-positive-whitespace":
            replace_one(base / "packages/cbor-serde/src/value.rs", "    Null,", "      Null ,")
        elif name == "xchg-positive-inline":
            replace_one(base / "packages/interchange/Cargo.toml", "pn-document.workspace = true", "pn-document = { workspace = true }")
        elif name == "xchg-positive-extern":
            with (base / "packages/interchange/src/lib.rs").open("a") as output:
                output.write("\nextern crate alloc;\n")
        run(base, "all", copy.deepcopy(metadata))

    for name, selected in cases:
        base = fixture(name)
        resolved = copy.deepcopy(metadata)
        facade = base / "packages/interchange/Cargo.toml"
        value = base / "packages/cbor-serde/src/value.rs"
        library = base / "packages/interchange/src/lib.rs"
        package = xchg_package(resolved, "pn-interchange")
        if name == "xchg-layout-name":
            with facade.open("a") as output:
                output.write('\n[lib]\nname = "other"\n')
        elif name == "xchg-layout-bin-toml":
            with facade.open("a") as output:
                output.write('\n[[bin]]\nname = "other"\npath = "src/main.rs"\n')
        elif name == "xchg-layout-bin-metadata":
            package["targets"].append({"kind": ["bin"], "crate_types": ["bin"], "name": "other"})
        elif name == "xchg-layout-floor-toml":
            replace_one(facade, 'name    = "pn-interchange"', 'name    = "pn-interchange"\nrust-version = "1.90"')
        elif name == "xchg-layout-floor-metadata":
            package["rust_version"] = "1.90"
        elif name == "xchg-layout-edition":
            replace_one(facade, "edition.workspace = true", 'edition = "2024"')
        elif name == "xchg-dependency-extra":
            replace_one(facade, "[dev-dependencies]", "half = { workspace = true }\n\n[dev-dependencies]")
            with (base / "Cargo.toml").open("a") as output:
                output.write('\n[workspace.dependencies.half]\nversion = "2"\n')
        elif name == "xchg-dependency-optional":
            replace_one(facade, "pn-document.workspace = true", "pn-document = { workspace = true, optional = true }")
        elif name == "xchg-dependency-alias":
            replace_one(facade, "pn-document.workspace = true", 'renamed-document = { workspace = true, package = "pn-document" }')
        elif name == "xchg-dependency-package-field":
            replace_one(facade, "pn-document.workspace = true", 'pn-document = { workspace = true, package = "pn-document" }')
        elif name == "xchg-dependency-metadata-optional":
            next(edge for edge in package["dependencies"] if edge["name"] == "pn-document" and edge["kind"] is None)["optional"] = True
        elif name == "xchg-dependency-dev":
            replace_one(facade, "[[bench]]\nname = \"foundation\"", 'hex = "0.4"\n\n[[bench]]\nname = "foundation"')
        elif name == "xchg-dependency-member":
            with (base / "packages/cbor-serde/Cargo.toml").open("a") as output:
                output.write('\n[target.\'cfg(unix)\'.build-dependencies]\nhalf = "2"\n')
        elif name == "xchg-dependency-features":
            replace_one(facade, 'features = ["value"]', 'features = ["value", "serde"]')
        elif name == "xchg-dependency-defaults":
            replace_one(facade, "criterion.workspace = true", "criterion = { workspace = true, default-features = true }")
        elif name == "xchg-value-open-before":
            replace_one(value, "#[derive(Eq)]\npub enum Value", "#[non_exhaustive]\n#[derive(Eq)]\npub enum Value")
        elif name == "xchg-value-open-after":
            replace_one(value, "#[derive(Eq)]\npub enum Value", "#[derive(Eq)]\n#[non_exhaustive]\npub enum Value")
        elif name == "xchg-value-above-doc":
            replace_one(value, "/// A structure of the data language.", "#[non_exhaustive]\n/// A structure of the data language.")
        elif name == "xchg-value-variant-add":
            replace_one(value, "    Null,", "    Null,\n    Extra,")
        elif name == "xchg-value-variant-delete":
            replace_one(value, "    Null,", "")
        elif name == "xchg-value-variant-payload":
            replace_one(value, "    Unsigned(u64),", "    Unsigned(u32),")
        elif name == "xchg-value-conditional-enum":
            replace_one(value, "#[derive(Eq)]\npub enum Value", '#[cfg_attr(any(), non_exhaustive)]\n#[derive(Eq)]\npub enum Value')
        elif name == "xchg-value-conditional-variant":
            replace_one(value, "    Null,", "    #[cfg(any())]\n    Null,")
        elif name == "xchg-std-feature":
            with facade.open("a") as output:
                output.write('\n[features]\nno-std = []\n')
        elif name == "xchg-std-source-direct":
            library.write_text("#![no_std]\n" + library.read_text())
        elif name == "xchg-std-source-conditional":
            library.write_text('#![cfg_attr(feature = "portable", no_std)]\n' + library.read_text())
        elif name == "xchg-std-source-bracketed":
            library.write_text('#![cfg_attr(feature = "portable", doc = concat!["x"], no_std)]\n' + library.read_text())
        elif name == "xchg-std-extern":
            with library.open("a") as output:
                output.write("\n#[cfg(any())]\nextern crate alloc;\n")
        run(base, selected, resolved, selected)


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
        selected = json.loads(Path("/output/graphql-off-resolution.json").read_text())
        try:
            graphql_codec(selected)
            print("PROBE=graphql-codec-admitted ACCEPTED=no independent CBOR codec")
        except ValueError as error:
            failures.append(f"graphql-codec-admitted: wrong refusal: {error}")
        for crate in ("async-graphql", "async-graphql-derive"):
            mutated = copy.deepcopy(selected)
            probe_id = f"{crate}-probe"
            mutated["packages"].append({"id": probe_id, "name": crate})
            mutated["resolve"]["nodes"].append({"id": probe_id, "features": []})
            try:
                graphql_codec(mutated)
            except ValueError as error:
                if f"graphql-codec: upstream engine crate resolved: {crate}" in str(error):
                    print(f"PROBE=graphql-codec-{crate} REFUSED={error}")
                else:
                    failures.append(f"graphql-codec-{crate}: wrong refusal: {error}")
            else:
                failures.append(f"graphql-codec-{crate}: accepted")
        mutated = copy.deepcopy(selected)
        mutated["packages"].append({"id": "serde-cbor-probe", "name": "serde_cbor"})
        mutated["resolve"]["nodes"].append({"id": "serde-cbor-probe", "features": []})
        try:
            graphql_codec(mutated)
        except ValueError as error:
            if "graphql-codec: independent serde CBOR codec resolved" in str(error):
                print(f"PROBE=graphql-codec-crate REFUSED={error}")
            else:
                failures.append(f"graphql-codec-crate: wrong refusal: {error}")
        else:
            failures.append("graphql-codec-crate: accepted")
        local = [
            {"id": name, "name": name, "source": None, "manifest_path": str(ROOT / directory / "Cargo.toml")}
            for name, directory in (("pn-adapters", "packages/adapters"), ("pn-cbor-serde", "packages/cbor-serde"), ("pn-cddl-serde", "packages/cddl-serde"), ("pn-document", "packages/document"), ("pn-document-derive", "packages/document-derive"), ("pn-envelope", "packages/envelope"), ("pn-interchange", "packages/interchange"), ("pn-hash", "packages/hash"), ("pn-graphql-cbor", "packages/graphql-cbor"), ("pn-operation-account", "packages/operation-account"), ("pn-sdl-serde", "packages/sdl-serde"), ("pn-transport-test-data", "packages/transport-test-data"), ("pn-transport-test-fixtures", "testing/fixtures"))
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
        xchg_control_cases(probe, failures)
    finally:
        shutil.rmtree(probe, ignore_errors=True)
    for finding in failures:
        print(f"PROBE-FAILURE {finding}", file=sys.stderr)
    return bool(failures)


if __name__ == "__main__":
    sys.exit(main())
