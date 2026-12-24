---
document_id: "SDB-DOC-7FC8F2701208F3EE23A2"
title: "Build contract: examples/transactions/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "examples/transactions/Cargo.toml"
contract_level: 4
design_path: "examples/transactions/Cargo.toml.contract.md"
implementation_path: "examples/transactions/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7FC8F2701208F3EE23A2-074848E0F6","REQ-7FC8F2701208F3EE23A2-DEB313FDFD","REQ-7FC8F2701208F3EE23A2-5D5D127903","REQ-7FC8F2701208F3EE23A2-115803FCBB","REQ-7FC8F2701208F3EE23A2-BF4BC8F06B","REQ-7FC8F2701208F3EE23A2-8105E7E390","REQ-7FC8F2701208F3EE23A2-6B83857F5C","REQ-7FC8F2701208F3EE23A2-R150-01","REQ-7FC8F2701208F3EE23A2-R150-02","REQ-7FC8F2701208F3EE23A2-R195-01","REQ-7FC8F2701208F3EE23A2-R237-01"]
test_ids: ["TEST-7FC8F2701208F3EE23A2-DFAA566E25","TEST-7FC8F2701208F3EE23A2-R150-01","TEST-7FC8F2701208F3EE23A2-R150-02","TEST-7FC8F2701208F3EE23A2-R195-01","TEST-7FC8F2701208F3EE23A2-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "a27d7f229a1523571dda4b36746876ec0c793bbcc453bdb912de6d28fe5de489"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cdeda49fac87ac7a9178a20ffb4a97ee51f975f3e70cbc0742a3e27efbc35c82"
paired_requirement_tests: [{"requirement":"REQ-7FC8F2701208F3EE23A2-R150-01","test":"TEST-7FC8F2701208F3EE23A2-R150-01","status":"NotRun"},{"requirement":"REQ-7FC8F2701208F3EE23A2-R150-02","test":"TEST-7FC8F2701208F3EE23A2-R150-02","status":"NotRun"},{"requirement":"REQ-7FC8F2701208F3EE23A2-R195-01","test":"TEST-7FC8F2701208F3EE23A2-R195-01","status":"NotRun"},{"requirement":"REQ-7FC8F2701208F3EE23A2-R237-01","test":"TEST-7FC8F2701208F3EE23A2-R237-01","status":"NotRun"}]
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Nested transactions, savepoints, durable/outcome receipts and distributed effects remain unapproved"}
---

# Ownership

This file owns the future manifest at `examples/transactions/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Typed transaction fixture with root staging and outcome resolution: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/transactions target + profile activation
   ↓
examples/transactions/Cargo.toml
   ↓
locked target build and named acceptance fixture
```

[Workspace activation](../../docs/implementation/327-r048-workspace-activation-and-authority.md) and [build closure](../../docs/ci-cd/BUILD.md) control admission.

# Scalability

No semantic limit is imposed on qualified workloads, clients or test cases. Bound each actual build and case by a recorded budget, preserving a distinct incomplete result when limits prevent coverage.

# Determinism

Freeze exact target/profile, features, compiler, lock and fixture identity. Record independently the activated dependencies and output evidence; a different host or default feature set is a new evidence cell.

# Resource safety

Isolate build artifacts and inputs; use no production dataset or credentials. Include test, macro, host and generated units in Safe Rust evidence. Cancelled or failed work does not publish a release artifact.

# Errors

Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.

# Serialization

Cargo TOML selects package/target inputs; keep runtime data and protocol representation in their owners. Record manifest/lock hashes and resolved dependency evidence; do not serialize actual secrets or user data into build metadata.

# Testing

**Proposed, NotRun:** TARGET-EXAMPLES-TRANSACTIONS-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Typed transaction fixture with root staging and outcome resolution: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-TRANSACTIONS-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-TRANSACTIONS-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L5: Does not own | Review section |
| Requirements | L9: Invariants | Review section |
| Invariants | L9: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L15: Integration | Review section |
| Concurrency | L33: literal candidate | Review context |
| Scalability | L27: Scalability | Review section |
| Determinism | L31: Determinism | Review section |
| Resource safety | L35: Resource safety | Review section |
| Security | L37: literal candidate | Review context |
| Errors | L39: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L43: Serialization | Review section |
| Compatibility | L12: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7FC8F2701208F3EE23A2-074848E0F6 | 1 | requirement_group |
| REQ-7FC8F2701208F3EE23A2-DEB313FDFD | 5 | requirement_group |
| REQ-7FC8F2701208F3EE23A2-5D5D127903 | 9 | requirement_group |
| REQ-7FC8F2701208F3EE23A2-115803FCBB | 15 | requirement_group |
| REQ-7FC8F2701208F3EE23A2-BF4BC8F06B | 35 | requirement_group |
| REQ-7FC8F2701208F3EE23A2-8105E7E390 | 39 | requirement_group |
| REQ-7FC8F2701208F3EE23A2-6B83857F5C | 43 | requirement_group |
| TEST-7FC8F2701208F3EE23A2-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned synthetic transaction demo manifest, exact target/feature/kind edge reviews required. Minimal baseline can use only reviewed public owner ports; optional durable/concurrent profiles cannot be activated by example defaults.

Controlling and related design paths: [main.contract.md](src/main.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-7FC8F2701208F3EE23A2-R150-01.** MUST select actual reviewed source target and separate build profiles. No unreviewed direct provider, WAL, server or optional feature edges in G1-V just to obtain a convenient transaction API. Private implementation dependencies need separate activation rather than hidden broad features.

**TEST-7FC8F2701208F3EE23A2-R150-01 (NotRun; verifies REQ-7FC8F2701208F3EE23A2-R150-01).** Inject optional durable WAL dependency or server listener in minimal transaction demo under all-features; deny the unapproved target edge. Qualified optional durable target must be separately attested instead of modifying baseline.

**REQ-7FC8F2701208F3EE23A2-R150-02.** MUST distinguish locked Safe Rust compile and independently observed transaction outcomes. No mock source or automatic runtime qualification if conditions absent. Concrete manifest and edge list not frozen in this design.

**TEST-7FC8F2701208F3EE23A2-R150-02 (NotRun; verifies REQ-7FC8F2701208F3EE23A2-R150-02).** Verify actual normal/dev/build targets, pinned lock/toolchain, source companion and no unapproved selected features. Then execute stage/abort/commit synthetic fixture of this example; missing source blocks, compile success alone remains runtime NotRun.

### Applicability and open decisions

No database commit, runtime authorization, wire format or storage ownership; root Cargo and lock govern reproducible build.

**Open before D4:** Exact non-crate dependency list, feature selectors, source and activation record remain open.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 195 — Candidate design closure

Proposed exact package samueldb-example-transactions, existing binary name transactions, path src/main.rs in examples/transactions/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [main.contract.md](src/main.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-7FC8F2701208F3EE23A2-R195-01.** Example transactions manifest MUST select only binary transactions, native G1-V, exact normal edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security without independent implementation policy or fallback.

**TEST-7FC8F2701208F3EE23A2-R195-01 (NotRun; verifies REQ-7FC8F2701208F3EE23A2-R195-01).** NotRun: compare samueldb-example-transactions binary transactions selected unit inventory, sole src/main.rs, normal edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security, no extra dependencies; inject WAL or durable native storage edge and refuse altered qualification independently of other examples.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Nested transactions, savepoints, durable/outcome receipts and distributed effects remain unapproved.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Owner-approved Rev237 minimal fixture correction adds optional normal Platform/g1-v and StorageApi/g1-v direct first-party edges to existing G1-V host graph; already transitively inherited and needed for actual host qualification. Default-off explicit transactions binary, no external/dev/build dependency or new provider.

**REQ-7FC8F2701208F3EE23A2-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-7FC8F2701208F3EE23A2-R237-01 (NotRun contract register; verifies REQ-7FC8F2701208F3EE23A2-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
