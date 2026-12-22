---
document_id: "SDB-DOC-8777F3E00720A5514A7B"
title: "P024 · Savepoint resource release (SAVE-RES1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/271-p024-savepoint-resource-release"
contract_level: 3
design_path: "docs/implementation/271-p024-savepoint-resource-release.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-8777F3E00720A5514A7B-EF2CBE70A6"]
referenced_requirement_ids: ["F02","F12","F76","P024"]
prior_document_sha256: "4bb0b83147e1cc1f53bc3b1201a9714ad3a73855a50c51590006c7dbbf124bd3"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e7b2a55d1ff5aa5a82d8f5f2fd3453583e599b39bdeffb7de59fd508897a17f6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-8777F3E00720A5514A7B-EF2CBE70A6"],"verification":["TEST-8777F3E00720A5514A7B-EF2CBE70A6"]}}
---

# P024 · Savepoint resource release (SAVE-RES1)

**Revision 081:** [Savepoint ownership](../../crates/samueldb-transaction/src/savepoint.contract.md) makes resource lifetime and rollback ownership explicit.

**Revision 052:** [Scoped design refinement](352-r052-transaction-decision-fences.md); applies only to the named first profiles.

**Revision 045 · candidate design, not an implementation.** [F02](features/F02.md) · [F12](features/F12.md) · [F76](features/F76.md) · [Existing owner contract](../../crates/samueldb-transaction/src/savepoint.contract.md).

## Scope, authority and contract

CreateSavepoint records transaction incarnation, live ancestor identity, statement ordinal, and high-water marks for reversible writes, memory/spill leases, cursor handles and eligible post-savepoint locks. RollbackTo validates the same active incarnation, discards descendant savepoints and restores the target overlay while keeping the target reusable. Retain serializable read/predicate evidence and any lock backing surviving state; release only exclusively descendant resources with no surviving reachability, after aborting dependent cursors. ReleaseSavepoint removes the marker but transfers live ownership to its parent. A sealed transaction, durable prepare or terminal decision cannot roll back via savepoint; return the known outcome or reject the operation. Lost cleanup is reconciled against the scoped allocator ledger, not counted as released twice.

## Acceptance evidence

Fixture: child obtains spill S, writes a row and reads a predicate; rollback removes S and the write, but serialization still validates the observed predicate.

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
| Resource safety | L1: P024 · Savepoint resource release (SAVE-RES1) | Review section |
| Security | L17: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L17: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | L1: P024 · Savepoint resource release (SAVE-RES1) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8777F3E00720A5514A7B-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: CreateSavepoint records transaction incarnation, live ancestor identity, statement ordinal, and high-water marks for reversible writes, memory/spill leases, cursor handles and eligible post-savepoint locks. RollbackTo validates the same active incarnation, discards descendant savepoints and restores the target overlay while keeping the target reusable. Retain serializable read/predicate evidence and any lock backing surviving state; release only exclusively descendant resources with no surviving […]; existing IDs TEST-8777F3E00720A5514A7B-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: child obtains spill S, writes a row and reads a predicate; rollback removes S and the write, but serialization still validates the observed predicate.; existing IDs TEST-8777F3E00720A5514A7B-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
