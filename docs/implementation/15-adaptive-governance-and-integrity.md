---
document_id: "SDB-DOC-AA624204AA88FD75FF9A"
title: "Adaptive control, lifecycle policy and integrity proofs"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/15-adaptive-governance-and-integrity"
contract_level: 3
design_path: "docs/implementation/15-adaptive-governance-and-integrity.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-AA624204AA88FD75FF9A-F727EBBDC1"]
referenced_requirement_ids: []
prior_document_sha256: "36e79a0d08642c93de249112c0ce828b81f183c348f773d4f83b18b225f5b493"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7834c2275aea7adee2932308ae7227d7614a0cc55bd2c1691f04a5ec730ef9eb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-AA624204AA88FD75FF9A-F727EBBDC1"]}}
---

# Adaptive control, lifecycle policy and integrity proofs

**Revision 059:** [Scoped design refinement](401-r059-adaptive-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](326-r048-adaptive-contract.md); this takes precedence for its named first profiles only.
**Owners:** adaptive/governance/observability. **G3 basic retention and audit; G6 optimizations.**
 
ADI input is windowed redacted signatures, query plan facts, resource counters and safe runtimes; aggregate by authorized tenant/profile, avoid samples of user values. Pipeline Observe→Propose→DryRun→Authorize→Canary→Compare→Accept/Revert. Default advisory only. An actionable plan names diagnostics, change class, expected improvement, actual affected scopes, snapshot/cutover epoch, budgets and precise revert path. For opt-in reversible action candidates, development canaries use injected policy target: at least equivalent exact result checks, no increases to authorization errors, and stop/fallback if error rate/resource threshold is exceeded. Never auto-drop sole valid index backing correctness, alter isolation or precision, rewrite legal hold or implement scope expansion. Deploy larger layout and partition proposals through normal stage/verify/fence protocols.
 
Governance types: Classification(tag ID, policy rev), Residency(allowed destinations verified in copy graph), Retention(rule ID, cutoff, holds, owner), PolicyDecision(cause, constraints, epoch), AuditEvidence(digest, principal scope, operation, answer, receipt). Private rows stay filtered; masks are scoped transforms with authorization. Hold takes priority over purge. Purge is mark→pin analysis→authorized deletion in eligible data/index/archive copies→report residual backup/offline windows. Delete evidence must not re-disclose the row. Audit logs append transactional facts; external signed checkpoint never claims trusted time unless qualified. Merkle leaf hashes domain-separated sorted typed key/version+value digest, internal hashes ordered children with distinct domain separators; specify binary tree with odd node promoted as-is (no duplicated leaf), empty tree hash with distinct domain; bind namespace, frontier and policy to signed root to prevent transplant. Proof API authorizes ancestors/leaves and blinds other data per published proof scope; no cross-tenant dedup via hash equality.
 
## Acceptance
Test false “improvement” from dropped rows/filters, rejected conflict on stale ADI plan, cancel and rollback after canary, hold vs TTL, role revocation, separate backup tombstone residual report, Merkle leaf order and altered epoch/trusted-root comparison.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L1: Adaptive control, lifecycle policy and integrity proofs | Review section |
| Errors | L8: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Testing | L12: Acceptance | Review section |
| Acceptance criteria | L12: Acceptance | Review section |
| Traceability | L10: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-AA624204AA88FD75FF9A-F727EBBDC1 | 12 | evidence_group |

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
| Acceptance evidence | L13–16, Acceptance; L14: Test false “improvement” from dropped rows/filters, rejected conflict on stale ADI plan, cancel and rollback after canary, hold vs TTL, role revocation, separate backup tombstone residual report, Merkle leaf order and altered epoch/trusted-root comparison.; existing IDs TEST-AA624204AA88FD75FF9A-F727EBBDC1 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
