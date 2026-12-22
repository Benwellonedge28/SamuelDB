---
document_id: "SDB-DOC-27F5FA6CD625E7E31B48"
title: "Dependency Policy"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "security/DEPENDENCY_POLICY"
contract_level: 1
design_path: "security/DEPENDENCY_POLICY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-27F5FA6CD625E7E31B48-1DCB045336","REQ-27F5FA6CD625E7E31B48-E1F83332EB"]
test_ids: ["TEST-27F5FA6CD625E7E31B48-F30C2682E7"]
referenced_requirement_ids: []
prior_document_sha256: "f7f6faf45ec58e8146d80302434fde71ce0a9e612d21c678283567f482213e08"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0ce7e1e5bfe93b9b29853a30db1c12822c22291eafe8bfc12fa645755a5cf752"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-27F5FA6CD625E7E31B48-1DCB045336","REQ-27F5FA6CD625E7E31B48-E1F83332EB"],"dependency":["REQ-27F5FA6CD625E7E31B48-1DCB045336"],"verification":["TEST-27F5FA6CD625E7E31B48-F30C2682E7"]}}
---

# Dependency Policy

> **Revision 009 — [Safe Rust only](../docs/implementation/52-safe-rust-and-contract-governance.md).** Reject unsafe/FFI/shims and transitive native libraries regardless of isolation; standard safe platform API is a distinct trust boundary, not custom shim approval.


**Status:** proposed design.

## Design decision
Use native Rust core, reviewed dependencies and a pinned lock where feasible. Keep candidate libraries distinct from approved dependencies.

## Operational contract
Review maintenance, license, Safe Rust source/provenance and transitive reach. Unapproved unsafe/native linkage is prohibited even in optional adapters; unavailable compliant profiles remain disabled.

## Acceptance evidence
Generate auditable dependency graph, confirm deliberate feature opt-ins, and justify exceptions.

[Parent subsystem contract](../docs/design/15-quality-release.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L8: Design decision | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L17: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: Dependency Policy | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Dependency Policy | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L3: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L12: literal candidate | Review context |
| Configuration | L1: Dependency Policy | Review section |
| Observability | L14: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L1: Dependency Policy | Review section |
| Testing | L14: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L14: Acceptance evidence | Review section |
| Traceability | L12: literal candidate | Review context |
| Design decisions | L8: Design decision | Review section |
| Risks | L3: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L3: literal candidate | Review context |
| Revision history | L3: literal candidate | Review context |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-27F5FA6CD625E7E31B48-1DCB045336 | 8 | requirement_group |
| REQ-27F5FA6CD625E7E31B48-E1F83332EB | 11 | requirement_group |
| TEST-27F5FA6CD625E7E31B48-F30C2682E7 | 14 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L9–11, Design decision; L10: Use native Rust core, reviewed dependencies and a pinned lock where feasible. Keep candidate libraries distinct from approved dependencies.; existing IDs REQ-27F5FA6CD625E7E31B48-1DCB045336, REQ-27F5FA6CD625E7E31B48-E1F83332EB | Review applicability and completeness |
| Ownership/dependency | L2–8, Dependency Policy; L4: > **Revision 009 — [Safe Rust only](../docs/implementation/52-safe-rust-and-contract-governance.md).** Reject unsafe/FFI/shims and transitive native libraries regardless of isolation; standard safe platform API is a distinct trust boundary, not custom shim approval.; existing IDs REQ-27F5FA6CD625E7E31B48-1DCB045336 | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L15–20, Acceptance evidence; L16: Generate auditable dependency graph, confirm deliberate feature opt-ins, and justify exceptions.; existing IDs TEST-27F5FA6CD625E7E31B48-F30C2682E7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-27F5FA6CD625E7E31B48-1DCB045336, REQ-27F5FA6CD625E7E31B48-E1F83332EB and existing verification identifiers TEST-27F5FA6CD625E7E31B48-F30C2682E7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
