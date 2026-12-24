---
document_id: "SDB-DOC-F55A42DA69A19A124175"
title: "Contract: crates/samueldb-cdc/src/durable_checkpoint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/durable_checkpoint.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/durable_checkpoint.contract.md"
implementation_path: "crates/samueldb-cdc/src/durable_checkpoint.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F55A42DA69A19A124175-R152-01","REQ-F55A42DA69A19A124175-R152-02","REQ-F55A42DA69A19A124175-R193-01","REQ-F55A42DA69A19A124175-R195-01","REQ-F55A42DA69A19A124175-R196-01"]
test_ids: ["TEST-F55A42DA69A19A124175-4133F1CAD4","TEST-F55A42DA69A19A124175-F9947EFA6D","TEST-F55A42DA69A19A124175-R152-01","TEST-F55A42DA69A19A124175-R152-02","TEST-F55A42DA69A19A124175-R193-01","TEST-F55A42DA69A19A124175-R195-01","TEST-F55A42DA69A19A124175-R196-01"]
referenced_requirement_ids: ["P085"]
prior_document_sha256: "bc4a9cd625a1fcd0409f02dfa1c45ef9a6d9478b2acc753c6078917aa65691f6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "117441c4c82238fc595c18d6d3abbd0f51554fe640e20af6ea7782c8c1bb39b3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F55A42DA69A19A124175-F9947EFA6D"],"verification":["TEST-F55A42DA69A19A124175-F9947EFA6D"]}}
paired_requirement_tests: [{"requirement":"REQ-F55A42DA69A19A124175-R152-01","test":"TEST-F55A42DA69A19A124175-R152-01","status":"NotRun"},{"requirement":"REQ-F55A42DA69A19A124175-R152-02","test":"TEST-F55A42DA69A19A124175-R152-02","status":"NotRun"},{"requirement":"REQ-F55A42DA69A19A124175-R193-01","test":"TEST-F55A42DA69A19A124175-R193-01","status":"NotRun"},{"requirement":"REQ-F55A42DA69A19A124175-R195-01","test":"TEST-F55A42DA69A19A124175-R195-01","status":"NotRun"},{"requirement":"REQ-F55A42DA69A19A124175-R196-01","test":"TEST-F55A42DA69A19A124175-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Qualified private C1 provider, crash behavior and authoritative readback port remain unselected."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CDC-FRONTIER0: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-cdc/src/durable_checkpoint.rs

**Revision 043 P085:** [Candidate refinement](../../../docs/implementation/245-p085-outbox-recovery-retention.md). Existing authority remains controlling.

**Proposed Safe Rust source; not implemented.** Owner: cdc. [SDL-STREAM2](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Validate contiguous acknowledgement and durable history pins, issue progress only after sealed metadata publication and barriers. Stop on ambiguous authority.

## Required acceptance
Older slot cannot override independently known later ACK or a missing required extent; no CDC data sent for metadata change.

## Private progress through filtered stream history (R071)

STREAM2 C1 remains the last verified acknowledged visible batch. A private empty span cannot mutate C1, ResolveProgress, archive pins or ACK state. A later visible ACK advances only with continuous verified history between existing checkpoint and entire acknowledged batch. Pressure is not a heartbeat ACK or permission to jump to latest.

## Scoped offline and CDC continuity (R079)

CAS exact consumer generation and previous contiguous coordinate. Unknown durable write resolves same attempt before new advancement. Late ACK from replaced A never moves B’s progress.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input matched admitted delivery/scan evidence, prior scoped checkpoint and expected generation; output conditional durable checkpoint or unresolved publication. Match checkpoint type before validating coverage; never convert volatile transport ACK or internal empty scan into scoped consumer effect proof. Retain exact predecessor until owner resolves a lost receipt. A successful durable marker under another projection cannot advance this one.

## Paired interface R089 · T12

[Integration rule T12](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t12) · [Counterpart](../../../crates/samueldb-stream/src/delivery.contract.md).

T12 producer for samueldb-stream/src/delivery: publish scoped C1 evidence only after exact proven outstanding receipt, retention dependencies, winning parity-slot barriers and current authority. Pending or unsynced ACK is not advertised to resume. Keep previous or ambiguous required dependencies until resolved. Fixture wrong lease with valid BatchID cannot establish progress despite valid slot bytes.

## Implementation acceptance R096-ROOT-22

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C22. In C1 licensed fixture forbid publication of advance while B1/H1 dependencies haven't all been pinned and verified. If exact incoming ACK packet matches but owning slot's parent barrier result is unresolved, report no DurableAck beyond proved prior authority. Restart and resolve exact original slot evidence; old or new established result only with corresponding retained extents, not based on which bytes open fastest.

## End-to-end schedule R098-T06-2

[Implementation schedule T06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t06) · [Step 1](../../../crates/samueldb-stream/src/publisher.contract.md#end-to-end-schedule-r098-t06-1) · [Step 3](../../../crates/samueldb-stream/src/restart_resume.contract.md#end-to-end-schedule-r098-t06-3). Documentary acceptance only; not executed.

T06 · Step 2 of 3, gate progress. On positive delivery verify authorized exact whole-batch outstanding ACK and custody of required archive history before C1 publication; pause after slot write but before required namespace barrier. Unknown outcome does not advance external durable progress or release prior dependencies. The revoked branch has no eligible delivered ACK and never writes a candidate C1.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T06 trace the scoped outstanding whole-batch application acknowledgement, the exact C1 winning slot and distinct claim of durable visibility. Independently simulate reply loss and verify slot selection from qualified backing evidence. The fixed 260-byte C1 record cannot be accepted from an approximate partition vector or authorized solely by valid CRC; incomplete evidence leaves the old proven progress or explicit uncertainty.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require the scoped stream definition, authorized observed whole-batch application ACK and qualifying checkpoint provider before proposing the existing C1 checkpoint transition. Revalidate live policy, preserve use of the fixed profile layout, and return only the verified winning position to restart/resume; no abort-only terminal or external transport receipt supplies publication proof.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A confirmed winning C1 slot under the exact qualified stream owner may advance only its eligible monotone checkpoint. Lost pointer or barrier outcome leaves the prior proven position or documented uncertainty rather than forcing success or rewind. Preserve original slot and source protections, release only temporary buffers, and verify original checkpoint evidence before issuing another candidate.

## Master clause reconciliation R120 M57-004

[Pinned master clause M57-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3137-L3137) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m57-004). Reviewed-partial; design only, runtime NotRun.

Do not acknowledge a durable CDC checkpoint based on a queued write, format validity or successful upstream event delivery. Under its qualified profile require authoritative exact slot, matching scope and configured proof before reporting durable progress. Unknown adoption must preserve the original candidate/protected evidence for resolution, not synthesize older or newer success.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Only qualified scoped STREAM2/C1 activates durable checkpoint publication; G1-V has no such evidence path and a local D1C receipt doesn't enable it. Require exact authorized complete delivery ACK, retained source scope and verified winning slot. Keep advertised checkpoint unchanged or unknown when original proof is missing; readback bytes alone cannot advance progress.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

CDC may depend on transaction, WAL, security, stream and foundational approved crates for already-produced evidence. It is the scoped checkpoint owner, not an authority to construct WAL decisions or a direct storage provider. A STREAM2 caller supplies proof through the existing boundary; absent authorized scoped ACK and slot proof leaves checkpoint unchanged or explicitly unresolved.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-C1F04: Begin at known scoped checkpoint C, accept a valid whole-batch ACK and lose confirmation at the durable publication step. Restart and recover the original attempt by exact scope; independently script winning-slot and unresolved-slot cases. The first advances once from C and the second blocks replacement progress. Retain barrier chronology, observed slot authority and before/after durable coordinate without treating client ACK as barrier.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: Scoped offline and CDC continuity (R079) | Review section |
| Ownership | L7: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R126 | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R108 | Review section |
| Data model | L25: literal candidate | Review context |
| Interfaces | L21: Implementation handoff R086 | Review section |
| Behaviour | L8: literal candidate | Review context |
| Integration | L21: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L49: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L59: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L57: Failure decisions R115 | Review section |
| Recovery | L57: Failure decisions R115 | Review section |
| Serialization | L67: literal candidate | Review context |
| Compatibility | L69: Release qualification relevance R122 | Review section |
| Observability | L45: Implementation sign-off evidence R105 | Review section |
| Testing | L10: Required acceptance | Review section |
| Acceptance criteria | L10: Required acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F55A42DA69A19A124175-4133F1CAD4 | 45 | evidence_group |
| TEST-F55A42DA69A19A124175-F9947EFA6D | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R086; L26: Input matched admitted delivery/scan evidence, prior scoped checkpoint and expected generation; output conditional durable checkpoint or unresolved publication. Match checkpoint type before validating coverage; never convert volatile transport ACK or internal empty scan into scoped consumer effect proof. Retain exact predecessor until owner resolves a lost receipt. A successful durable marker under another projection cannot advance this one. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R126; L80: CDC may depend on transaction, WAL, security, stream and foundational approved crates for already-produced evidence. It is the scoped checkpoint owner, not an authority to construct WAL decisions or a direct storage provider. A STREAM2 caller supplies proof through the existing boundary; absent authorized scoped ACK and slot proof leaves checkpoint unchanged or explicitly unresolved.; existing IDs TEST-F55A42DA69A19A124175-F9947EFA6D | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R115; L62: A confirmed winning C1 slot under the exact qualified stream owner may advance only its eligible monotone checkpoint. Lost pointer or barrier outcome leaves the prior proven position or documented uncertainty rather than forcing success or rewind. Preserve original slot and source protections, release only temporary buffers, and verify original checkpoint evidence before issuing another candidate. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R132; L86: R132-C1F04: Begin at known scoped checkpoint C, accept a valid whole-batch ACK and lose confirmation at the durable publication step. Restart and recover the original attempt by exact scope; independently script winning-slot and unresolved-slot cases. The first advances once from C and the second blocks replacement progress. Retain barrier chronology, observed slot authority and before/after durable coordinate without treating client ACK as barrier.; existing IDs TEST-F55A42DA69A19A124175-F9947EFA6D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Accept scoped consumer generation, prior contiguous durable coordinate, verified delivered batch identity and history-pin evidence; return either a durably published acknowledgement coordinate or a typed unresolved/refused result. Acknowledgement bytes and metadata sealing remain governed by the existing checkpoint and persistence contracts.

Related controlling paths: [245-p085-outbox-recovery-retention.md](../../../docs/implementation/245-p085-outbox-recovery-retention.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [checkpoint_format.contract.md](checkpoint_format.contract.md) · [cdc.md](../../../docs/implementation/crates/cdc.md).


**REQ-F55A42DA69A19A124175-R152-01.** Checkpoint advancement MUST compare the acknowledged consumer generation and prior coordinate with the authoritative record, even when a replacement consumer has resumed at the same coordinate.

**TEST-F55A42DA69A19A124175-R152-01 (NotRun; verifies REQ-F55A42DA69A19A124175-R152-01).** NotRun — generation A at coordinate 12 is replaced by B at 12; a delayed A ACK for visible batch 13–15 must leave B at 12 and not release its history pin.

**REQ-F55A42DA69A19A124175-R152-02.** A failed or unknown durable checkpoint publication MUST preserve the existing verified watermark and pins until the original attempt is resolved; a filtered empty span must not authorize advancement.

**TEST-F55A42DA69A19A124175-R152-02 (NotRun; verifies REQ-F55A42DA69A19A124175-R152-02).** NotRun — scan entries 41–47 containing no visible records after checkpoint 40, then deliver visible event 48 and interrupt publication before the metadata barrier; restart must retain the effective verified watermark until exact resolution, not infer 48 from scan position.

**Applicability:** Scoped candidate STREAM2 and P085 checkpoint evidence only. No activation of CDC, acknowledgement protocol, retention policy or wire format is asserted.

**Open before D4:** Physical checkpoint codec, durability substrate and qualification evidence remain owned by their existing contracts; no implementation proof is supplied.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

At acknowledged generation g, compute checked g+1 and parity before staging; retirement uses unchanged cutoff with retired status rather than new batch progress. Keep both slots' reachable archive references pinned until the appropriate proved supersession. Once barrier reply is uncertain, prohibit subsequent checkpoint writes or namespace reinitialization until exact ResolveProgress has selected authority.

Readiness: targeted design refinement only. Qualified private C1 provider, crash behavior and authoritative readback port remain unselected. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-F55A42DA69A19A124175-R193-01.** Checkpoint publication MUST stop at unknown slot-barrier outcome and preserve both prior and proposed custody until authoritative resolution.

**TEST-F55A42DA69A19A124175-R193-01 (NotRun; verifies REQ-F55A42DA69A19A124175-R193-01).** At g=8 stage g=9 with new valid extent and interrupt parent sync. Request g=10; no write/retirement. Resolve authoritative g=9 only after provider confirms selected record and all references, else remain unknown/gap.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Qualified private C1 provider, crash behavior and authoritative readback port remain unselected..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Classify candidate slot only under exact fixture scope/parity/consecutive generations/coverage and known acknowledged floor, retire preserves cutoff; not a real winning authority or storage writer.

Scoped only to CDC-FRONTIER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md).

**REQ-F55A42DA69A19A124175-R195-01.** Checkpoint reference MUST not infer valid prior progress when newest required slot absent or coverage missing.

**TEST-F55A42DA69A19A124175-R195-01 (NotRun; verifies REQ-F55A42DA69A19A124175-R195-01).** CF0-05 consecutive 6/7 candidate B; known8 or missing H1 no fallback, single non-genesis NeedsEvidence.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/durable_checkpoint.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CDC-FRONTIER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F55A42DA69A19A124175-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/durable_checkpoint.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F55A42DA69A19A124175-R196-01 (NotRun; verifies REQ-F55A42DA69A19A124175-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/durable_checkpoint.contract.md membership and scope CDC-FRONTIER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-F55A42DA69A19A124175-R234-CDC-01.** Classify exact scope, parity, known generation, consecutive valid slots, newest custody and coverage; genesis only confirmed absent other with enrollment, unknown/non-genesis single needs evidence, missing newer blocks fallback, retirement preserves cutoff. Fixed copied descriptor result without allocation, no winning slot or publication. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-F55A42DA69A19A124175-R234-CDC-01 (NotRun in design; verifies REQ-F55A42DA69A19A124175-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
