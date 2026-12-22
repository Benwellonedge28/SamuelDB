---
document_id: "SDB-DOC-DBC504A0C66A65B747A5"
title: "Classification, residency and privacy evidence through transfer"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/373-r055-transfer-governance-contract"
contract_level: 3
design_path: "docs/implementation/373-r055-transfer-governance-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F23","F28","F37","F61","F64","F75"]
prior_document_sha256: "5d4054e419b3f11d5af2d6f27d2ce59aa8b0f32c7222f5a59531e05b752b16a1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1badf85d9e3aab1bd2770461adafba59e99354b4feaa9ea5ad3cec585ee8e01b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Classification, residency and privacy evidence through transfer

**Revision 078:** [Export custody and placement](../../crates/samueldb-governance/src/residency.contract.md) apply to derived, staged and relayed data.

**Revision 057:** [Scoped design refinement](385-r057-distributed-policy-contract.md); applies only to the named candidate profiles.

**Revision 055 candidate · F23/F28/F37/F61/F64/F75.** Refines [classification](281-p043-dynamic-data-classification.md), [typed interchange](246-p086-versioned-interchange.md), [geo placement](276-p029-geo-placement-enforcement.md) and [governance evidence](master-subdesigns/M21-governance-evidence.md).

## Labels do not cross by spelling

Require authorized source-label evidence and a pinned approved crosswalk over exact source/destination taxonomy identity/version, classification meaning and destination baseline. Public labels cannot arise from unverified source text. Unmapped meaning can enter restricted quarantine only when that custody/location is allowed, otherwise refuse before admission. Preserve source label evidence and revalidate destination policy at publication; do not downgrade. Fixture source open epoch 2 maps; open epoch 3 without approved mapping never publishes as public, including on retry.

## Check all copy destinations, including staging

Bind CopyPlan to authorized source scope, destination, temporary buffers/spill, staging, relays/backups, artifact classes and custody/placement/classification epochs. Check admissibility before sending body; private staging remains unavailable until current admission receipt plus complete checks. Policy changes stop further dispatch under old plan. Previously copied bytes are residual evidence and not recalled merely by policy or cancellation; reconcile exact locations and cleanup status, never switch regions automatically. Fixture approved final destination with unapproved staging bucket refuses before copy; new policy after partial prior transfer fences access and records cleanup unknown until verified.

## Coverage exactness matters to privacy evidence

A versioned scoped manifest binds expected source/artifact classes and required frontiers, exact evidence receipts and safe public verdict. Missing/stale evidence is unresolved; don't count it as zero or conclude universal deletion. Sign only the exact evidenced coverage and verdict. Member and raw receipt detail have separate authorization. A repeated operation returns immutable prior report; new evidence produces linked successor. Fixture live erasure passes but registered export location is unknown: visible status remains partial, never full deletion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | L19: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L1: Classification, residency and privacy evidence through transfer | Review section |
| Testing | L1: Classification, residency and privacy evidence through transfer | Review section |
| Acceptance criteria | L1: Classification, residency and privacy evidence through transfer | Review section |
| Traceability | L17: Coverage exactness matters to privacy evidence | Review section |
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
