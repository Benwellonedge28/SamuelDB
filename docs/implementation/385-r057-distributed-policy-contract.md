---
document_id: "SDB-DOC-16012C3AC015D3DDD14B"
title: "Homogeneous placement classes and exact destination evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/385-r057-distributed-policy-contract"
contract_level: 3
design_path: "docs/implementation/385-r057-distributed-policy-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F23","F28","F32","F77"]
prior_document_sha256: "048a819bdec08dca7d2a9dfcac27be8bf0522a681e1bb45eb9836ef941dd18e6"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "18c9903a9ceb331a7d03aaeab7ecfef466cdfc057127615e300e5b1dcab51064"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Homogeneous placement classes and exact destination evidence

**Revision 057 candidate · F23/F28/F32/F77.** Refines [range reshape](275-p028-shard-split-merge.md), [geo placement](276-p029-geo-placement-enforcement.md), [provider identity](330-r049-platform-qualification-contract.md), and [copy lifecycle](373-r055-transfer-governance-contract.md).

## Region eligibility is a range invariant

First profile pins a homogeneous placement class and stable canonical comparator in each range descriptor. Required write-time classification is checked before prepare; class-invalid writes refuse or require a distinct, authorized migration. Split inherits the same class, including both child ranges and dependencies, under verified current policy. Merge requires identical class and one common current policy epoch after reauthorizing both inputs. A temporary shared destination is not a common class, and sampling endpoint records cannot prove homogeneity. Fixture EastOnly and EastWest both presently permit B, yet merge refuses. Both children of EastOnly remain EastOnly, and a policy revision invalidates replay of old placement evidence.

## Verified copy does not authorize a substituted volume

Bind signed or otherwise admitted destination evidence to authenticated node incarnation, exact attested persistent-volume identity, custody/key domain, current policy generation, canonical range/class, and verified copied frontier and digest. Validate before sending bytes and again at final authority transition. Replacement volume, new incarnation or lost qualification cannot borrow the earlier receipt; keep staged state scoped and private, fall back only to retaining current old authority while allowed, and require new evidence for any new copy. A stage whose custody is unknown is reported as unresolved, not physically erased. Fixture B's verified volume is replaced with same name but different custody. Do not publish cutover or send to the replacement; old authority remains while permitted.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L11: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L5: Region eligibility is a range invariant | Review section |
| Dependencies | L7: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L1: Homogeneous placement classes and exact destination evidence | Review section |
| Testing | L1: Homogeneous placement classes and exact destination evidence | Review section |
| Acceptance criteria | L1: Homogeneous placement classes and exact destination evidence | Review section |
| Traceability | L7: literal candidate | Review context |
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
