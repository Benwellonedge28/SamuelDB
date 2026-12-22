---
document_id: "SDB-DOC-08D9358B6F143E7DC656"
title: "P029 · Geo-placement enforcement (DIST-PLACE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/276-p029-geo-placement-enforcement"
contract_level: 3
design_path: "docs/implementation/276-p029-geo-placement-enforcement.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-08D9358B6F143E7DC656-881FD940F9"]
referenced_requirement_ids: ["F28","F32","P029"]
prior_document_sha256: "c409d016b5d1249456cc458d99303471822b93a1d9ceb04549c7c8c2c88c0cd2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a2db015f7b7a5b2b07830f3387ff2e783135fe89d3dd8755218fabdde938a86e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-08D9358B6F143E7DC656-881FD940F9"],"verification":["TEST-08D9358B6F143E7DC656-881FD940F9"]}}
---

# P029 · Geo-placement enforcement (DIST-PLACE1)

**Revision 057:** [Scoped design refinement](385-r057-distributed-policy-contract.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](373-r055-transfer-governance-contract.md); applies only to the named candidate profiles.

**Revision 049:** [Scoped design refinement](334-r049-replication-recovery-evidence.md); this takes precedence for its named first profiles only.

**Revision 045 · candidate design, not an implementation.** [F28](features/F28.md) · [F32](features/F32.md) · [Existing owner contract](../../crates/samueldb-governance/src/residency.contract.md).

## Scope, authority and contract

An authenticated placement decision binds current policy generation, object, artifact class, eligible region/fault-domain identity and key domain. Verify before transmission or allocation at any persistent intermediary, covering base bytes, WAL, indexes, backups, spills and staging. Promotion requires normal quorum, applied frontier and fresh authorized placement. Journal destination verification, authority transfer and retirement. A new prohibition fences affected read/write and copy paths at activation; legacy copies awaiting purge are tracked separately and neither a logical fence nor cancellation certifies physical compliance. Recover by rechecking current policy before continuing any transfer.

## Acceptance evidence

Fixture: voters A/B/C are eligible and D is not. Isolate A and C from B. B cannot promote alone and sends no WAL to D; restoring eligible B–C quorum can resume under the same policy.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Scope, authority and contract | Review section |
| Ownership | L11: Scope, authority and contract | Review section |
| Does not own | L11: Scope, authority and contract | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L13: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L19: literal candidate | Review context |
| Observability | L15: Acceptance evidence | Review section |
| Testing | L15: Acceptance evidence | Review section |
| Acceptance criteria | L15: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-08D9358B6F143E7DC656-881FD940F9 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L12–15, Scope, authority and contract; L14: An authenticated placement decision binds current policy generation, object, artifact class, eligible region/fault-domain identity and key domain. Verify before transmission or allocation at any persistent intermediary, covering base bytes, WAL, indexes, backups, spills and staging. Promotion requires normal quorum, applied frontier and fresh authorized placement. Journal destination verification, authority transfer and retirement. A new prohibition fences affected read/write and copy paths at a […]; existing IDs TEST-08D9358B6F143E7DC656-881FD940F9 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–22, Acceptance evidence; L18: Fixture: voters A/B/C are eligible and D is not. Isolate A and C from B. B cannot promote alone and sends no WAL to D; restoring eligible B–C quorum can resume under the same policy.; existing IDs TEST-08D9358B6F143E7DC656-881FD940F9 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
