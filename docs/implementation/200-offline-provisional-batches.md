---
document_id: "SDB-DOC-E1A17A1DD21BC08A0CC8"
title: "OFF1: verified offline provisional batches"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/200-offline-provisional-batches"
contract_level: 3
design_path: "docs/implementation/200-offline-provisional-batches.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F35"]
prior_document_sha256: "dd149221ea07bf96743d7bd7a24ade8890f7da4788207e53efc87fae1a6fd180"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4ced5d2068ab729c0e56c98bb26adca081176bc5fe7e2d3b861a8b4d9746e58e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# OFF1: verified offline provisional batches

**Revision 058:** [Scoped design refinement](390-r058-offline-settlement-contract.md); applies only to the named candidate profiles.

**Revision 041:** [Bounded refinement](209-p081-offline-expiry-and-admission.md) adds exact behavior for the applicable profile; provider qualification is independent.

**Proposed F35.** Local durability only means recoverable under enrolled device and media profile. It is not destination acceptance, authorized external dispatch, or global serializability. Expose Provisional, Accepted, Rejected, Conflict or Unknown with separate local and authority-issued receipts. F35 synchronization does not bypass local transaction, AUTH1, or authoritative destination commit.

Enrollment binds tenant, immutable device identity and nonreused incarnation, operation profile, authenticated grant ref, known policy/schema versions, observed origin/destination frontier and scoped resource lease. Batch includes ordered sequence interval, authenticated predecessor, canonical digest, declared base/catalog/policy context and dependency manifest. Operation includes stable scoped identity, digest, typed class, exact expected versions or qualified causal base and dependencies. Persist exact local immutable envelope before acknowledging locally. Use verified scope/incarnation/digest binding before destination ingestion; evidence authenticates origin, not continuing authority. No unsigned downgrade or erasing batches to free space.

Offline authoring requires qualified class and locally known recent permission within the enrolled offline envelope. Deny expired/revoked grants once detectable; no offline claim of current server permission. Destination independently checks current policy. Separate emergency scratch from eligible outbox. Uncertain local recovery, exhausted spool, unavailable dependency and unsupported semantics fail without partial eligible batch. Keep pins until terminal scoped disposition and retention release. Never derive real dispatch permission from the device-local receipt.

Test local restart yields one provisional record and zero fabricated destination receipts; altered sequence/incarnation/digest prevents ingestion; spool bound refuses without downgrade; locally valid old grant revoked at destination prevents newly unauthorized effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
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
