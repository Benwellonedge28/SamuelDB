---
document_id: "SDB-DOC-05D017D7939797DD3860"
title: "Key Management"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/security/KEY_MANAGEMENT"
contract_level: 1
design_path: "docs/security/KEY_MANAGEMENT.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-05D017D7939797DD3860-4421DB0FF9","REQ-05D017D7939797DD3860-CC14086A9F","REQ-05D017D7939797DD3860-R163-01"]
test_ids: ["TEST-05D017D7939797DD3860-3E27B86423","TEST-05D017D7939797DD3860-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "68eef461504339d87fffe68fbc36e35da3a938435f042ef5fe1a8f0603c39a63"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e31e1430cd11f40705209a9d686849923ea0a60d09b50d2666ba9844256a845e"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-05D017D7939797DD3860-4421DB0FF9","REQ-05D017D7939797DD3860-CC14086A9F"],"verification":["TEST-05D017D7939797DD3860-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-05D017D7939797DD3860-R163-01","test":"TEST-05D017D7939797DD3860-R163-01","status":"NotRun"}]
---

# Key Management

**Status:** proposed design.

## Design decision
Use versioned wrapped data keys with audited custodians, delegated rotation and recovery procedures.

## Operational contract
Clients cannot select arbitrary key refs. Restore qualifies key availability, creates fresh writer incarnation and never reuses nonce namespace.

## Acceptance evidence
Restore with expired/missing/retired keys and interrupt a rewrap; ensure scoped decrypt during transition only.

[Parent subsystem contract](../design/10-security-governance.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | L9: literal candidate | Review context |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L6: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L5: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-05D017D7939797DD3860-4421DB0FF9 | 5 | requirement_group |
| REQ-05D017D7939797DD3860-CC14086A9F | 8 | requirement_group |
| TEST-05D017D7939797DD3860-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Use versioned wrapped data keys with audited custodians, delegated rotation and recovery procedures.; existing IDs REQ-05D017D7939797DD3860-4421DB0FF9, REQ-05D017D7939797DD3860-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Restore with expired/missing/retired keys and interrupt a rewrap; ensure scoped decrypt during transition only.; existing IDs TEST-05D017D7939797DD3860-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-05D017D7939797DD3860-4421DB0FF9, REQ-05D017D7939797DD3860-CC14086A9F and existing verification identifiers TEST-05D017D7939797DD3860-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Existing P1R1 profile only. This clarifies operational custody, not algorithms, protected-format codes, dependencies, authority selection, strong-ID interoperability or activation.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../implementation/169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../implementation/354-r052-protected-custody-evidence.md).

**REQ-05D017D7939797DD3860-R163-01.** The operations view MUST distinguish staged, qualified, draining/quarantined, retired, destroy pending, and provider-proven terminal destruction, without granting authority or claiming erasure of independent copies.

**TEST-05D017D7939797DD3860-R163-01 (NotRun; verifies REQ-05D017D7939797DD3860-R163-01).** NotRun: Return a synthetic provider timeout after a destroy request under an existing approved run; report pending/unknown, preserve holds, and neither claim erased nor initiate a replacement request.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
