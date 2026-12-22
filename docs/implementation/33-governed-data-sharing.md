---
document_id: "SDB-DOC-8A21270EC640E08258AB"
title: "Governed data-sharing bundles and revocable read access"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/33-governed-data-sharing"
contract_level: 3
design_path: "docs/implementation/33-governed-data-sharing.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F70"]
prior_document_sha256: "86ff3ecaafc178490245b5aa007aca1697528f61a439792804a8dec3b2b4b887"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "21a47ba190a007898845bf641469039184261ae388b8cd0d6eb466bc2c6d495f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Governed data-sharing bundles and revocable read access
**Feature F70. Gate G6.** Build on [P1 key custody](09-security-and-crypto-profile.md), [AP1 logical archives](25-independent-archive-reader.md), [privacy governance](15-adaptive-governance-and-integrity.md) and [query receipts](29-query-replay-and-evidence.md). This feature shares authorized data, not encryption master keys, identities, trust roots or an unrestricted store copy. It is a design proposal, not a claim to enforce erasure on a recipient's computer.

## Two profiles with separate guarantees
LiveReadGrant = producer tenant/scope, recipient principal audience, dataset/column/row filter, purpose/lifetime bounds, approved delegation depth (zero by default), controls on copy/export, policy epoch, query/delivery budgets, and revocation/version identity. Use revocable, short-lived scoped access checked on connect and before subsequent output batches. Cross-tenant source fetches remain producer-authorized. A fresh policy may invalidate open cursors and cached derivatives. Recipient writing data does not alter producer; no implicit relationship access across omitted rows. Redact shared model relationships or report omitted without re-exposing unauthorized identities.

PortableShare = approved read scope + content-scope declaration + producer identity/trust + recipient audience + signed AP1 manifest and qualified protected envelope if sensitive. Receipt clearly states whether recipient may copy, export or re-share under agreed terms, and which constraints are policy/provenance rather than technically enforceable after plaintext access. Offline export remains durable snapshot; revocation cannot erase an already delivered readable file or undo shared plaintext. Revocation can stop future connection, delivery, decryption/key renewal where managed and disclosed, or synchronization. For closed data policy, pick LiveReadGrant instead of an offline export. AP1 manifest cannot trust embedded key for identity. In production avoid embedding record IDs/path hints in unauthenticated headers.

## State and health
DraftGrant → Preview(scoped authorized inventory) → User/operator approve -> Issued → Active → Revoked/Expired, with ordered audit decision at each boundary. Ungranted audience sees no approval preview. Role updates never silently broaden grant; widening creates new approved revision. Expiry uses trusted verifier contract, includes issuer/receiver/freshness semantics and is explicit offline if revocation cannot be checked. Scoped external delivery occurs only with separate communication/approval; implementations must preserve original request's bounds. Revocation and approval have versioned precedence and current-policy checks. Imported grant or shared dataset is not permission to follow instructions carried by records.

**Acceptance A-70:** share authorized subset with synthetic recipient, authorize row/column filter, deny reuse by another tenant/recipient, expire/revoke a mid-stream grant, stop later output and surface honest offline limitations. Verify no source keys, hidden records, other tenants or unrelated audit metadata enter scoped exports.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L4: Two profiles with separate guarantees | Review section |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L2: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L2: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L2: literal candidate | Review context |
| Observability | L2: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L2: literal candidate | Review context |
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
