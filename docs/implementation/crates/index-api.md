---
document_id: "SDB-DOC-0972EF12C3F3589F3B83"
title: "Implementation contract: samueldb-index-api"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "index-api"
contract_level: 2
design_path: "docs/implementation/crates/index-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["types","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-0972EF12C3F3589F3B83-R153-01","REQ-0972EF12C3F3589F3B83-R153-02"]
test_ids: ["TEST-0972EF12C3F3589F3B83-EFF5EF978D","TEST-0972EF12C3F3589F3B83-R153-01","TEST-0972EF12C3F3589F3B83-R153-02"]
referenced_requirement_ids: ["F18","F46"]
prior_document_sha256: "2e12fadc598878a51a1ea96aad6039bc1d23e3e4ca2431c9f8b24787983853ef"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5747574dd42c095297cdde8c33c4568034dab9a7ab79b8f01d0d7b7417e21179"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"],"dependency":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"],"failure":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"],"verification":["TEST-0972EF12C3F3589F3B83-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-0972EF12C3F3589F3B83-R153-01","test":"TEST-0972EF12C3F3589F3B83-R153-01","status":"NotRun"},{"requirement":"REQ-0972EF12C3F3589F3B83-R153-02","test":"TEST-0972EF12C3F3589F3B83-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-index-api

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex.
**Behavior:** Authorize query elsewhere; expose comparator/snapshot eligibility, stage/build/verify/activate and seeking typed candidates.
**Allowed direct internal dependencies:** [types](types.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F18](../FEATURE-REGISTER.md#f18), [F46](../FEATURE-REGISTER.md#f46).
**Authority contracts:** [07-query-runtime-and-indexes](../07-query-runtime-and-indexes.md).

## Acceptance and failure handling
Build not visible until qualified compare-and-set. Reject stale comparator and unavailable profile.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-index-api/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-index-api/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-index-api/src/index.rs` | **index:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-index-api/src/index_provider.rs` | **index provider:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-index-api/src/index_descriptor.rs` | **index descriptor:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-index-api/src/index_key.rs` | **index key:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-index-api/src/index_scan.rs` | **index scan:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-index-api/src/index_error.rs` | **index error:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L13: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: Implementation contract: samueldb-index-api | Review section |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | L13: literal candidate | Review context |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L13: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L1: Implementation contract: samueldb-index-api | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-0972EF12C3F3589F3B83-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `types`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** IndexPort,IndexDescriptor,ShadowBuild,ActiveIndex.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Build not visible until qualified compare-and-set. Reject stale comparator and unavailable profile.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Build not visible until qualified compare-and-set. Reject stale comparator and unavailable profile.; existing IDs TEST-0972EF12C3F3589F3B83-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

IndexPort, IndexDescriptor, ShadowBuild and ActiveIndex as abstract typed ports; query owner decides visibility and final result.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../07-query-runtime-and-indexes.md) · [lib.contract.md](../../../crates/samueldb-index-api/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-0972EF12C3F3589F3B83-R153-01.** Owner MUST keep provider eligibility evidence distinct from logical result completeness.

**TEST-0972EF12C3F3589F3B83-R153-01 (NotRun; verifies REQ-0972EF12C3F3589F3B83-R153-01).** NotRun — Integration returns full candidate list for cut 80 but one row is revoked; query refinement rejects row, API cannot certify final result.

**REQ-0972EF12C3F3589F3B83-R153-02.** Owner MUST retain prior pinned descriptors through qualified atomic generation switch.

**TEST-0972EF12C3F3589F3B83-R153-02 (NotRun; verifies REQ-0972EF12C3F3589F3B83-R153-02).** NotRun — Build and verify shadow G7, activate against expected G6; prior G6 cursor remains pinned and new admissions use G7 only.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
