---
document_id: "SDB-DOC-92486236D10FCC07EC21"
title: "P042 · Key-compromise response (KEY-IR1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/280-p042-key-compromise-recovery"
contract_level: 3
design_path: "docs/implementation/280-p042-key-compromise-recovery.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-92486236D10FCC07EC21-F2FAF05352"]
referenced_requirement_ids: ["F22","F28","P042"]
prior_document_sha256: "e9f4347870a04b2a9161b3fc7423130d7a4fb234712a83740ea2bdc2d64b4cb8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "34731fbdc53df01f88e5cd7d3620555139bc4512c9117b51fb99fc4a4db57b23"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-92486236D10FCC07EC21-F2FAF05352"],"verification":["TEST-92486236D10FCC07EC21-F2FAF05352"]}}
---

# P042 · Key-compromise response (KEY-IR1)

**Revision 045 · candidate design, not an implementation.** [F22](features/F22.md) · [F28](features/F28.md) · [Existing owner contract](../../crates/samueldb-security/src/encryption.contract.md).

## Scope, authority and contract

Authorized DeclareCompromised records key, incident evidence digest and current generation, then fences new operations under that key. Inventory live data, replicas, WAL, backups, snapshots, exports and unreachable copies by scope and location. Journal Declared → Contained → Replacing → Verified → Closed, with separate residual-risk outcomes from actual replacement counts. Evaluate wrapping-key exposure for underlying data keys: when exposure is possible, rewrapping alone does not remediate it. Encrypt accessible replacement objects with fresh data keys using the established protected framing, verify both plaintext equivalence and new envelope, then atomically rebind active authority. Track prior ciphertext and external or held copies separately. Failure/cancellation never undoes containment.

## Acceptance evidence

Fixture: one verified live replacement and one offline backup still at risk must not be reported as complete remediation.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope, authority and contract | Review section |
| Ownership | L5: Scope, authority and contract | Review section |
| Does not own | L5: Scope, authority and contract | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L9: Acceptance evidence | Review section |
| Testing | L9: Acceptance evidence | Review section |
| Acceptance criteria | L9: Acceptance evidence | Review section |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-92486236D10FCC07EC21-F2FAF05352 | 9 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–9, Scope, authority and contract; L8: Authorized DeclareCompromised records key, incident evidence digest and current generation, then fences new operations under that key. Inventory live data, replicas, WAL, backups, snapshots, exports and unreachable copies by scope and location. Journal Declared → Contained → Replacing → Verified → Closed, with separate residual-risk outcomes from actual replacement counts. Evaluate wrapping-key exposure for underlying data keys: when exposure is possible, rewrapping alone does not remediate it.  […]; existing IDs TEST-92486236D10FCC07EC21-F2FAF05352 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L10–16, Acceptance evidence; L12: Fixture: one verified live replacement and one offline backup still at risk must not be reported as complete remediation.; existing IDs TEST-92486236D10FCC07EC21-F2FAF05352 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
