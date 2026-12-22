---
document_id: "SDB-DOC-D84309DEA39D6B492B33"
title: "C1: two-slot durable subscription acknowledgement"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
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
requirement_ids: ["REQ-D84309DEA39D6B492B33-R195-01"]
test_ids: ["TEST-D84309DEA39D6B492B33-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "551fd24ab0c648f56c5fb5fc7973f1cddbaaf5b2f4e4198df2ca56308aab49bf"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d3b93e1a5773e077e3691b2a8aa5b8fccceb53d02f236e3686318f5998849ffb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D84309DEA39D6B492B33-R195-01","test":"TEST-D84309DEA39D6B492B33-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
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


## Revision 195 — Candidate design closure

### Proposed C1-STRUCT0: Single-slot, read-only exact C1 fixed-record structural codec (no C1 slot authority)
DecodeC1Structural accepts an immutable caller-held byte slice, expected fixture Scope (StoreID,TenantID,SubscriptionID,definition D32,base D32,catalog and policy epochs, initial B1 position), expected slot A/B, and current Resource work grant. Return fixed copied C1 record fields or native typed failure. No file access, allocation proportional to length, signature, hash/root derivation, archive read or durable selection. Charge extent inspection, reject exact length ≠260 (InvalidValue), then charge all 260 inspected bytes before read; validate magic SDBCDA01, 1.0 edition (other version Unsupported), slot/status/cut/reserved domain, slot name and generation parity, fields, CRC, then expected fixture scope. Field widths/offsets/LE exactly existing table. Generation 0 must be active base in A; any base cut has zero extent[32], writer[16], file u64, ordinal u64, BatchID[32]; base position equals typed expected B1 position, including nonzero. Commit cut must have nonzero extent digest; preserve exact supplied writer,file,ordinal,position,BatchID without introducing other sentinel interpretations; actual verified H1 proof not examined. SubscriptionID nonzero. For scope expected mismatch return Denied only after structural record valid, redacted. Unknown edition comes after magic, before other field interpretation. Use CRC32C reflected 0x82F63B78, init 0xffffffff, per input byte xor and 8 rounds right shift xor polynomial iff low bit was 1, final xor 0xffffffff; stored LE at 256..260. Charge each byte inspection once plus 2048 CRC bit-step units before loop; no hidden SHA, provider or external crypto. Fixed stack decoded field record, no live subscription/auth or winning-slot semantics. Validate generation 1+ retired/base variant only structurally; do not certify predecessor semantics. A separate deterministic EncodeFixtureC1 accepts same closed typed structure, checks exactly same shape/scope constraints, derives CRC32C, returns 260-byte array on success; write locally fixed array only, no output until complete; no actual provider. Include exact expected scope as input and reuse one shared validation rule, not distinct acceptance logic. Encoder uses fixed checked work grant for 260 bytes written and 2048 CRC bit steps; charge before touching private array. Fixed-format external limits not semantic limits on database history. No durable_checkpoint or cursor role selected.

### Selected roles and dependency closure
The proposed selector c1-struct0-reference is default off; exact selected cdc roles: lib.rs, checkpoint_format.rs. Normal direct edges cdc→Resource and cdc→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 17 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
C1S-01: base generation 0 slot A, StoreID=16 bytes 0x11,TenantID=0x22 repeated,SubscriptionID=0x33 repeated, definition D32=0x44 repeated, base D32=0x55 repeated, extent/writer/file/ordinal/BatchID zero, B1 position 41, catalog 7, policy 9. Expected exact 260 bytes, CRC32C as independently computed below; roundtrip preserves 41 and nonzero epochs. C1S-02: set base ordinal 1 and recompute CRC; invalid structural variant. C1S-03: commit cut g7 in B with extent D32=0x66 repeated, writer 0x77 repeated,file5,ordinal3,position49,batch 0x88 repeated, other scope as fixture; structural pass only. Same g7 in A with recomputed CRC invalid. C1S-04: wrong scope valid bytes -> Denied, no fields exposed. C1S-05: truncate or append one byte, corrupt CRC, or foreign version; distinct reached failures. Read header unavailable grant refuses without inner validity. C1S-06: compare CRC32C("123456789")=0xe3069283 and exact byte fixture CRC. No active checkpoint, no slot selection, receipt, retention release or persistence.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Independent documentary CRC vectors: C1S-01 fixture CRC32C 0x83c7831a stored octets 1a83c783, SHA-256 9857fbd81a2ee44af8dbfed11e6004df2feacf4f821614fc3566ee3a38101280; C1S-03 CRC32C 0x5f043f14 stored octets 143f045f, SHA-256 b7dfe7520174356287d7adb9f2169c1d8326fd2141f672af689b4435f8fa9c76. These calculations checked in Python, runtime NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [cdc.md](crates/cdc.md) · [Cargo.toml.contract.md](../../crates/samueldb-cdc/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-cdc/src/lib.contract.md) · [checkpoint_format.contract.md](../../crates/samueldb-cdc/src/checkpoint_format.contract.md) · [20-format-and-wire-registries.md](20-format-and-wire-registries.md) · [128-sdl-stream2-restart-resume.md](128-sdl-stream2-restart-resume.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-D84309DEA39D6B492B33-R195-01.** C1-STRUCT0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-D84309DEA39D6B492B33-R195-01 (NotRun; verifies REQ-D84309DEA39D6B492B33-R195-01).** C1-STRUCT0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
