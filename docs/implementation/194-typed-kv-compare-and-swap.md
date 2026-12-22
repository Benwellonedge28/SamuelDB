---
document_id: "SDB-DOC-87929B17919ABAFFE638"
title: "KV-CAS1: typed compare-and-swap and commit receipts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/194-typed-kv-compare-and-swap"
contract_level: 3
design_path: "docs/implementation/194-typed-kv-compare-and-swap.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F16"]
prior_document_sha256: "6664a491a8a2774be28adace2760508cee28097a4323fbe8f7e954cb057076e5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fb6ccb8baa3e0bc072f448190d48edccb0763918f0743d6b491da18b1f55b55f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# KV-CAS1: typed compare-and-swap and commit receipts

**Revision 054:** [Scoped design refinement](366-r054-model-authority-contract.md); applies only to the named candidate profiles.

**Proposed F16 local profile extending the SDL-K1 design.** Start with typed API; no SDL grammar change in this tranche. Bind registered namespace, key comparator, separate value equality and descriptor revision. States are Missing and Present(value,revision), distinct from Present(Null,revision). Expected condition is ExpectMissing, ExpectRevision(r), or qualified ExpectValue(v); intended effect is typed Put(v) or Delete. Revision expectations detect ABA; value equality does not. Missing uses a private observed logical key version, including covered tombstone lineage or qualified absence witness.

Read at qualified transaction cut. Revalidate observed key version/absence, condition, namespace/schema, authorization and routing fence at the serialized write boundary. A false **stable** condition produces ConditionNotMet, not a write. A concurrently changed known observation produces conflict/authorized retry under existing transaction policy, never blind overwrite. A delete of stable absent key with an admitted matching predicate produces a scoped no-mutation disposition, without inventing a fresh visible cell version. Record a qualified durable no-mutation receipt through ordinary authority when that guarantee is advertised. Do not confound resource failure, denied observation and condition false.

Publish effect (if any), resulting revision and scoped outcome atomically. Retry exact operation ID and canonical digest against original authoritative decision, with independent current receipt rights. Same key/different canonical request refuses. ConditionNotMet does not disclose value or existence beyond admitted observation rights; requests without those rights must be refused in this initial profile. OutcomeUnknown triggers receipt resolution, never silent new identity.

Acceptance: ExpectMissing cannot match Present(Null), and ExpectValue(Null) cannot match Missing. Two ExpectMissing concurrent inserts permit at most one effect. A→B→A invalidates stale revision despite equal value. Lost response resolves one commit; stale routing or policy fence prevents write admission.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L5: literal candidate | Review context |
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
