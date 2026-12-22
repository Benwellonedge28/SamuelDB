---
document_id: "SDB-DOC-8CEC533D532068FE460E"
title: "OFF1: bounded reconnect and reconciliation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/201-offline-bounded-reconnect"
contract_level: 3
design_path: "docs/implementation/201-offline-bounded-reconnect.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F34"]
prior_document_sha256: "29a6860e4c6562de388cbd7c4bdc73d8d9fe6ec4606486b900d7502bcf0f5663"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6f1b84c0d68afcb127c13ec27c656bde43253352836f12eb0a49ed0842ee23dd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# OFF1: bounded reconnect and reconciliation

**Revision 058:** [Scoped design refinement](390-r058-offline-settlement-contract.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](323-r048-offline-change-contract.md); this takes precedence for its named first profiles only.

Authenticate exact tenant, enrolled device/incarnation and qualified replica/destination. Negotiate policy/schema/profile compatibility; verify origin chain and last confirmed destination disposition. W1 upload acknowledgement or stream credit is not commit proof and F34 cursors do not accept changes. Admit one ordered origin sequence at a time under one destination authority, no cross-device global ordering guarantee.

Resolve earlier scoped identity/digest outcomes before proposing new effects; unknown remains Unknown. Validate sequence, original bytes, base, dependencies and current rights. Missing predecessor or schema mismatch requires bounded repair, resnapshot or explicit stop, not rewriting old history. Stage candidates against authoritative types and versions. If unchanged and admitted, submit through existing transaction. Changed base returns typed Conflict unless the operation is independently qualified for deterministic, authorization-preserving merge; default refuses automatic merge. No last-writer-wins, guessed exact accounting/identity merge, or treating app time as authority. Authorized manual resolution is a new operation linked to the old one, not a revision of old evidence.

Publish effect or explicit terminal disposition with exact destination proof and operation identity/digest. Atomic groups are all-or-none; independent entries may have mixed terminal outcomes if declared, dependents wait or report blocked. Advance origin acknowledgement prefix only across contiguous terminal dispositions under current access, never on transport upload. Resource exhaustion may pause with verified progress, preserving pending entries. Unknown response resolves under current scope, not resubmits with new identity.

Test disconnected after authority commit and no duplicate on reconnect; missing predecessor, digest divergence and concurrent base edit; revocation after staging prevents new effect; arrival reorder and duplication preserves one per-device acknowledged contiguous prefix. No test implies global consistency while disconnected.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L9: literal candidate | Review context |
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
