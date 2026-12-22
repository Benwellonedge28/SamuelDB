---
document_id: "SDB-DOC-7CBD98A05CB08CA152D6"
title: "Implementation contract: samueldb-testkit"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-assessed"
component: "testkit"
contract_level: 2
design_path: "docs/implementation/crates/testkit.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","platform","resource","storage-memory","types","numeric","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-7CBD98A05CB08CA152D6-R154-01","REQ-7CBD98A05CB08CA152D6-R154-02"]
test_ids: ["TEST-7CBD98A05CB08CA152D6-EFF5EF978D","TEST-7CBD98A05CB08CA152D6-R154-01","TEST-7CBD98A05CB08CA152D6-R154-02"]
referenced_requirement_ids: ["F56"]
prior_document_sha256: "0a20a98a680b274c7e0a988726d3247a9faa6705297ee50f7d11b836e9a22337"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bff476f913c63a8e0d1a2c3170649af9a95435bb7938557beba495f4a0daf41f"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-7CBD98A05CB08CA152D6-EFF5EF978D"],"dependency":["TEST-7CBD98A05CB08CA152D6-EFF5EF978D"],"failure":["TEST-7CBD98A05CB08CA152D6-EFF5EF978D"],"verification":["TEST-7CBD98A05CB08CA152D6-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-7CBD98A05CB08CA152D6-R154-01","test":"TEST-7CBD98A05CB08CA152D6-R154-01","status":"NotRun"},{"requirement":"REQ-7CBD98A05CB08CA152D6-R154-02","test":"TEST-7CBD98A05CB08CA152D6-R154-02","status":"NotRun"}]
---

# Implementation contract: samueldb-testkit

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Seed,Schedule,Oracle,FaultPoint,FixtureReport.
**Behavior:** Inject deterministic clocks, scheduler, faults and independent oracle. Test-only dependency in production shapes.
**Allowed direct internal dependencies:** [core](core.md), [platform](platform.md), [resource](resource.md), [storage-memory](storage-memory.md), [types](types.md), [numeric](numeric.md), [error](error.md).
**Feature work:** [F56](../FEATURE-REGISTER.md#f56).
**Authority contracts:** [18-conformance-and-implementation-order](../18-conformance-and-implementation-order.md).

## Acceptance and failure handling
Fail a deliberately bad modeled path, report seeds and artifact digest; never manufacture skipped-pass evidence.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-testkit/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-testkit/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-testkit/src/fixtures.rs` | **fixtures:** Build repeatable test inputs and expected semantic outcomes for the named module under injected providers, clocks and scope. | Test a positive case and a conflicting/denied/failing case. Persist seed, expected result and why skips are excluded. |
| `crates/samueldb-testkit/src/database.rs` | **database:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-testkit/src/transactions.rs` | **transactions:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-testkit/src/storage.rs` | **storage:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-testkit/src/recovery.rs` | **recovery:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-testkit/src/fault_injection.rs` | **fault injection:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-testkit/src/property.rs` | **property:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L7: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L13: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: Implementation contract: samueldb-testkit | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-7CBD98A05CB08CA152D6-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `platform`, `resource`, `storage-memory`, `types`, `numeric`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Seed,Schedule,Oracle,FaultPoint,FixtureReport.; existing IDs TEST-7CBD98A05CB08CA152D6-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Seed,Schedule,Oracle,FaultPoint,FixtureReport.; existing IDs TEST-7CBD98A05CB08CA152D6-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Fail a deliberately bad modeled path, report seeds and artifact digest; never manufacture skipped-pass evidence.; existing IDs TEST-7CBD98A05CB08CA152D6-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Fail a deliberately bad modeled path, report seeds and artifact digest; never manufacture skipped-pass evidence.; existing IDs TEST-7CBD98A05CB08CA152D6-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Seed, Schedule, Oracle, FaultPoint, FixtureReport → test evidence input to release owner. Design boundary, not a verified Rust API.

Controlling and related design paths: [core.md](core.md) · [18-conformance-and-implementation-order.md](../18-conformance-and-implementation-order.md) · [platform.md](platform.md) · [resource.md](resource.md) · [storage-memory.md](storage-memory.md) · [types.md](types.md) · [numeric.md](numeric.md).

### Normative behaviour and paired acceptance

**REQ-7CBD98A05CB08CA152D6-R154-01.** MUST preserve independent expected evidence and exact scheduled attempt

**TEST-7CBD98A05CB08CA152D6-R154-01 (NotRun; verifies REQ-7CBD98A05CB08CA152D6-R154-01).** Same fixture label with changed expected digest and wrong attempt hook refuses case qualification. (NotRun).

**REQ-7CBD98A05CB08CA152D6-R154-02.** MUST keep Pass/Fail/NotRun/Blocked distinct with selected profile identity

**TEST-7CBD98A05CB08CA152D6-R154-02 (NotRun; verifies REQ-7CBD98A05CB08CA152D6-R154-02).** Two tests pass, one skipped because provider unavailable; aggregate cannot qualify exact release profile, nor authorize deployed runtime. (NotRun).

### Applicability and remaining decisions

Test-only authority, no runtime decisions. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
