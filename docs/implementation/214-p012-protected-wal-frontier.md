---
document_id: "SDB-DOC-AD82D90B1CA11E34A6D4"
title: "P012: authenticated protected WAL frontier"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/214-p012-protected-wal-frontier"
contract_level: 3
design_path: "docs/implementation/214-p012-protected-wal-frontier.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AD82D90B1CA11E34A6D4-R163-01"]
test_ids: ["TEST-AD82D90B1CA11E34A6D4-R163-01"]
referenced_requirement_ids: ["F11","F22","P012"]
prior_document_sha256: "cdbe5c87037b597d75069ac2d346fe1378f8bbb8bf3ce723a35678be36770003"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "128564562f07dacc25862dfa6034ca8d6d5f82530d71e136c93b00fe0bc255d8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-AD82D90B1CA11E34A6D4-R163-01","test":"TEST-AD82D90B1CA11E34A6D4-R163-01","status":"NotRun"}]
---

# P012: authenticated protected WAL frontier

**F11/F22 candidate over P1R1.** ProtectedFrontier is a canonical typed authenticated proof payload binding StoreID/scope, root-generation and exact expected prior-root digest, writer incarnation/epoch, immutable protected WAL object identity, exact byte and final ordinal boundary, last decision coordinate/digest, and predecessor frontier digest. Exclude the successor root's own digest from its preimage; root commits the frontier digest. No unqualified byte-format assignment: canonical profile registry encodes this independently of private layout and the root carries the reference. CRC is only a corruption screen.

Fence against current external root, stage the complete authenticated WAL batch, verify durability barriers, then conditionally publish successor frontier under the same root decision. Success requires durable bytes and durable matching conditional publication, never WAL flush or root signature alone. Restart verifies authenticated current root and complete required WAL prefix including frame boundary/ordinals plus exact outcome digest. Beyond-frontier bytes are not accepted history; retain/resolve unresolved staging, never resume the former writable key+nonce stream. Root reply lost means scoped UnknownOutcome until authoritative resolution; unavailable current proof or mismatched required prefix refuses live readiness. No stale local root fallback.

Faults: WAL flush before CAS, lost CAS reply, obsolete writer after a new epoch, restored stale signed root, and mismatched encrypted prefix. Require one admitted decision, no duplicated effects and no visibility of staged extra bytes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L5: literal candidate | Review context |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](../../crates/samueldb-recovery/src/protected_authority.contract.md) · [flush.contract.md](../../crates/samueldb-wal/src/flush.contract.md) · [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [204-p011-protected-bootstrap-byte-registry.md](204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md) · [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [169-p1r1-key-registry-and-rotation.md](169-p1r1-key-registry-and-rotation.md) · [171-p1r1-conformance-and-paths.md](171-p1r1-conformance-and-paths.md).

**REQ-AD82D90B1CA11E34A6D4-R163-01.** If the separate protected allocation compatibility profile is approved, protected publication MUST stage exact standalone allocation evidence and qualified durable covered prefix, then conditionally publish exact scoped successor against the current external root and expected writer/key epoch before disclosing ID; advance physical allocation evidence without F/E or a terminal receipt. Lost CAS stays scoped UnknownOutcome until authoritative resolution; a later terminal requires a distinct exact decision under current root and matching original scope.

**TEST-AD82D90B1CA11E34A6D4-R163-01 (NotRun; verifies REQ-AD82D90B1CA11E34A6D4-R163-01).** NotRun: Start external root H=1/F0/E0, stage reserve2, and lose CAS reply. If occupied successor is independently proved H2, allocation is consumed but terminal is still unknown; competing same-prior writer is fenced; no root proof means no ID or write opening.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
