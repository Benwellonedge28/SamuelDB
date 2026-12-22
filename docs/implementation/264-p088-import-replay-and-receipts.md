---
document_id: "SDB-DOC-C27E58E34931DFD06776"
title: "P088: import idempotency and scoped receipts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/264-p088-import-replay-and-receipts"
contract_level: 3
design_path: "docs/implementation/264-p088-import-replay-and-receipts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F36","P088"]
prior_document_sha256: "cb97cac1e1f150f7933e4c8347f81a3e6582a2dc4fa885cd9fe224fa70c90afb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d1b1aa324d3cb9ce98058552b2af0d5e03c0bc7318b70446d01a95efa14db0cd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P088: import idempotency and scoped receipts

**Revision 087:** [Migration and ingest handoff](418-r087-portability-operations-implementation-handoff.md#root) separates private source validation, cutover, and exact receipt resolution.

**Revision 073:** [Strict source ranges](../../crates/samueldb-ingestion/src/source.contract.md), [validation](../../crates/samueldb-ingestion/src/validation.contract.md) and [atomic range receipts](../../crates/samueldb-transaction/src/job_receipts.contract.md) qualify restart without offset guessing or count-only completion.

**Revision 052:** [Scoped design refinement](353-r052-durable-client-compatibility.md); applies only to the named first profiles.

**Revision 049:** [Scoped design refinement](332-r049-provenance-and-incident-contract.md); this takes precedence for its named first profiles only.

**F36 candidate.** Allocate durable import identity (target store, tenant, importer namespace, scoped idempotency key) bound to exact manifest digest, mapping version, target schema epoch and publication mode. Reuse may resolve exact admitted intent; mismatched mapping/mode/data conflicts. Persist canonical accepted staged ranges by exact offset/length/digest; overlapping different proofs refuse, exact matching replay returns prior stage evidence. Seal requires complete verified coverage and fresh authorized scope. No out-of-band resume from a guessed byte position.

Atomic mode commits rows and terminal receipt together. Separately qualified checkpointed mode commits exact range and its receipt per decision; terminal references verified ordered ranges, not a fictional rollback boundary. Refuse missing required range, stale schema or revoked permission. Unknown commit resolves original identity under current scoped receipt rights. After receipt expiration, generation/history fence prevents old import treated as fresh. Preserve one outcome despite concurrent finalizers.

Fixtures: crash after commit before reply, changed mapping, duplicate exact bytes and byte conflict, missing range at seal, revoked target between staging and publish. Staging success does not imply applied data.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: P088: import idempotency and scoped receipts | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L1: P088: import idempotency and scoped receipts | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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
