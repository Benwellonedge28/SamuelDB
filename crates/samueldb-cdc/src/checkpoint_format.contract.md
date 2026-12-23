---
document_id: "SDB-DOC-F8A4D8580A3AB0C67C19"
title: "Contract: crates/samueldb-cdc/src/checkpoint_format.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/checkpoint_format.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/checkpoint_format.contract.md"
implementation_path: "crates/samueldb-cdc/src/checkpoint_format.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F8A4D8580A3AB0C67C19-R154-01","REQ-F8A4D8580A3AB0C67C19-R154-02","REQ-F8A4D8580A3AB0C67C19-R193-01","REQ-F8A4D8580A3AB0C67C19-R195-01","REQ-F8A4D8580A3AB0C67C19-R196-01"]
test_ids: ["TEST-F8A4D8580A3AB0C67C19-94D5D9F4B6","TEST-F8A4D8580A3AB0C67C19-0DE88809FB","TEST-F8A4D8580A3AB0C67C19-R154-01","TEST-F8A4D8580A3AB0C67C19-R154-02","TEST-F8A4D8580A3AB0C67C19-R193-01","TEST-F8A4D8580A3AB0C67C19-R195-01","TEST-F8A4D8580A3AB0C67C19-R196-01"]
referenced_requirement_ids: ["F08"]
prior_document_sha256: "1cba38bb2cbb8cee4ee13025f5fe09f4e8d5dd4a62d36a29ba52d6d1cc7b115a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "84d2b2c709fdfdf2db804a911b27f9394eba8632540809c88e57120f5cc03028"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F8A4D8580A3AB0C67C19-0DE88809FB"],"verification":["TEST-F8A4D8580A3AB0C67C19-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-F8A4D8580A3AB0C67C19-R154-01","test":"TEST-F8A4D8580A3AB0C67C19-R154-01","status":"NotRun"},{"requirement":"REQ-F8A4D8580A3AB0C67C19-R154-02","test":"TEST-F8A4D8580A3AB0C67C19-R154-02","status":"NotRun"},{"requirement":"REQ-F8A4D8580A3AB0C67C19-R193-01","test":"TEST-F8A4D8580A3AB0C67C19-R193-01","status":"NotRun"},{"requirement":"REQ-F8A4D8580A3AB0C67C19-R195-01","test":"TEST-F8A4D8580A3AB0C67C19-R195-01","status":"NotRun"},{"requirement":"REQ-F8A4D8580A3AB0C67C19-R196-01","test":"TEST-F8A4D8580A3AB0C67C19-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"C1 source/custody verification and store profile scope are still separately unapproved; no wire change."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["C1-STRUCT0: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-cdc/src/checkpoint_format.rs

**Proposed Safe Rust source; not implemented.** Owner: cdc. [SDL-STREAM2](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse exact C1 fixed record and verify canonical scope fields, CRC, parity and cursor variant. No emission/retention authority in codec.

## Required acceptance
Independent golden vectors reject torn record, unknown mode and wrong scope.

## Scoped offline and CDC continuity (R079)

For C1, require exactly its one scoped subscription and one registered base/Commit cursor variant. The separately qualified multi-range evidence rules do not add a partition list to this fixed record.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DecodeFixedC1 takes exact bytes and externally supplied expected scope/context. Require exactly 260 bytes, admitted SDBCDA01 edition, fixed enum/reserved values, canonical base-versus-commit fields, parity and CRC32C over bytes 0–255. Output structural candidate only, never an active subscription or proof of authenticated origin. Fixture generation 7 in slot B can pass a valid commit form; the same record in slot A fails even with recomputed CRC. Partition-coordinate maps belong to separately qualified codecs, not C1.

## Paired interface R090 · F08

[Integration rule F08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f08) · [Counterpart](../../../crates/samueldb-stream/src/restart_resume.contract.md).

F08 producer for stream/src/restart_resume: return only structural C1 candidate (exact 260 bytes, registered field/CRC/parity and expected scope) and its precise locator fields. No intact frame proves authenticated origin or selected authority. Fixture valid CRC but different definition digest fails scoped candidate verification even when sequence positions and writer ID appear unchanged.

## Implementation acceptance R095-ROOT-21

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-21. For C1 structural fixture encode generation 7 on slot B under version 1.0 and exact authorized definition, full 260 bytes and CRC32C over bytes 0–255. Tamper slot to A and recompute CRC; reject canonical parity before candidate enters checkpoint authority. Positive structural candidate still needs independent expected scope, proven durable retention and winning publication before resume.

## End-to-end schedule R101-T10-2

[Implementation schedule T10](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t10) · [Step 1](../../../crates/samueldb-cdc/src/change_record.contract.md#end-to-end-schedule-r101-t10-1) · [Step 3](../../../crates/samueldb-cdc/src/lib.contract.md#end-to-end-schedule-r101-t10-3). Documentary acceptance only; not executed.

T10 · Step 2 of 3. Advance only from credited delivery and authorized ACK for the exact source/projection/epoch tuple. Encode the qualified checkpoint format as already specified; do not add an abort offset as a logical release position, new flags, or partition arrays. A restart with valid bytes but a different scope or insufficient delivery proof must not grant resume.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Use a harness-owned ACK ledger for T10 mapping credited delivery and authorized acknowledgement to one exact source/projection/epoch tuple and logical position. The checkpoint owner must capture the existing-format encode/decode witness and reject valid bytes paired with mismatched scope or insufficient delivery proof. Resuming in either control or serializing an abort offset as a logical position blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Begin only after the delivery owner proves credited emission and an authorized acknowledgement at the exact logical source/projection/epoch position. Encode that witness using the existing admitted checkpoint contract and give the scoped resume owner the matching proof. Different scope, insufficient delivery or abort-only physical evidence stops advancement even if bytes decode.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A format-valid checkpoint with matching current scope, acknowledged delivery proof and qualified source continuity can be handed to the proper reader. If bytes validate but stream, epoch or projection differs, they do not authorize advance or replay. If backing publication is unresolved, preserve first proof and resolve the original slot; don't rewrite a guessed resume cursor or broaden fixed C1.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep the fixed single-subscription C1 carrier and its exact scope separate from per-partition or offline acknowledgement representations. Structural validation precedes authority and history checks; equal bytes copied across store or projection do not qualify resume. Reject incompatible data before slot adoption and preserve already verified original checkpoint custody.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

STREAM2 C1 acceptance requires verification of the existing fixed 260-byte single-subscription carrier, exact winning slot and same-scope authorized ACK continuity. A valid checksum under another projection or generation cannot advance progress. Leave resume or promotion disabled until a verified authorized case succeeds and the mismatch refuses without an unauthorized checkpoint.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Define the existing C1 scoped carrier within CDC, using actual allowed foundational/stream/WAL owner evidence rather than a codec/provider or SDK dependency to bless arbitrary new formats. Valid bytes alone do not establish authoritative progress. Reject incompatible scope or fields without invoking storage or reinterpreting offsets as own committed decisions.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-C1F03: Build an independent 260-byte C1 commit fixture for the established edition and a valid expected scope. Compare decoded generation and cursor against the build worksheet; append a single byte and in a separate mutation move intact bytes to the wrong parity slot. The negative controls refuse even with valid original checksum; retain fixture hashes and disposition, not an active subscription decision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Scoped offline and CDC continuity (R079) | Review section |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R129 | Review section |
| Requirements | L37: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R111 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R088 | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: Implementation handoff R088 | Review section |
| Concurrency | L25: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R115 | Review section |
| Recovery | L51: Failure decisions R115 | Review section |
| Serialization | L1: Contract: crates/samueldb-cdc/src/checkpoint_format.rs | Review section |
| Compatibility | L63: Release qualification relevance R124 | Review section |
| Observability | L39: Implementation sign-off evidence R107 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F8A4D8580A3AB0C67C19-94D5D9F4B6 | 39 | evidence_group |
| TEST-F8A4D8580A3AB0C67C19-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R088; L20: DecodeFixedC1 takes exact bytes and externally supplied expected scope/context. Require exactly 260 bytes, admitted SDBCDA01 edition, fixed enum/reserved values, canonical base-versus-commit fields, parity and CRC32C over bytes 0–255. Output structural candidate only, never an active subscription or proof of authenticated origin. Fixture generation 7 in slot B can pass a valid commit form; the same record in slot A fails even with recomputed CRC. Partition-coordinate maps belong to separately qu […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R129; L74: Define the existing C1 scoped carrier within CDC, using actual allowed foundational/stream/WAL owner evidence rather than a codec/provider or SDK dependency to bless arbitrary new formats. Valid bytes alone do not establish authoritative progress. Reject incompatible scope or fields without invoking storage or reinterpreting offsets as own committed decisions.; existing IDs TEST-F8A4D8580A3AB0C67C19-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R115; L56: A format-valid checkpoint with matching current scope, acknowledged delivery proof and qualified source continuity can be handed to the proper reader. If bytes validate but stream, epoch or projection differs, they do not authorize advance or replay. If backing publication is unresolved, preserve first proof and resolve the original slot; don't rewrite a guessed resume cursor or broaden fixed C1. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: R132-C1F03: Build an independent 260-byte C1 commit fixture for the established edition and a valid expected scope. Compare decoded generation and cursor against the build worksheet; append a single byte and in a separate mutation move intact bytes to the wrong parity slot. The negative controls refuse even with valid original checksum; retain fixture hashes and disposition, not an active subscription decision.; existing IDs TEST-F8A4D8580A3AB0C67C19-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact fixed C1 bytes and expected external scope/context -> structural candidate or refusal, not active resume authority.

Controlling and related design paths: [cdc.md](../../../docs/implementation/crates/cdc.md) · [cursor.contract.md](cursor.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [restart_resume.contract.md](../../samueldb-stream/src/restart_resume.contract.md).

### Normative behaviour and paired acceptance

**REQ-F8A4D8580A3AB0C67C19-R154-01.** C1 codec MUST enforce canonical registered base/commit variant and reserved fields even when CRC is valid.

**TEST-F8A4D8580A3AB0C67C19-R154-01 (NotRun; verifies REQ-F8A4D8580A3AB0C67C19-R154-01).** NotRun: Construct 260-byte fixture with noncanonical reserved field and recomputed CRC32C over bytes 0–255; decoder refuses.

**REQ-F8A4D8580A3AB0C67C19-R154-02.** C1 codec MUST reject wrong expected subscription definition digest and MUST NOT interpret multi-range partition maps as this fixed record.

**TEST-F8A4D8580A3AB0C67C19-R154-02 (NotRun; verifies REQ-F8A4D8580A3AB0C67C19-R154-02).** NotRun: Feed valid slot/parity record for different projection, plus appended partition list; reject scope mismatch and incorrect fixed size separately.

### Applicability and remaining decisions

C1 structural check only; authenticated origin, active checkpoint authority and source coverage are external.

**Open before D4:** Independent golden vectors and actual decoder remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Validate C1 edition before interpreting slot fields: exactly 260 bytes, LE integers, slot parity, active/retired and base/commit domain restrictions, CRC32C over 0..256, and externally expected immutable scope. In base state require zero extent/writer/file/ordinal/batch fields; do not require zero position or epochs, since inherited B1 values may be nonzero. Codec returns a structural candidate only; selection by authenticated source evidence remains outside.

Readiness: targeted design refinement only. C1 source/custody verification and store profile scope are still separately unapproved; no wire change. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md).

**REQ-F8A4D8580A3AB0C67C19-R193-01.** Base C1 decoding MUST preserve the B1 frontier even when cut-specific terminal fields are zero and never imply that successful CRC selects the authoritative slot.

**TEST-F8A4D8580A3AB0C67C19-R193-01 (NotRun; verifies REQ-F8A4D8580A3AB0C67C19-R193-01).** Construct exact base generation 0 in ACK.A with B1 position 41 and nonzero catalog/policy epochs, terminal fields zero; expect structural candidate with position 41. Set ordinal 1 and recompute CRC; structural reject before checkpoint selection.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** C1 source/custody verification and store profile scope are still separately unapproved; no wire change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use fixed existing 260-byte LE field layout, structural checks and CRC32C exact reflected loop; enforce scope and expected slot only under fixture input. Decoder reads no bytes until charged; encoder completes private array before output. No slot winner, proof, recovery or storage access.

Scoped only to C1-STRUCT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-F8A4D8580A3AB0C67C19-R195-01.** The C1 structural codec MUST exactly roundtrip valid scoped fixed byte fixtures, reject known structural defects regardless of valid CRC and never claim durable authority.

**TEST-F8A4D8580A3AB0C67C19-R195-01 (NotRun; verifies REQ-F8A4D8580A3AB0C67C19-R195-01).** C1S-01–06 all exact bytes, parity, CRC, wrong scope, malformed variant, length and grant negative cases.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/checkpoint_format.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): C1-STRUCT0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F8A4D8580A3AB0C67C19-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/checkpoint_format.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F8A4D8580A3AB0C67C19-R196-01 (NotRun; verifies REQ-F8A4D8580A3AB0C67C19-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/checkpoint_format.contract.md membership and scope C1-STRUCT0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-F8A4D8580A3AB0C67C19-R234-CDC-01.** Exact fixed 260-byte C1 structural codec offsets and LE, version, slot/status/cut/reserved, parity, base zero fields and expected base position, commit nonzero extent. CRC32C reflected polynomial exact, fixed checked work before input/read and CRC; validate scope after structural checks and CRC, no signing, storage or winning slot authority. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-F8A4D8580A3AB0C67C19-R234-CDC-01 (NotRun in design; verifies REQ-F8A4D8580A3AB0C67C19-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
