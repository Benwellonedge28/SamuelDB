#!/usr/bin/env python3
"""Independent negative and positive D0 verifier fixtures (standard library only)."""
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("sdb_verify", Path(__file__).with_name("verify.py"))
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)
A, B, C = "a" * 40, "b" * 40, "c" * 40
PATH = "crates/test/src/lib.contract.md"
SOURCE = "crates/test/src/lib.rs"
BLOB = ("100644", A)


def metadata(**replacements):
    fields = {
        "document_id": "D1", "design_path": PATH, "implementation_path": SOURCE,
        "parent_contract": None, "requirement_ids": ["R1"], "test_ids": ["T1"],
        "runtime_evidence": "NotRun",
    }
    fields.update(replacements)
    return ("---\n" + "\n".join(key + ": " + json.dumps(value)
                                 for key, value in fields.items()) + "\n---\n# Contract\n").encode()


def policy():
    return {"source_companions": {SOURCE: PATH}, "non_contract_markdown": ["README.md"],
            "repository": "Benwellonedge28/SamuelDB", "protected_branch": "main"}


class MetadataCases(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(v.header(metadata(), PATH)["implementation_path"], SOURCE)

    def test_wrong_path(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata(design_path="other.md"), PATH)

    def test_wrong_runtime(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata(runtime_evidence="Pass"), PATH)

    def test_duplicate_ids(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata(requirement_ids=["R1", "R1"]), PATH)

    def test_malformed_metadata(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata().replace(b'"D1"', b'D1'), PATH)

    def test_duplicate_field(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata().replace(b"document_id:", b'document_id: "D0"\ndocument_id:'), PATH)

    def test_nul(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata() + b"\0", PATH)

    def test_invalid_utf8(self):
        with self.assertRaises(v.Blocked):
            v.header(metadata() + b"\xff", PATH)


class SurfaceCases(unittest.TestCase):
    def setUp(self):
        self.p = policy()
        self.entries = {n: BLOB for n in v.control_paths(self.p) |
                        {"LICENSE", "README.md", PATH}}

    def test_exact(self):
        v.surface(".", self.entries, self.entries, self.p)

    def test_missing_companion(self):
        candidate = dict(self.entries)
        del candidate[PATH]
        with self.assertRaises(v.Blocked):
            v.surface(".", candidate, self.entries, self.p)

    def test_removed_existing_design(self):
        base = {**self.entries, "docs/existing.md": BLOB}
        with self.assertRaises(v.Blocked):
            v.surface(".", self.entries, base, self.p)

    def test_unapproved_rust(self):
        with self.assertRaises(v.Blocked):
            v.surface(".", {**self.entries, SOURCE: BLOB}, self.entries, self.p)

    def test_unapproved_manifest(self):
        with self.assertRaises(v.Blocked):
            v.surface(".", {**self.entries, "Cargo.toml": BLOB}, self.entries, self.p)

    def test_changed_workflow(self):
        with self.assertRaises(v.Blocked):
            v.surface(".", {**self.entries, ".github/workflows/check.yml": ("100644", B)},
                      self.entries, self.p)

    def test_license_change(self):
        with self.assertRaises(v.Blocked):
            v.surface(".", {**self.entries, "LICENSE": ("100644", B)}, self.entries, self.p)

    def test_executable(self):
        with self.assertRaises(v.Blocked):
            v.surface(".", {**self.entries, PATH: ("100755", A)}, self.entries, self.p)


class WorkflowSecurityCases(unittest.TestCase):
    def setUp(self):
        self.p = policy()
        self.p["checkout_sha"] = A
        self.entries = {n: BLOB for n in v.control_paths(self.p)}

    def test_pinned_action(self):
        with patch.object(v, "blob", return_value=(f"steps:\n  - uses: actions/checkout@{A}\n").encode()):
            self.assertEqual(v.workflow_security(".", self.entries, self.p)["release_policy"], "Blocked")

    def test_mutable_action(self):
        with patch.object(v, "blob", return_value=b"steps:\n  - uses: actions/checkout@v6\n"):
            with self.assertRaises(v.Blocked):
                v.workflow_security(".", self.entries, self.p)

    def test_write_permission(self):
        with patch.object(v, "blob", return_value=b"permissions:\n  contents: write\n"):
            with self.assertRaises(v.Blocked):
                v.workflow_security(".", self.entries, self.p)


class EventCases(unittest.TestCase):
    def test_pr_exact(self):
        with patch.object(v, "git", side_effect=[(C + "\n").encode(), (A + " " + B).encode()]):
            v.verify_event(".", "pull_request", C, A, B, "refs/heads/main",
                           policy()["repository"], policy())

    def test_pr_neighbor_head(self):
        with patch.object(v, "git", side_effect=[C.encode(), (A + " " + C).encode()]):
            with self.assertRaises(v.Blocked):
                v.verify_event(".", "pull_request", C, A, B, "refs/heads/main",
                               policy()["repository"], policy())

    def test_wrong_checkout(self):
        with patch.object(v, "git", return_value=B.encode()):
            with self.assertRaises(v.Blocked):
                v.verify_event(".", "pull_request", C, A, B, "refs/heads/main",
                               policy()["repository"], policy())

    def test_wrong_repository(self):
        with self.assertRaises(v.Blocked):
            v.verify_event(".", "push", C, C, C, "refs/heads/main", "other/repo", policy())

    def test_no_manual_alias(self):
        with patch.object(v, "git", return_value=C.encode()):
            with self.assertRaises(v.Blocked):
                v.verify_event(".", "workflow_dispatch", C, C, C, "refs/heads/main",
                               policy()["repository"], policy())

    def test_merge_group_exact(self):
        with patch.object(v, "git", side_effect=[C.encode(), b""]):
            v.verify_event(".", "merge_group", C, A, C, "refs/heads/main",
                           policy()["repository"], policy())

    def test_push_exact(self):
        with patch.object(v, "git", return_value=C.encode()):
            v.verify_event(".", "push", C, C, C, "refs/heads/main",
                           policy()["repository"], policy())

    def test_wrong_base_ref(self):
        with patch.object(v, "git", return_value=C.encode()):
            with self.assertRaises(v.Blocked):
                v.verify_event(".", "push", C, C, C, "refs/heads/other",
                               policy()["repository"], policy())


if __name__ == "__main__":
    unittest.main(verbosity=2)
