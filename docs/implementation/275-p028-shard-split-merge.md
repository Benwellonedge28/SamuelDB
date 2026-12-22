---
document_id: "SDB-DOC-074825D2C387528EEF5A"
title: "P028 · Shard split or merge cutover (DIST-RANGE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/275-p028-shard-split-merge"
contract_level: 3
design_path: "docs/implementation/275-p028-shard-split-merge.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-074825D2C387528EEF5A-29125E7532"]
referenced_requirement_ids: ["F32","F33","P028"]
prior_document_sha256: "781f2f394299417cb5dcd2c1b143419e5ca8fad651eea1c95c5f22de8836cba0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3330188a9ceddec679e962970e9f12aff1078ff7aa1e446f76dfc6aba793b3e0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-074825D2C387528EEF5A-29125E7532"],"verification":["TEST-074825D2C387528EEF5A-29125E7532"]}}
---

# P028 · Shard split or merge cutover (DIST-RANGE1)

**Revision 077:** [Per-source convergence](../../crates/samueldb-distributed/src/rebalance.contract.md) verifies separate source frontiers and [authenticated no-effect spans](../../crates/samueldb-replication/src/stream.contract.md) before topology publication.

**Revision 057:** [Scoped design refinement](382-r057-cross-shard-transaction-contract.md); applies only to the named candidate profiles.

**Revision 053:** [Scoped design refinement](360-r053-distributed-depth-contract.md); applies only to the named candidate profiles.

**Revision 046 refinement:** [Exact scoped decision](311-distributed-and-science-evidence-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F32](features/F32.md) · [F33](features/F33.md) · [Existing owner contract](../../crates/samueldb-distributed/src/rebalance.contract.md).

## Scope, authority and contract

PlanReshape compares source generations and defines canonical half-open replacement coverage. Merge requires adjacent inputs in the same table, placement class and compatibility epoch. Journal Planned → Copying → CatchingUp → Fenced → Published → Retired. Copy frontier F and protected history, tombstones, index/constraint state and durable receipts; apply later changes in order and verify coverage through a final write fence. Settle existing prepares through transaction authority before atomic catalog publication of new maps and owner generations. Destinations reject prepublication writes and former owners reject postpublication writes. Pin old reader history or explicitly invalidate resumptions. Before publication cancellation may clean staging and restore admission after confirming no publication; after publication reversal is a new plan.

## Acceptance evidence

Fixture: split [0,100) at 50, crash after publication. Recovery routes 49 left and 50 right, returns prior idempotent receipts and never reopens the obsolete writer.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Scope, authority and contract | Review section |
| Ownership | L13: Scope, authority and contract | Review section |
| Does not own | L13: Scope, authority and contract | Review section |
| Requirements | L21: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L21: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | L19: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Observability | L17: Acceptance evidence | Review section |
| Testing | L17: Acceptance evidence | Review section |
| Acceptance criteria | L17: Acceptance evidence | Review section |
| Traceability | L15: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-074825D2C387528EEF5A-29125E7532 | 17 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L14–17, Scope, authority and contract; L16: PlanReshape compares source generations and defines canonical half-open replacement coverage. Merge requires adjacent inputs in the same table, placement class and compatibility epoch. Journal Planned → Copying → CatchingUp → Fenced → Published → Retired. Copy frontier F and protected history, tombstones, index/constraint state and durable receipts; apply later changes in order and verify coverage through a final write fence. Settle existing prepares through transaction authority before atomic c […]; existing IDs TEST-074825D2C387528EEF5A-29125E7532 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L18–24, Acceptance evidence; L20: Fixture: split [0,100) at 50, crash after publication. Recovery routes 49 left and 50 right, returns prior idempotent receipts and never reopens the obsolete writer.; existing IDs TEST-074825D2C387528EEF5A-29125E7532 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
