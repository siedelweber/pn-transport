"""Check transport feature declarations and development-only support edges."""

import copy
import json
from pathlib import Path
import sys


FEATURE_CLASSES = {
    "pn-cbor-serde": {"default": "production", "alloc": "production", "serde": "production", "derive": "production", "value": "production", "test-support": "development-only"},
    "pn-cddl-serde": {},
    "pn-document": {"default": "production", "derive": "production", "hash-protocol": "production", "naming": "production", "blake3": "production", "test-support": "development-only"},
    "pn-document-derive": {"default": "production"},
    "pn-envelope": {"default": "production", "derive": "production", "naming": "production"},
    "pn-interchange": {},
    "pn-hash": {"default": "production", "blake3": "production", "std-adapter": "production"},
    "pn-graphql-cbor": {"default": "production"},
    "pn-adapters": {"default": "production"},
    "pn-operation-account": {"default": "production"},
    "pn-sdl-serde": {"default": "production"},
    "pn-transport-test-data": {"default": "production"},
    "pn-transport-test-fixtures": {"default": "development-only"},
}
EXTERNAL_SUPPORT = {
    "cli-common": {"debug-observation": "production", "observation-test-hook": "development-only"},
    "pn-environment-context": {"default": "production", "parse": "production", "test-support": "development-only"},
    "pn-testkit": {},
}


def fail(message):
    raise ValueError(message)


def expanded(features, requested):
    reached = set()
    pending = list(requested)
    while pending:
        feature = pending.pop()
        if feature in reached:
            continue
        reached.add(feature)
        pending.extend(features.get(feature, ()))
    return reached


def validate(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    members = set(metadata["workspace_members"])
    local = {package["name"]: package for package in metadata["packages"] if package["id"] in members}
    if set(local) != set(FEATURE_CLASSES):
        fail("transport package inventory differs")
    resolved_ids = {node["id"] for node in metadata["resolve"]["nodes"]}
    if {"async-graphql", "async-graphql-derive"} & {package["name"] for package in metadata["packages"] if package["id"] in resolved_ids}:
        fail("GraphQL parser-only selection resolves engine or derive")
    support = {package["name"]: package for package in metadata["packages"] if package["name"] in EXTERNAL_SUPPORT}
    if set(support) != set(EXTERNAL_SUPPORT):
        fail("support package inventory differs")
    classified = local | support
    classes = FEATURE_CLASSES | EXTERNAL_SUPPORT
    for name, package in local.items():
        if set(package.get("features", {})) != set(FEATURE_CLASSES[name]):
            fail(f"feature declaration differs: {name}")
        manifest = Path(package["manifest_path"]).resolve()
        if not (manifest.is_relative_to(root / "packages") or (name == "pn-transport-test-fixtures" and manifest == root / "testing/fixtures/Cargo.toml")):
            fail(f"transport package escapes root: {name}")
    for name, package in support.items():
        if set(package.get("features", {})) != set(EXTERNAL_SUPPORT[name]):
            fail(f"support feature declaration differs: {name}")
    for package in metadata["packages"]:
        for dependency in package["dependencies"]:
            target = dependency["name"]
            if target in {"pn-testkit", "cli-common", "pn-transport-test-fixtures"} and dependency.get("kind") != "dev":
                fail(f"{package['name']}: {target} normal/build edge")
            if target not in classified or dependency.get("kind") == "dev":
                continue
            requested = set(dependency.get("features", ()))
            if dependency.get("uses_default_features", True):
                requested.add("default")
            alias = dependency.get("rename") or target
            for name, features in package.get("features", {}).items():
                if classes.get(package["name"], {}).get(name) == "development-only":
                    continue
                for feature in expanded(package["features"], features):
                    for prefix in (alias + "/", alias + "?/"):
                        if feature.startswith(prefix):
                            requested.add(feature[len(prefix):])
            forbidden = {name for name, kind in classes[target].items() if kind == "development-only"} & expanded(classified[target].get("features", {}), requested)
            if forbidden:
                fail(f"{package['name']}: normal/build {target} development feature {sorted(forbidden)}")


def probe_parser_only(metadata):
    for name in ("async-graphql", "async-graphql-derive"):
        altered = copy.deepcopy(metadata)
        identity = f"feature-off-probe-{name}"
        altered["packages"].append({"id": identity, "name": name, "dependencies": []})
        altered["resolve"]["nodes"].append({"id": identity, "deps": []})
        try:
            validate(altered)
        except ValueError as error:
            if str(error) != "GraphQL parser-only selection resolves engine or derive":
                fail(f"GraphQL feature-off probe reached another refusal: {error}")
            print(f"FEATURE-PROBE={name} REFUSED={error}")
        else:
            fail(f"GraphQL feature-off probe admitted {name}")


def probe_fixture_edges(metadata):
    expected = "pn-cbor-serde: pn-transport-test-fixtures normal/build edge"
    # Cargo metadata writes a normal edge's kind as null, so the normal probe carries None.
    for label, kind in (("normal", None), ("build", "build"), ("dev", "dev")):
        altered = copy.deepcopy(metadata)
        codec = next(package for package in altered["packages"] if package["name"] == "pn-cbor-serde")
        codec["dependencies"].append({
            "name": "pn-transport-test-fixtures",
            "kind": kind,
            "uses_default_features": False,
            "features": [],
        })
        try:
            validate(altered)
        except ValueError as error:
            if kind == "dev" or str(error) != expected:
                fail(f"fixture {label} probe reached another refusal: {error}")
            print(f"FEATURE-PROBE=fixture-{label} REFUSED={error}")
        else:
            if kind != "dev":
                fail(f"fixture {label} probe admitted product edge")
            print("FEATURE-PROBE=fixture-dev ACCEPTED=development edge")


def main():
    try:
        metadata = json.loads(Path(sys.argv[1]).read_text())
        validate(metadata)
        probe_parser_only(metadata)
        probe_fixture_edges(metadata)
    except (OSError, ValueError, KeyError, IndexError) as error:
        print(f"TESTKIT-STRUCTURAL-ERROR {error}", file=sys.stderr)
        return 2
    print("TESTKIT-GUARD selected transport and support features accepted")
    return 0


if __name__ == "__main__":
    sys.exit(main())
