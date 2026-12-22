---
document_id: "SDB-DOC-38309029E11E37D27203"
title: "STREAM2 checkpoint fixture, fault schedules and planned files"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/131-stream2-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/131-stream2-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "7ed1470c11340f2db62357797e2427a62927475f063e45d0bee637fe5802b630"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1876e52ceda19dba4165b36c1fce6b4d53d5d85de5f1d0565d47cda85dadd9ba"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# STREAM2 checkpoint fixture, fault schedules and planned files

**Design only.** The binary vector below is a synthetic format fixture, not a qualified B1/H1 chain or observed runtime result. Fixture StoreID 01…10 hex, TenantID same octets in its own typed domain, SubscriptionID sixteen 44 hex octets, definition digest sixteen pairs of 55 hex (32 bytes), base digest thirty-two 66 octets. Base position 4 / catalog epoch 2 / policy epoch 0. Target H1 digest thirty-two 77 octets, terminal WriterID 10…1f hex, file ObjectID 9, ordinal 2, commit position 6. The fixture digests are placeholders from an approved test oracle; production must rederive/check real source provenance, continuity and fields under [C1](129-c1-checkpoint-format-and-publication.md), not just pass this byte vector.

| Vector | Exact expected value |
|---|---|
| ACK.A generation 0 bytes | `5344424344413031010000000001000000000000000000000102030405060708090a0b0c0d0e0f100102030405060708090a0b0c0d0e0f1044444444444444444444444444444444555555555555555555555555555555555555555555555555555555555555555566666666666666666666666666666666666666666666666666666666666666660000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000004000000000000000200000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000557388b` |
| ACK.B generation 1 bytes | `5344424344413031010000000101010001000000000000000102030405060708090a0b0c0d0e0f100102030405060708090a0b0c0d0e0f1044444444444444444444444444444444555555555555555555555555555555555555555555555555555555555555555566666666666666666666666666666666666666666666666666666666666666667777777777777777777777777777777777777777777777777777777777777777101112131415161718191a1b1c1d1e1f090000000000000002000000000000000600000000000000020000000000000000000000000000000b98501b900b24f5a7c53a9b8c8c34033ef0cc5ecbc5ba3983f3a9329521db13d20db2bf` |
| Retired ACK.A generation 2 CRC bytes | `8f3b1611` |
| Logical batch ID for commit 6 | `0b98501b900b24f5a7c53a9b8c8c34033ef0cc5ecbc5ba3983f3a9329521db13` |
| ACK.A gen 0 / ACK.B gen 1 CRC bytes stored | `0557388b / d20db2bf` |
| Record length | `260` |

## Fault and state matrix

| Case | Controlled scenario | Required conclusion |
|---|---|---|
| C01 | Enroll at authorized verified B1 base and offer first matching H1 commit | Base emits no snapshot; progress remains at base until ack crosses qualified C1 publication. |
| C02 | Deliver batch then engine restarts before accepting ACK | Resume after prior checkpoint; same logical batch identity can redeliver in new lease with a different receipt. |
| C03 | ACK slot publication confirmed, then response or process lost | Checkpoint selects new exact generation; resumed next batch must not repeat previously acknowledged batch. |
| C04 | ACK replace completed but parent barrier/result uncertain | No DurableAck is issued without proof. After restart verify selected authority and namespace persistence; accept only a proven prior/new state, else unknown/no resume. |
| C05 | Known durable acknowledgement generation later missing | No fallback that discards known progress; qualified recovery or explicit unavailable. |
| C06 | Latest slot valid, required H1 extent removed or continuity gap | Explicit Gap; do not use older readable slot or restart from NOW. |
| C07 | Connect two workers or reuse an old lease receipt after restart | Exactly one admitted delivery authority; stale receipt cannot advance or publish new progress. |
| C08 | Host changes filter parameters, projection, catalogue, or current policy epoch | Revalidation refuses original lease where context differs; only explicitly new enrollment handles changed semantics. |
| C09 | Lease at B1: quote valid stored bytes, but untrusted custodian/source | No trusted resume just because CRC passes. Bind independently approved source/definition and current audience. |
| C10 | Old and new extent both valid but later extent changes earlier member or B1 digest | Refuse extension/fork; do not follow whichever path is longest. |
| C11 | Archived logical gap covers abort-only file | Reject continuity despite consecutive nonzero positions in surrounding commits. |
| C12 | Consumer side effect then ACK fails, or ACK succeeds then consumer loses its state | First can redeliver; second may resume later. Never claim exactly-once side effects. |
| C13 | Shut down at every staging cut and restart retention GC | Reload live metadata and staging pins before reclaim; no lost required anchors or false persistence. |
| C14 | Retire authorized subscription, then attempt reopen using same ID | Tombstone refuses; no implicit re-enrollment, start-now or writable recovery. |

## Planned paths

| Source path | Owner | Work |
|---|---|---|
| `crates/samueldb-cdc/src/checkpoint_format.rs` | cdc | [Sibling contract](../../crates/samueldb-cdc/src/checkpoint_format.contract.md). Parse exact C1 fixed record and verify canonical scope fields, CRC, parity and cursor variant. No emission/retention authority in codec. |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | cdc | [Sibling contract](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md). Validate contiguous acknowledgement and durable history pins, issue progress only after sealed metadata publication and barriers. Stop on ambiguous authority. |
| `crates/samueldb-stream/src/restart_resume.rs` | stream | [Sibling contract](../../crates/samueldb-stream/src/restart_resume.contract.md). Use injected verified checkpoint and source ports to replace ephemeral lease, retain stable BatchID, and reject stale receipt or changed scope. |
| `tests/integration/subscription_restart.rs` | testkit | [Sibling contract](../../tests/integration/subscription_restart.contract.md). Exercise checkpoint restart and proof boundaries against sealed synthetic histories using independent expected state and scoped authorization. |

Use [CDC retention](../../crates/samueldb-cdc/src/retention.contract.md), [existing stream checkpoints](../../crates/samueldb-stream/src/checkpoint.contract.md), [H1 fixtures](96-d1c-h1-fixtures-and-qualification.md) and the [provider dossier](92-d1c-provider-qualification-dossier.md) to integrate actual expected history and caps. Report separate format, stale-generation model, engine restart and real filesystem durability evidence before enabling this profile. No public wire extension, new crate or code shipped.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L42: literal candidate | Review context |
| Observability | L42: literal candidate | Review context |
| Testing | L1: STREAM2 checkpoint fixture, fault schedules and planned files | Review section |
| Acceptance criteria | L42: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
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
