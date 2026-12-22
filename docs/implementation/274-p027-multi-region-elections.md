---
document_id: "SDB-DOC-8E272FF12B14080FFF50"
title: "P027 · Multi-region elections (DIST-MEMBER1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/274-p027-multi-region-elections"
contract_level: 3
design_path: "docs/implementation/274-p027-multi-region-elections.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-8E272FF12B14080FFF50-EF2CBE70A6"]
referenced_requirement_ids: ["F29","F30","P027"]
prior_document_sha256: "58b537ccc887121f503986c3c1e8ae5e11113f9485497b316a754c4f268c0111"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4c21fd0e4dd13a1190602871262ae5d72fa14c6e6f0a182d6c99689fc9801b75"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-8E272FF12B14080FFF50-EF2CBE70A6"],"verification":["TEST-8E272FF12B14080FFF50-EF2CBE70A6"]}}
---

# P027 · Multi-region elections (DIST-MEMBER1)

**Revision 078:** [Membership transition identity](../../crates/samueldb-cluster/src/membership.contract.md) and [quorum acknowledgements](../../crates/samueldb-replication/src/acknowledgement.contract.md) reject stale/duplicate evidence.

**Revision 047:** [Scoped design refinement](315-r047-transaction-recovery-contract.md); this takes precedence for its named first profiles only.

**Revision 045 · candidate design, not an implementation.** [F29](features/F29.md) · [F30](features/F30.md) · [Existing owner contract](../../crates/samueldb-cluster/src/membership.contract.md).

## Scope, authority and contract

Persist term and vote before replies; authenticated eligible voters in the proposed fault domains vote once per term and reject a stale candidate log by term/index. Geo preferences adjust election scheduling only, not quorum. A leader establishes a current-term commit; a strong read uses quorum confirmation for current term/configuration followed by the local apply fence. New replicas first join as qualified learners with verified catchup and placement. A joint configuration requires separate majorities of old and new voters; after the joint entry commits, the final entry commits under the new configuration and fences prior leaders as specified in the R047 refinement. Cancellation after joint commitment returns a durable in-progress result and recovery resumes by authoritative log position.

## Acceptance evidence

Fixture: old {A,B,C}, new {B,C,D}. A+B or C+D alone cannot commit the joint entry; B+C can. After final commitment recovery cannot restore A's eligibility. Reference: [Raft extended paper](https://raft.github.io/raft.pdf).

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Scope, authority and contract | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L17: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8E272FF12B14080FFF50-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: Persist term and vote before replies; authenticated eligible voters in the proposed fault domains vote once per term and reject a stale candidate log by term/index. Geo preferences adjust election scheduling only, not quorum. A leader establishes a current-term commit; a strong read uses quorum confirmation for current term/configuration followed by the local apply fence. New replicas first join as qualified learners with verified catchup and placement. A joint configuration requires separate ma […]; existing IDs TEST-8E272FF12B14080FFF50-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: old {A,B,C}, new {B,C,D}. A+B or C+D alone cannot commit the joint entry; B+C can. After final commitment recovery cannot restore A's eligibility. Reference: [Raft extended paper](https://raft.github.io/raft.pdf).; existing IDs TEST-8E272FF12B14080FFF50-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
