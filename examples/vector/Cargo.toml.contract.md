---
document_id: "SDB-DOC-C545B3F1F45A3E0126D4"
title: "Build contract: examples/vector/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "examples/vector/Cargo.toml"
contract_level: 4
design_path: "examples/vector/Cargo.toml.contract.md"
implementation_path: "examples/vector/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C545B3F1F45A3E0126D4-074848E0F6","REQ-C545B3F1F45A3E0126D4-DEB313FDFD","REQ-C545B3F1F45A3E0126D4-5D5D127903","REQ-C545B3F1F45A3E0126D4-115803FCBB","REQ-C545B3F1F45A3E0126D4-BF4BC8F06B","REQ-C545B3F1F45A3E0126D4-8105E7E390","REQ-C545B3F1F45A3E0126D4-6B83857F5C","REQ-C545B3F1F45A3E0126D4-R154-01","REQ-C545B3F1F45A3E0126D4-R154-02","REQ-C545B3F1F45A3E0126D4-R196-01"]
test_ids: ["TEST-C545B3F1F45A3E0126D4-DFAA566E25","TEST-C545B3F1F45A3E0126D4-R154-01","TEST-C545B3F1F45A3E0126D4-R154-02","TEST-C545B3F1F45A3E0126D4-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "e0b3c1b501c769ecf707cd90b6bc423cd805083accdbba21a6b90c8b5b5fd50d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4342325053731dd4a26245ba60e7ee4e6aaad1a74db51180967798bfdce2eb37"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-C545B3F1F45A3E0126D4-074848E0F6","REQ-C545B3F1F45A3E0126D4-DEB313FDFD"],"requirements":["REQ-C545B3F1F45A3E0126D4-5D5D127903","REQ-C545B3F1F45A3E0126D4-115803FCBB"],"dependency":["REQ-C545B3F1F45A3E0126D4-074848E0F6","REQ-C545B3F1F45A3E0126D4-DEB313FDFD"],"failure":["REQ-C545B3F1F45A3E0126D4-8105E7E390","REQ-C545B3F1F45A3E0126D4-6B83857F5C"],"verification":["TEST-C545B3F1F45A3E0126D4-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-C545B3F1F45A3E0126D4-R154-01","test":"TEST-C545B3F1F45A3E0126D4-R154-01","status":"NotRun"},{"requirement":"REQ-C545B3F1F45A3E0126D4-R154-02","test":"TEST-C545B3F1F45A3E0126D4-R154-02","status":"NotRun"},{"requirement":"REQ-C545B3F1F45A3E0126D4-R196-01","test":"TEST-C545B3F1F45A3E0126D4-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"Search/rank, approximate indexes, external embedding/processor and provider authority held."}
---

# Ownership

This file owns the future manifest at `examples/vector/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Exact scoped vector reference example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/vector target + profile activation
   ↓
examples/vector/Cargo.toml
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

**Proposed, NotRun:** TARGET-EXAMPLES-VECTOR-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Exact scoped vector reference example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-VECTOR-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-VECTOR-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| REQ-C545B3F1F45A3E0126D4-074848E0F6 | 1 | requirement_group |
| REQ-C545B3F1F45A3E0126D4-DEB313FDFD | 5 | requirement_group |
| REQ-C545B3F1F45A3E0126D4-5D5D127903 | 9 | requirement_group |
| REQ-C545B3F1F45A3E0126D4-115803FCBB | 15 | requirement_group |
| REQ-C545B3F1F45A3E0126D4-BF4BC8F06B | 35 | requirement_group |
| REQ-C545B3F1F45A3E0126D4-8105E7E390 | 39 | requirement_group |
| REQ-C545B3F1F45A3E0126D4-6B83857F5C | 43 | requirement_group |
| TEST-C545B3F1F45A3E0126D4-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `examples/vector/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Exact scoped vector reference example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-C545B3F1F45A3E0126D4-074848E0F6, REQ-C545B3F1F45A3E0126D4-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-C545B3F1F45A3E0126D4-5D5D127903, REQ-C545B3F1F45A3E0126D4-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `examples/vector/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Exact scoped vector reference example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-C545B3F1F45A3E0126D4-074848E0F6, REQ-C545B3F1F45A3E0126D4-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-C545B3F1F45A3E0126D4-8105E7E390, REQ-C545B3F1F45A3E0126D4-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-EXAMPLES-VECTOR-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Exact scoped vector reference example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-VECTOR-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-VECTOR-03: com […]; existing IDs TEST-C545B3F1F45A3E0126D4-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C545B3F1F45A3E0126D4-5D5D127903, REQ-C545B3F1F45A3E0126D4-115803FCBB and existing verification identifiers TEST-C545B3F1F45A3E0126D4-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected exact vector ranking example manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md).

### Normative behaviour and paired acceptance

**REQ-C545B3F1F45A3E0126D4-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this exact vector ranking example package; no private bypass.

**TEST-C545B3F1F45A3E0126D4-R154-01 (NotRun; verifies REQ-C545B3F1F45A3E0126D4-R154-01).** NotRun: Propose direct ANN library edge to make missing exact rank work absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-C545B3F1F45A3E0126D4-R154-02.** MUST preserve narrow target semantics: exact-only profile cannot silently qualify approximate search; refuse unsupported cells instead of expanding defaults.

**TEST-C545B3F1F45A3E0126D4-R154-02 (NotRun; verifies REQ-C545B3F1F45A3E0126D4-R154-02).** NotRun: Select exact rank target lacking optional vector provider proof; report unsupported cell with no approximate fallback.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

New explicit isolated synthetic example package samueldb-example-vector, existing binary vector at src/main.rs only. Native x86_64-unknown-linux-gnu edition2021 resolver2, default-off example selector model-vec1-l2-pure; exact normal edges model/model-vec1-l2-pure, types/g1-v, numeric/g1-v, resource/g1-v, error/g1-v; existing approved Model selected library closure only, all other owner edges inherit existing g1-v defaults-off, no dev/build/external/new targets or product reverse reachability. No real provider initialization, only public exact selected fixture façade. Build actual selected graph and exact inputs separately after approval.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [main.contract.md](src/main.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [metric.contract.md](../../crates/samueldb-model/src/vector/metric.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md).

**REQ-C545B3F1F45A3E0126D4-R196-01.** vector manifest MUST retain exact normal edge list and isolated source role, no runtime provider selection.

**TEST-C545B3F1F45A3E0126D4-R196-01 (NotRun; verifies REQ-C545B3F1F45A3E0126D4-R196-01).** NotRun: match exact vector binary, normal edges model/model-vec1-l2-pure, types/g1-v, numeric/g1-v, resource/g1-v, error/g1-v, approved Model-family role set and no Query/runtime provider; inject a vector rank/provider path and reject altered cell.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** Search/rank, approximate indexes, external embedding/processor and provider authority held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Owner-approved exact additional Core and Registry direct G1-V fixture-only context dependencies to existing Model, Types, Numeric, Resource and Error selected host manifest; independent default-off example selector only, no provider or live product reverse reachability.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
