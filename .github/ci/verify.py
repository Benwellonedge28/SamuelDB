#!/usr/bin/env python3
"""D0 Git object verifier. Run ONLY the trusted control revision of this file."""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

SHA = re.compile(r"[0-9a-f]{40}\Z")
KEY = re.compile(r"[a-z][a-z0-9_]*\Z")


class Blocked(Exception):
    pass


def require(condition, message):
    if not condition:
        raise Blocked(message)


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args],
                                   stderr=subprocess.PIPE)


def sha_valid(value):
    require(isinstance(value, str) and SHA.fullmatch(value), "Invalid object identity")
    return value


def tree(repo, value):
    sha_valid(value)
    require(git(repo, "cat-file", "-t", value).strip() == b"commit",
            "Subject is not a commit")
    result = {}
    for record in git(repo, "ls-tree", "-r", "-z", value).split(b"\0"):
        if not record:
            continue
        details, raw = record.split(b"\t", 1)
        mode, typ, oid = details.decode("ascii").split()
        path = raw.decode("utf-8", "strict")
        require(path == str(PurePosixPath(path)) and not path.startswith("/")
                and all(part not in (".", "..", "") for part in path.split("/"))
                and "\\" not in path and all(ord(c) >= 32 and ord(c) != 127 for c in path),
                "Noncanonical Git path")
        require(mode in ("100644", "100755") and typ == "blob",
                f"Non-regular Git entry: {path}")
        require(path not in result, f"Duplicate path: {path}")
        result[path] = (mode, sha_valid(oid))
    return result


def blob(repo, entry):
    return git(repo, "cat-file", "blob", entry[1])


def header(raw, path):
    try:
        text = raw.decode("utf-8", "strict")
    except UnicodeError as exc:
        raise Blocked(f"Invalid UTF-8: {path}") from exc
    require("\x00" not in text, f"Embedded NUL: {path}")
    if not text.startswith("---\n"):
        return None
    parts = text.split("\n---\n", 1)
    require(len(parts) == 2 and parts[1].strip(), f"Invalid front matter/body: {path}")
    meta = {}
    # Existing MSDS uses one-line YAML fields with JSON scalar/array/object values.
    # Only these fields are normative to D0, and all must parse as JSON.
    needed = {"document_id", "design_path", "implementation_path", "parent_contract",
              "requirement_ids", "test_ids", "runtime_evidence"}
    for line in parts[0].splitlines()[1:]:
        k, sep, value = line.partition(":")
        require(sep and KEY.fullmatch(k) and k not in meta, f"Malformed/duplicate metadata: {path}")
        if k in needed:
            try:
                meta[k] = json.loads(value.strip())
            except ValueError as exc:
                raise Blocked(f"Invalid metadata value {k}: {path}") from exc
        else:
            meta[k] = None
    require(needed <= meta.keys(), f"Missing D0 metadata: {path}")
    require(meta["design_path"] == path, f"Mismatched design_path: {path}")
    require(isinstance(meta["document_id"], str) and meta["document_id"],
            f"Missing document ID: {path}")
    for key in ("requirement_ids", "test_ids"):
        values = meta[key]
        require(isinstance(values, list) and all(isinstance(x, str) and x for x in values)
                and len(values) == len(set(values)), f"Invalid ID list {key}: {path}")
    for key in ("implementation_path", "parent_contract"):
        require(meta[key] is None or isinstance(meta[key], str), f"Invalid {key}: {path}")
    require(meta["runtime_evidence"] == "NotRun", f"Runtime evidence asserted in D0: {path}")
    return meta


def policy_load(path):
    payload = Path(path).read_bytes()
    p = json.loads(payload)
    require(p["schema_version"] == 1 and p["phase"] == "D0", "Unqualified policy stage")
    require(p["required_lanes"] == ["plan", "format", "security"], "Unknown lane plan")
    require(not p["runtime_contexts"] and not p["release_enabled"] and not p["deploy_enabled"],
            "Runtime or release authority is unqualified")
    require(p["held"] == ["crates/samueldb-security/src/encryption.rs"]
            and p["retired"] == ["sdks/c/src/lib.rs"], "Encryption hold or retired scope altered")
    return p, hashlib.sha256(payload).hexdigest()


def verify_event(repo, event, candidate, control, proposed, ref, repository, p):
    require(repository == p["repository"], "Repository mismatch")
    sha_valid(candidate)
    sha_valid(control)
    sha_valid(proposed)
    require(git(repo, "rev-parse", "HEAD").decode().strip() == candidate,
            "Checkout differs from candidate")
    if event == "pull_request":
        require(ref == "refs/heads/" + p["protected_branch"], "Unapproved PR base")
        parents = git(repo, "show", "-s", "--format=%P", candidate).decode().split()
        require(parents == [control, proposed], "PR does not bind exact base/head/merge parents")
    elif event == "merge_group":
        require(ref == "refs/heads/" + p["protected_branch"], "Unapproved merge-group base")
        require(candidate == proposed, "Merge-group head differs from evaluated candidate")
        require(control != candidate, "Merge-group base equals candidate")
        git(repo, "merge-base", "--is-ancestor", control, candidate)
    elif event == "push":
        require(ref == "refs/heads/" + p["protected_branch"], "Not protected-main evidence path")
        require(candidate == control == proposed, "Push subject mismatch")
    else:
        raise Blocked("Unsupported event")


def control_paths(p):
    return {".github/ci/policy.json", ".github/ci/verify.py", ".github/ci/test_verify.py"} | {
        ".github/workflows/" + n + ".yml"
        for n in ("check", "format", "clippy", "test", "fuzz", "security", "release", "deploy")
    }


def surface(repo, entries, control, p):
    exact = control_paths(p)
    for path, entry in entries.items():
        require(entry[0] == "100644", f"Executable file prohibited in D0: {path}")
        require(path.endswith(".md") or path == "LICENSE" or path in exact,
                f"Unadmitted implementation/control file: {path}")
        if path.startswith(".github/") and not path.endswith(".md"):
            require(path in exact and control.get(path) == entry, f"Control mutation: {path}")
    for path in control:
        if path.endswith(".md"):
            require(path in entries, f"Existing design document removed: {path}")
    for path in exact | {"LICENSE"}:
        require(path in control and path in entries and entries[path] == control[path],
                f"Missing or modified protected input: {path}")
    require(all(name in entries for name in p["non_contract_markdown"]),
            "Foundational documents missing")
    for path in p["source_companions"].values():
        require(path in entries, f"Planned companion missing: {path}")


def docs(repo, entries, p, control=None):
    owners, requirements, tests, parents, companions = {}, {}, {}, {}, {}
    count = 0
    for path, entry in sorted(entries.items()):
        if not path.endswith(".md"):
            continue
        count += 1
        raw = blob(repo, entry)
        m = header(raw, path)
        if m is None:
            require(path in p["non_contract_markdown"], f"Missing MSDS header: {path}")
            continue
        if control is not None and path in control and control[path] != entry:
            previous = header(blob(repo, control[path]), path)
            if previous is not None:
                require(m["document_id"] == previous["document_id"],
                        f"Stable document ID changed: {path}")
                for key in ("requirement_ids", "test_ids"):
                    require(set(previous[key]) <= set(m[key]),
                            f"Existing owned IDs removed: {path}: {key}")
        for table, values in ((owners, [m["document_id"]]),
                              (requirements, m["requirement_ids"]), (tests, m["test_ids"])):
            for value in values:
                require(value not in table, f"Duplicate owned identity: {value}: {path}")
                table[value] = path
        parent = m["parent_contract"]
        require(parent is None or (parent in entries and parent.endswith(".md")),
                f"Unresolved parent contract: {path}")
        parents[path] = parent
        implementation = m["implementation_path"]
        if implementation and implementation.endswith(".rs"):
            require(path == implementation[:-3] + ".contract.md"
                    and implementation not in companions, f"Companion mapping invalid: {path}")
            companions[implementation] = path
    require(companions == p["source_companions"], "Required Rust inventory differs from policy")
    for path in parents:
        seen, other = {path}, parents[path]
        while other in parents:
            require(other not in seen, f"Parent cycle: {path}")
            seen.add(other)
            other = parents[other]
    for source in p["held"]:
        path = companions[source]
        held = blob(repo, entries[path]).decode("utf-8")
        require('Owner-approved HOLD; strict P-SAFE retained; no encryption D4 credit' in held,
                "Encryption hold missing")
    return {"markdown": count, "owned_document_ids": len(owners),
            "requirement_ids": len(requirements), "test_ids": len(tests),
            "active_rust_companions": len(companions) - len(p["retired"]),
            "held": p["held"], "retired": p["retired"]}


def workflow_security(repo, entries, p):
    for path in sorted(control_paths(p)):
        if path.endswith(".yml"):
            text = blob(repo, entries[path]).decode("utf-8")
            for line in text.splitlines():
                stripped = line.strip()
                if stripped.startswith(("- uses:", "uses:")):
                    target = stripped.split("uses:", 1)[1].strip()
                    require(target == f"actions/checkout@{p['checkout_sha']}" or
                            target in {"./.github/workflows/format.yml",
                                       "./.github/workflows/security.yml"},
                            f"Unapproved action reference: {path}")
            require("pull_request_target:" not in text and "secrets: inherit" not in text
                    and "id-token: write" not in text and "contents: write" not in text,
                    f"Forbidden privilege or trigger: {path}")
    return {"control_files": len(control_paths(p)), "runtime_policy": "NotRun",
            "release_policy": "Blocked", "deployment_policy": "Blocked"}


def main():
    ap = argparse.ArgumentParser()
    for arg in ("repo", "policy", "candidate", "control", "proposed", "event", "ref", "repository"):
        ap.add_argument("--" + arg, required=True)
    ap.add_argument("--lane", choices=("plan", "format", "security"), required=True)
    a = ap.parse_args()
    try:
        p, digest = policy_load(a.policy)
        verify_event(a.repo, a.event, a.candidate, a.control, a.proposed, a.ref, a.repository, p)
        candidate, control = tree(a.repo, a.candidate), tree(a.repo, a.control)
        require(hashlib.sha256(blob(a.repo, control[".github/ci/policy.json"])).hexdigest()
                == digest, "Policy not from trusted control")
        surface(a.repo, candidate, control, p)
        result = {}
        if a.lane == "format":
            result = docs(a.repo, candidate, p, control)
        elif a.lane == "security":
            result = workflow_security(a.repo, candidate, p)
        identity = {"repository": a.repository, "event": a.event, "candidate": a.candidate,
                    "control": a.control, "proposed": a.proposed,
                    "tree": git(a.repo, "rev-parse", a.candidate + "^{tree}").decode().strip(),
                    "policy_sha256": digest, "run_id": os.environ.get("GITHUB_RUN_ID", "local"),
                    "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT", "local"),
                    "required_lanes": p["required_lanes"], "phase": "D0"}
        print(json.dumps({"status": "Pass", "lane": a.lane, **identity, **result,
                          "runtime": "NotRun", "release": "Blocked", "deploy": "Blocked"},
                         sort_keys=True))
        if os.environ.get("GITHUB_OUTPUT"):
            with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
                f.write("phase=D0\n")
                f.write("identity=" + hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest() + "\n")
    except (Blocked, KeyError, ValueError, UnicodeError, OSError, subprocess.CalledProcessError) as exc:
        # Restrict diagnostic text to one escaped JSON record; never evaluate candidate text.
        print(json.dumps({"status": "Blocked", "lane": a.lane, "reason": str(exc)}, ensure_ascii=True))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
