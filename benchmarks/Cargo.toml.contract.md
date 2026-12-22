---
document_id: "SDB-DOC-75EC0DBD86E07E200982"
title: "Build contract: benchmarks/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 166
status: "draft"
implementation_status: "not-started"
component: "benchmarks/Cargo.toml"
contract_level: 4
design_path: "benchmarks/Cargo.toml.contract.md"
implementation_path: "benchmarks/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-75EC0DBD86E07E200982-074848E0F6","REQ-75EC0DBD86E07E200982-DEB313FDFD","REQ-75EC0DBD86E07E200982-5D5D127903","REQ-75EC0DBD86E07E200982-115803FCBB","REQ-75EC0DBD86E07E200982-BF4BC8F06B","REQ-75EC0DBD86E07E200982-8105E7E390","REQ-75EC0DBD86E07E200982-6B83857F5C","REQ-75EC0DBD86E07E200982-R154-01","REQ-75EC0DBD86E07E200982-R154-02","REQ-75EC0DBD86E07E200982-R166-01"]
test_ids: ["TEST-75EC0DBD86E07E200982-DFAA566E25","TEST-75EC0DBD86E07E200982-R154-01","TEST-75EC0DBD86E07E200982-R154-02","TEST-75EC0DBD86E07E200982-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "879e4d07bbd1349a41a89c012cdc460c7e2d31876353adb34560a6087d58aaff"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5e6361b512c93328b2c0d7e5e31ede31c4cd4b409fefa8279b04343f4d567073"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-75EC0DBD86E07E200982-074848E0F6","REQ-75EC0DBD86E07E200982-DEB313FDFD"],"requirements":["REQ-75EC0DBD86E07E200982-5D5D127903","REQ-75EC0DBD86E07E200982-115803FCBB"],"dependency":["REQ-75EC0DBD86E07E200982-074848E0F6","REQ-75EC0DBD86E07E200982-DEB313FDFD"],"failure":["REQ-75EC0DBD86E07E200982-8105E7E390","REQ-75EC0DBD86E07E200982-6B83857F5C"],"verification":["TEST-75EC0DBD86E07E200982-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-75EC0DBD86E07E200982-R154-01","test":"TEST-75EC0DBD86E07E200982-R154-01","status":"NotRun"},{"requirement":"REQ-75EC0DBD86E07E200982-R154-02","test":"TEST-75EC0DBD86E07E200982-R154-02","status":"NotRun"},{"requirement":"REQ-75EC0DBD86E07E200982-R166-01","test":"TEST-75EC0DBD86E07E200982-R166-01","status":"NotRun"}]
---

# Ownership

This file owns the future manifest at `benchmarks/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Independent workload harnesses for concurrency, distributed, indexing, numeric, query, storage, transactions and workloads; no benchmark can establish correctness alone. Design only. 

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed benchmarks target + profile activation
   ↓
benchmarks/Cargo.toml
   ↓
locked target build and named acceptance fixture
```

[Workspace activation](../docs/implementation/327-r048-workspace-activation-and-authority.md) and [build closure](../docs/ci-cd/BUILD.md) control admission.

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

**Proposed, NotRun:** TARGET-BENCHMARKS-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Independent workload harnesses for concurrency, distributed, indexing, numeric, query, storage, transactions and workloads; no benchmark can establish correctness alone. TARGET-BENCHMARKS-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-BENCHMARKS-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| Data model | L33: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-75EC0DBD86E07E200982-074848E0F6 | 1 | requirement_group |
| REQ-75EC0DBD86E07E200982-DEB313FDFD | 5 | requirement_group |
| REQ-75EC0DBD86E07E200982-5D5D127903 | 9 | requirement_group |
| REQ-75EC0DBD86E07E200982-115803FCBB | 15 | requirement_group |
| REQ-75EC0DBD86E07E200982-BF4BC8F06B | 35 | requirement_group |
| REQ-75EC0DBD86E07E200982-8105E7E390 | 39 | requirement_group |
| REQ-75EC0DBD86E07E200982-6B83857F5C | 43 | requirement_group |
| TEST-75EC0DBD86E07E200982-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `benchmarks/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Independent workload harnesses for concurrency, distributed, indexing, numeric, query, storage, transactions and workloads; no benchmark can establish correctness alone. Design only.; existing IDs REQ-75EC0DBD86E07E200982-074848E0F6, REQ-75EC0DBD86E07E200982-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-75EC0DBD86E07E200982-5D5D127903, REQ-75EC0DBD86E07E200982-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `benchmarks/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Independent workload harnesses for concurrency, distributed, indexing, numeric, query, storage, transactions and workloads; no benchmark can establish correctness alone. Design only.; existing IDs REQ-75EC0DBD86E07E200982-074848E0F6, REQ-75EC0DBD86E07E200982-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-75EC0DBD86E07E200982-8105E7E390, REQ-75EC0DBD86E07E200982-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-BENCHMARKS-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Independent workload harnesses for concurrency, distributed, indexing, numeric, query, storage, transactions and workloads; no benchmark can establish correctness alone. TARGET-BENCHMARKS-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-BENCHMARKS-03 […]; existing IDs TEST-75EC0DBD86E07E200982-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-75EC0DBD86E07E200982-5D5D127903, REQ-75EC0DBD86E07E200982-115803FCBB and existing verification identifiers TEST-75EC0DBD86E07E200982-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected independent workload measurement harnesses manifest plan, no runtime guarantee.

Controlling and related design paths: [cost.contract.md](../crates/samueldb-query/src/optimizer/cost.contract.md) · [isolation.contract.md](../crates/samueldb-transaction/src/isolation.contract.md).

### Normative behaviour and paired acceptance

**REQ-75EC0DBD86E07E200982-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this independent workload measurement harnesses package; no private bypass.

**TEST-75EC0DBD86E07E200982-R154-01 (NotRun; verifies REQ-75EC0DBD86E07E200982-R154-01).** NotRun: Propose private transaction mutation shortcut for the workload absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-75EC0DBD86E07E200982-R154-02.** MUST preserve narrow target semantics: benchmark target cannot qualify storage or distributed runtime; refuse unsupported cells instead of expanding defaults.

**TEST-75EC0DBD86E07E200982-R154-02 (NotRun; verifies REQ-75EC0DBD86E07E200982-R154-02).** NotRun: Select numeric-only harness cell; verify other workloads not enabled and no correctness qualification appears in the benchmark record.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Benchmark target closure is separate and currently unselected. Future performance evidence matches workload, exact graph, host/media and independently qualified semantic result; stronger than raw throughput. No target shares production conclusion by package membership.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [466-r135-complete-implementation-evidence-index.md](../docs/implementation/466-r135-complete-implementation-evidence-index.md) · [CONFORMANCE.md](../docs/correctness/CONFORMANCE.md).

**REQ-75EC0DBD86E07E200982-R166-01.** MUST compare only qualified and same-scope benchmark observations and never use performance to waive conformance.

**TEST-75EC0DBD86E07E200982-R166-01 (NotRun; verifies REQ-75EC0DBD86E07E200982-R166-01).** Proposed NotRun: faster synthetic candidate omits required allocation witness while baseline includes it; refuse comparison as evidence of equivalent work or release.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
