---
document_id: "SDB-DOC-2188C811D302A3C7FAB8"
title: "Build contract: examples/relational/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "examples/relational/Cargo.toml"
contract_level: 4
design_path: "examples/relational/Cargo.toml.contract.md"
implementation_path: "examples/relational/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2188C811D302A3C7FAB8-074848E0F6","REQ-2188C811D302A3C7FAB8-DEB313FDFD","REQ-2188C811D302A3C7FAB8-5D5D127903","REQ-2188C811D302A3C7FAB8-115803FCBB","REQ-2188C811D302A3C7FAB8-BF4BC8F06B","REQ-2188C811D302A3C7FAB8-8105E7E390","REQ-2188C811D302A3C7FAB8-6B83857F5C","REQ-2188C811D302A3C7FAB8-R154-01","REQ-2188C811D302A3C7FAB8-R154-02","REQ-2188C811D302A3C7FAB8-R195-01","REQ-2188C811D302A3C7FAB8-R237-01"]
test_ids: ["TEST-2188C811D302A3C7FAB8-DFAA566E25","TEST-2188C811D302A3C7FAB8-R154-01","TEST-2188C811D302A3C7FAB8-R154-02","TEST-2188C811D302A3C7FAB8-R195-01","TEST-2188C811D302A3C7FAB8-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "33d6a397bef0cf5ac4cfe93bcd8e3909daf42ad82f0635f2de4f5e3ad59294db"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9e71779d3d4e9ebf3bd17d172156cc42bf98c5e3e3651d8eaf64d3fe5841a60f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-2188C811D302A3C7FAB8-074848E0F6","REQ-2188C811D302A3C7FAB8-DEB313FDFD"],"requirements":["REQ-2188C811D302A3C7FAB8-5D5D127903","REQ-2188C811D302A3C7FAB8-115803FCBB"],"dependency":["REQ-2188C811D302A3C7FAB8-074848E0F6","REQ-2188C811D302A3C7FAB8-DEB313FDFD"],"failure":["REQ-2188C811D302A3C7FAB8-8105E7E390","REQ-2188C811D302A3C7FAB8-6B83857F5C"],"verification":["TEST-2188C811D302A3C7FAB8-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-2188C811D302A3C7FAB8-R154-01","test":"TEST-2188C811D302A3C7FAB8-R154-01","status":"NotRun"},{"requirement":"REQ-2188C811D302A3C7FAB8-R154-02","test":"TEST-2188C811D302A3C7FAB8-R154-02","status":"NotRun"},{"requirement":"REQ-2188C811D302A3C7FAB8-R195-01","test":"TEST-2188C811D302A3C7FAB8-R195-01","status":"NotRun"},{"requirement":"REQ-2188C811D302A3C7FAB8-R237-01","test":"TEST-2188C811D302A3C7FAB8-R237-01","status":"NotRun"}]
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Insert-only duplicate-PK, foreign-key and multi-model mutation capabilities remain unapproved"}
---

# Ownership

This file owns the future manifest at `examples/relational/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Small typed row and exact constraint/query scenario: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/relational target + profile activation
   ↓
examples/relational/Cargo.toml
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

**Proposed, NotRun:** TARGET-EXAMPLES-RELATIONAL-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Small typed row and exact constraint/query scenario: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-RELATIONAL-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-RELATIONAL-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| REQ-2188C811D302A3C7FAB8-074848E0F6 | 1 | requirement_group |
| REQ-2188C811D302A3C7FAB8-DEB313FDFD | 5 | requirement_group |
| REQ-2188C811D302A3C7FAB8-5D5D127903 | 9 | requirement_group |
| REQ-2188C811D302A3C7FAB8-115803FCBB | 15 | requirement_group |
| REQ-2188C811D302A3C7FAB8-BF4BC8F06B | 35 | requirement_group |
| REQ-2188C811D302A3C7FAB8-8105E7E390 | 39 | requirement_group |
| REQ-2188C811D302A3C7FAB8-6B83857F5C | 43 | requirement_group |
| TEST-2188C811D302A3C7FAB8-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `examples/relational/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Small typed row and exact constraint/query scenario: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-2188C811D302A3C7FAB8-074848E0F6, REQ-2188C811D302A3C7FAB8-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-2188C811D302A3C7FAB8-5D5D127903, REQ-2188C811D302A3C7FAB8-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `examples/relational/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Small typed row and exact constraint/query scenario: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-2188C811D302A3C7FAB8-074848E0F6, REQ-2188C811D302A3C7FAB8-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-2188C811D302A3C7FAB8-8105E7E390, REQ-2188C811D302A3C7FAB8-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-EXAMPLES-RELATIONAL-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Small typed row and exact constraint/query scenario: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-RELATIONAL-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-E […]; existing IDs TEST-2188C811D302A3C7FAB8-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2188C811D302A3C7FAB8-5D5D127903, REQ-2188C811D302A3C7FAB8-115803FCBB and existing verification identifiers TEST-2188C811D302A3C7FAB8-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected typed exact row/constraint example manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md).

### Normative behaviour and paired acceptance

**REQ-2188C811D302A3C7FAB8-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this typed exact row/constraint example package; no private bypass.

**TEST-2188C811D302A3C7FAB8-R154-01 (NotRun; verifies REQ-2188C811D302A3C7FAB8-R154-01).** NotRun: Propose private catalog mutation dependency to skip public binder absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-2188C811D302A3C7FAB8-R154-02.** MUST preserve narrow target semantics: typed G1-V without automatically enabling SQL, foreign-key or WAL; refuse unsupported cells instead of expanding defaults.

**TEST-2188C811D302A3C7FAB8-R154-02 (NotRun; verifies REQ-2188C811D302A3C7FAB8-R154-02).** NotRun: Select permitted volatile typed example; verify no SQL/FK/network/WAL default activation and separately report unqualified cells.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

Proposed exact package samueldb-example-relational, existing binary name relational, path src/main.rs in examples/relational/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [main.contract.md](src/main.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-2188C811D302A3C7FAB8-R195-01.** Example relational manifest MUST select only binary relational, native G1-V, exact normal edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security without independent implementation policy or fallback.

**TEST-2188C811D302A3C7FAB8-R195-01 (NotRun; verifies REQ-2188C811D302A3C7FAB8-R195-01).** NotRun: compare samueldb-example-relational binary relational selected unit inventory, sole src/main.rs, normal edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security, no extra dependencies; inject Query or foreign schema evolution edge and refuse altered qualification independently of other examples.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Insert-only duplicate-PK, foreign-key and multi-model mutation capabilities remain unapproved.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Owner-approved Rev237 minimal fixture correction adds optional normal Platform/g1-v and StorageApi/g1-v direct first-party edges to existing G1-V host graph; already transitively inherited, necessary to qualify exact native Memory and encoder. Default-off explicit relational binary, no new external/dev/build or networking.

**REQ-2188C811D302A3C7FAB8-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-2188C811D302A3C7FAB8-R237-01 (NotRun contract register; verifies REQ-2188C811D302A3C7FAB8-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
