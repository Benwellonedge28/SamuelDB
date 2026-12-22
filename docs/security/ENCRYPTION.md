---
document_id: "SDB-DOC-74CB6B66632004EFFEBA"
title: "Encryption"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/security/ENCRYPTION"
contract_level: 1
design_path: "docs/security/ENCRYPTION.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-74CB6B66632004EFFEBA-4421DB0FF9","REQ-74CB6B66632004EFFEBA-CC14086A9F","REQ-74CB6B66632004EFFEBA-R163-01"]
test_ids: ["TEST-74CB6B66632004EFFEBA-3E27B86423","TEST-74CB6B66632004EFFEBA-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "6c6b3cce5563222df7808b9b20f74dfc42f777539417bc48880580fcff39fc48"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "755d13324a84325d044fb1ef10832dc90c07bb6359d9d844e50227cbfc7198a6"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-74CB6B66632004EFFEBA-4421DB0FF9","REQ-74CB6B66632004EFFEBA-CC14086A9F"],"verification":["TEST-74CB6B66632004EFFEBA-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-74CB6B66632004EFFEBA-R163-01","test":"TEST-74CB6B66632004EFFEBA-R163-01","status":"NotRun"}]
---

# Encryption

**Status:** proposed design.

## Design decision
Use reviewed AEAD at rest and approved transport protection. Authenticate context, purpose, incarnation and record boundaries.

## Operational contract
Key/nonce uniqueness is required; reject incompatible format and authenticate before interpretation. CRC cannot substitute for authentication.

## Acceptance evidence
Rotate keys during crash, corrupt tags and transplant frames across tenants; never disclose plaintext in diagnostics.

[Parent subsystem contract](../design/10-security-governance.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | L12: literal candidate | Review context |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L9: literal candidate | Review context |
| Reliability | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L9: literal candidate | Review context |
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
| REQ-74CB6B66632004EFFEBA-4421DB0FF9 | 5 | requirement_group |
| REQ-74CB6B66632004EFFEBA-CC14086A9F | 8 | requirement_group |
| TEST-74CB6B66632004EFFEBA-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Use reviewed AEAD at rest and approved transport protection. Authenticate context, purpose, incarnation and record boundaries.; existing IDs REQ-74CB6B66632004EFFEBA-4421DB0FF9, REQ-74CB6B66632004EFFEBA-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Rotate keys during crash, corrupt tags and transplant frames across tenants; never disclose plaintext in diagnostics.; existing IDs TEST-74CB6B66632004EFFEBA-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-74CB6B66632004EFFEBA-4421DB0FF9, REQ-74CB6B66632004EFFEBA-CC14086A9F and existing verification identifiers TEST-74CB6B66632004EFFEBA-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected claims require the scoped provider/current authority, independent evidence and approved exact profile selection. Unkeyed structural verification, process custody and synthetic D1C-ID1 safety properties cannot be advertised together without a separately authorized proof.

Controlling design references: [168-p1r1-protected-object-format.md](../implementation/168-p1r1-protected-object-format.md) · [204-p011-protected-bootstrap-byte-registry.md](../implementation/204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](../implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../implementation/354-r052-protected-custody-evidence.md).

**REQ-74CB6B66632004EFFEBA-R163-01.** Documentation and capability reporting MUST keep synthetic durable allocation separate from protected coverage; no production/support or combined crypto guarantee from documentary tests.

**TEST-74CB6B66632004EFFEBA-R163-01 (NotRun; verifies REQ-74CB6B66632004EFFEBA-R163-01).** NotRun: Given mode3 format fixtures passed but no independent protection/provider qualification, capability remains unqualified; no promotion or writing permitted.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
