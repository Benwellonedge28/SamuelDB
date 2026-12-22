---
document_id: "SDB-DOC-5FF9CF0A14CFBC8C3E54"
title: "EXTRACT1: authorization and durable job lifecycle"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/159-media-extract1-job-and-admission"
contract_level: 3
design_path: "docs/implementation/159-media-extract1-job-and-admission.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F84"]
prior_document_sha256: "6ab2e7d72a1b3c91ae2ca9c3a56ccea0cd81624b7fa1e37148017bf0b9288246"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3ecf561a962d726b11d8a5a1e616420ff6a0960ef27a11ebee5d641890dd0d9a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# EXTRACT1: authorization and durable job lifecycle

**Optional F84 design; no processor is qualified by this document.** EXTRACT1 describes independently requested OCR of one image or explicitly selected page set, or transcription of one selected audio track/time interval. Input and output are never an authority to execute instructions. No automatic extraction on ingest, read, restore, or provider response. Embedded deployment can store all media without enabling this capability.

## Authority and typed operations

- `RequestExtraction` takes an authenticated intent, opaque operation key, exact tenant/asset/revision, source digest and immutable selector, extraction kind, cataloged representation, processor profile and configuration digest, and requested language mode. Language mode is either a concrete registered language tag or an explicit `Auto` capability; record actual detected language as a provider observation, not as a granted capability. Server derives scope, classification, limits, use purpose and result custody from policy. Input is never a URL, arbitrary command, raw file path or caller-supplied worker target.
- Ingestion owns job orchestration, attempt leases and staging; security authorizes provider, purpose and source read; governance owns residency, retention and downstream visibility; resource reserves work; model validates output and selectors; the existing transaction coordinator owns durable publication. A worker may produce a proposal, never update catalog or mutate original assets. A worker principal is not an impersonation of the requesting actor. In initial EXTRACT1 both the original request authorization and current job principal rights must still hold at dispatch and publish.
- Deduplicate by tenant, original principal namespace and operation key; compare full canonical intent, including source digest and config. Equal returns scoped original status; unequal returns `OperationConflict` and never changes the job. Unauthorized lookup returns the normal nondisclosing scoped error. Job IDs and attempt tokens are opaque. No content digest used as a job identifier or a cross-tenant reuse key.
- Profile registration pins kind, compatible source representations, provider build/model/config, output envelope version, supported coordinate maps, policy classification, allowed deployment locations, and required independent provider qualification. EXTRACT1 initial mode is local isolated processing with no network or ambient filesystem privileges. Remote processing, disclosure to other legal principals, and sandbox/platform qualification are separate gates.

## Durable state machine

| Transition | Guard and durable effect |
|---|---|
| none → Queued | Request is authorized, profile exists and slot is reserved. Commit job, pinned input and dedup record together. |
| Queued → Running | Recheck source, profile and policy; lease generation strictly advances by compare-and-set, bind worker/provider identity and expiry against the scheduler clock. Issue attempt-scoped input access; only one generation may submit. |
| Running → Staged | Verify reply authenticity and exact job/generation/request binding. Store validated candidate privately with no reader visibility; bind stage ref and digest to the job. |
| Staged → Published | Compare generation/stage binding, recheck source, retention and policy, and atomically publish the complete result, lineage, reachability and receipt in one commit. |
| Running → Queued | Retry only on eligible transient error/expired lease and available policy budget; fence old generation at the transition. Reuse job, never attempt credentials. |
| Queued/Running/Staged → Failed or Cancelled | Terminal transaction fences current attempt and revokes source access. Clean up private stages after active pins and holds expire. |

Per attempt budget separately charges bytes read, decoded pixels or samples, CPU/fuel, memory, attempt duration, emitted text/segment count and evidence bytes. Reserve before work starts; check counters before allocating or publishing. Exhaustion returns `BudgetExceeded`, with no partial successful result. Unreadable bounded regions may be represented as explicit committed coverage gaps, not as a truncated reply after budget failure. Use fair per-tenant queue admission; retries and recovery do not refill a job's cumulative budget. Text, filenames, snippets and source hashes are not default telemetry.

On restart, restore queued work and reconcile in-flight attempts against lease and commit evidence. Never reconstruct authority from a worker acknowledgment or redispatch a committed publication. Loss of commit response returns indeterminate and resolves against the original operation receipt. If cancel and publish race, the first durable transaction on that job wins; cancel after publication does not delete material or grant visibility. Logical cancellation cannot promise recovery of bytes already dispatched. Source erasure/revocation blocks new work and output visibility, independently of durable job state. A newer revision is not a reason to change the target; the prior revision must still be eligible. Restore must not automatically relaunch imported jobs; reactivation is a separate authorized operation.

Depends on the exact original-byte proof and visibility boundary in [media ingestion](154-multimodal-ingestion-and-range-integrity.md) and the [base lineage contract](155-multimodal-selectors-and-derived-lineage.md). Provider transport isolation does not replace Safe Rust qualification for shipped in-process code.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L5: Authority and typed operations | Review section |
| Does not own | L5: Authority and typed operations | Review section |
| Requirements | L8: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | L27: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L5: Authority and typed operations | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | L27: literal candidate | Review context |
| Scalability | L23: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | L1: EXTRACT1: authorization and durable job lifecycle | Review section |
| Errors | L9: literal candidate | Review context |
| Recovery | L23: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L23: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
