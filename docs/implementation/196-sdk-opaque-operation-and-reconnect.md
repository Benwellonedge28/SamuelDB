---
document_id: "SDB-DOC-52ECB6774EFBDA1FDB68"
title: "SDK-O1: opaque operation recovery and reconnect"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/196-sdk-opaque-operation-and-reconnect"
contract_level: 3
design_path: "docs/implementation/196-sdk-opaque-operation-and-reconnect.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F25"]
prior_document_sha256: "e62f9ef5b40c4d933a4cab9459ad3ac1a1709caac76a62001311adc66d644965"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c96cb179f0b1d0462a41a46815dcd234f4c3a4b72335883f100f4bc993cf4af3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDK-O1: opaque operation recovery and reconnect

**Revision 069:** [SDK recovery journal](411-r069-sdk-recovery-journal.md) defines client persistence before mutation transport.

**Proposed F25 contract, W1 unchanged.** Opaque local session handle references the live authenticated binding, not portable authorization. Operation handle records intended tenant/scope, stable operation key, exact typed canonical digest, allowable replay window and last verified state. Connection-local request ID is distinct. A persistable recovery reference, if profile supports it, carries only authorized opaque resolution material; redact and never embed credentials or assume possession authorizes lookup.

States: NotSent (known never dispatched), Submitted, OutcomeUnknown and authoritative terminal disposition. Match response to current session/request plus expected operation scope. Local drop frees handles but cannot abort durable effects. Cancel stops local wait and may request qualified W1 cancellation; never infer abort from local closure or uncertain transport. A client may cache known proof but does not mint it.

Reconnect negotiates and authenticates afresh, allocates a new connection-local request ID and independently checks original intended tenant/scope. Resolve original operation reference, digest and replay window. Scope change returns a nondisclosing refusal. Expired window or missing evidence leaves historical uncertainty intact; retry only when the authority explicitly says eligible with the same request identity/digest. Stream cannot silently seek newer snapshots if continuation is unavailable, revoked or expired.

Acceptance: lost response after durable commit yields one effect/receipt after supported resolver reconnect. Same key with changed digest rejects. Foreign tenant cannot distinguish lookup from inaccessible. Expired outcome evidence does not lead to a new mutation. Test drop/cancel and resource release separately from operation durability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L1: SDK-O1: opaque operation recovery and reconnect | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L1: SDK-O1: opaque operation recovery and reconnect | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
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
| Failure/recovery | L2–14, SDK-O1: opaque operation recovery and reconnect; L6: **Proposed F25 contract, W1 unchanged.** Opaque local session handle references the live authenticated binding, not portable authorization. Operation handle records intended tenant/scope, stable operation key, exact typed canonical digest, allowable replay window and last verified state. Connection-local request ID is distinct. A persistable recovery reference, if profile supports it, carries only authorized opaque resolution material; redact and never embed credentials or assume possession auth […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
