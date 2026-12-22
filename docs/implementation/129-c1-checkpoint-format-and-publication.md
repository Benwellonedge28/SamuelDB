---
document_id: "SDB-DOC-D84309DEA39D6B492B33"
title: "C1: two-slot durable subscription acknowledgement"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/129-c1-checkpoint-format-and-publication"
contract_level: 3
design_path: "docs/implementation/129-c1-checkpoint-format-and-publication.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "551fd24ab0c648f56c5fb5fc7973f1cddbaaf5b2f4e4198df2ca56308aab49bf"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9319787e99b0090168fe8c0eb4878e321a1d304e837b4bd10a3f195b38e17664"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# C1: two-slot durable subscription acknowledgement

**Revision 088:** [Checkpoint format and progress handoff](419-r088-complete-file-implementation-handoff.md#topology) separates the fixed C1 single-subscription record from other evidence formats and data WAL.

**Candidate bytes only.** C1 progress is CDC metadata in a separate private qualified namespace and is never a D1C data transaction, catalogue edit, WAL frame, or CDC row change. C1 writes must satisfy [file/namespace barriers and writer exclusion](89-d1c-safe-provider-and-fencing.md). The checkpoint writer and retention protocol are independently scoped from the D1C data writer; neither can authorize the other. Use an injected existing provider port; no new runtime linkage bypass.

## Fixed record: 260 bytes

All multi-byte fields unsigned little-endian. ID is 16 opaque octets; D32 raw digest. SubscriptionID is nonzero. Fields exhaust record; no padding or trailing bytes.

| Offset | Field | Rule |
|---|---|---|
| 0–7 | magic | ASCII SDBCDA01 |
| 8–9, 10–11 | major/minor | 1/0 only |
| 12–15 | slot u8, status u8, cut u8, reserved u8 | slot 0=A / 1=B, equals generation parity; status 1 active / 2 retired; cut 0 base / 1 acknowledged Commit; reserved 0 |
| 16–23 | checkpoint generation u64 | 0 for initial active base, monotone +1 without wrap |
| 24–39, 40–55, 56–71 | StoreID, TenantID, SubscriptionID | exact approved scope |
| 72–103 | definition D32 | exact approved canonical subscription definition fingerprint, independent of batching or session receipt |
| 104–135 | base digest D32 | exact verified B1 footer |
| 136–167 | extent digest D32 | for cut 1, verified H1 footer containing selected Commit; all zero only for base |
| 168–183, 184–191, 192–199 | terminal WriterID, file ObjectID u64, ordinal u64 | for cut 1, exact approved Commit cursor; all zero for cut 0 |
| 200–207, 208–215, 216–223 | commit position, catalog epoch, policy epoch u64 | exact selected frontier and approved definition epochs; at cut 0 inherited B1 frontier/epochs |
| 224–255 | last acknowledged BatchID D32 | stable [C1 batch identity](128-sdl-stream2-restart-resume.md) for cut 1; zero for base |
| 256–259 | CRC32C | covers exactly bytes 0–255; not authenticated origin |

Provider-derived names `ACK.A` and `ACK.B` are inside a private namespace for one SubscriptionID under exclusive fence. Never expose raw file contents as reader grants or accept them as a bearer cursor. Generation 0 is the one-slot verified special case. For later generations retain both parity slots with consecutive generations and consistent unchanged scope/definition. To advance, verify current selected acknowledgement and incoming scoped outstanding delivery receipt; derive the next record using exact signed-off coverage and approved batch. Retiring preserves the last cutoff and changes only status/generation; no return to active under retired ID.

## Required ordering

1. Obtain durable retention/custody references for the approved base, selected exact extent and all needed replay evidence **before** checkpoint publication. The previously selected valid record remains a durable pin; staging creates a conservative temporary pin. Resolve/verify proposed slot bytes and expected generation while holding the checkpoint lease.
2. Write/sync temp in the slot’s own parent → atomic replace of the lower/parity slot → sync parent → verify authority and pins → emit DurableAck. Once the new record qualifies, release no-longer-required references only when the retirement rules and both slot evidence permit it. Keep the other slot’s archive references until superseded under proof. If any write, sync or reply is uncertain, do not advance externally verified progress, attempt unsafe deletion or generate a different subscription ID. Open ResolveProgress under qualified fence.
3. Recovery never reinitializes an existing authorized ID. Independently known later receipt but missing/corrupt required record or impossible generation succession blocks ordinary resume. Likewise valid latest record with missing H1 or mismatched checkpoint scope is a gap, not permission to fall back to older acknowledged progress. If qualified atomic publication leaves prior authority valid and no later acknowledged frontier was established, the prior checkpoint may remain selected when its references and custody verify. Before reporting recovered durable progress verify readable slot and reachability persistence, not cached bytes alone.

Private trusted root assumptions, physical qualification and failure classifications follow [D1C provider dossier](92-d1c-provider-qualification-dossier.md). CRC and digest match do not defend against a malicious filesystem or prove a device honored an already issued acknowledgement.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L26: literal candidate | Review context |
| Ownership | L31: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L26: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L28: Required ordering | Review section |
| Resource safety | L30: literal candidate | Review context |
| Security | L26: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L32: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L26: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L30: literal candidate | Review context |
| Traceability | L30: literal candidate | Review context |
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
