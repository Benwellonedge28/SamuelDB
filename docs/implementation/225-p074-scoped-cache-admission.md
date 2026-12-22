---
document_id: "SDB-DOC-FC011F3B520B0453B070"
title: "P074: scoped adaptive cache admission"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/225-p074-scoped-cache-admission"
contract_level: 3
design_path: "docs/implementation/225-p074-scoped-cache-admission.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F52","F74","P074"]
prior_document_sha256: "2753a10422262147f96117b3fdb6d1dd0904a999f1c74d75952c33b2c631fad7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a80400b97675fe0fe5123542d6252c34c8f87a9b441094d0a6c92d3b3e83f2da"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P074: scoped adaptive cache admission

**Revision 078:** [Cache waiter ownership](../../crates/samueldb-resource/src/reservation.contract.md) keeps producer stage, entry ownership and waiter grants distinct.

**Revision 059:** [Scoped design refinement](399-r059-advisory-index-contract.md); applies only to the named candidate profiles.

**Revision 047:** [Scoped design refinement](316-r047-security-and-artifact-admission.md); this takes precedence for its named first profiles only.

**F52/F74 candidate.** Cache only immutable read artifacts. Candidate key binds exact tenant, object/revision or immutable snapshot, schema and semantic versions, applicable policy/claim/key epochs, exact authorization view for results, and artifact type. Make all parts authoritative before fill. No cross-tenant coalescing, protected plaintext persisted as side effect, cache write-back or durability credit. Volatile, locking, remote or incomplete outputs bypass.

Start deterministic baseline using policy, tenant-local frequency/age/cost indicators and stable opaque tie order. Account actual bytes plus metadata against tenant/global allocation. On hit verify same authority, pinned version, right to artifact and publication fence; expired/revoked/stale entries become unreachable before asynchronous cleanup. Evict only unpinned entries; if pressure cannot be relieved, bypass cache and use qualified authoritative storage. Use scoped single-flight and discard stale fills before atomic private publish; cancellation releases reservations once, not a partial cache entry. Access to another tenant's entry values or statistics is never required for eviction.

Fixtures: identical logical keys in different tenants never share results; policy revocation defeats warm hit; pins under pressure force bypass; canceled concurrent fill publishes nothing; enabled/disabled results match. Cache timing and traffic metadata are separate isolation evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: P074: scoped adaptive cache admission | Review section |
| Ownership | L11: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L13: literal candidate | Review context |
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
