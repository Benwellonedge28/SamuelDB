---
document_id: "SDB-DOC-F8A4D8580A3AB0C67C19"
title: "Contract: crates/samueldb-cdc/src/checkpoint_format.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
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
requirement_ids: ["REQ-F8A4D8580A3AB0C67C19-R154-01","REQ-F8A4D8580A3AB0C67C19-R154-02"]
test_ids: ["TEST-F8A4D8580A3AB0C67C19-94D5D9F4B6","TEST-F8A4D8580A3AB0C67C19-0DE88809FB","TEST-F8A4D8580A3AB0C67C19-R154-01","TEST-F8A4D8580A3AB0C67C19-R154-02"]
referenced_requirement_ids: ["F08"]
prior_document_sha256: "1cba38bb2cbb8cee4ee13025f5fe09f4e8d5dd4a62d36a29ba52d6d1cc7b115a"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "42d902e9bb892d622394c14920a593fd92014a4bd6ba130646edba0e02a4753e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F8A4D8580A3AB0C67C19-0DE88809FB"],"verification":["TEST-F8A4D8580A3AB0C67C19-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-F8A4D8580A3AB0C67C19-R154-01","test":"TEST-F8A4D8580A3AB0C67C19-R154-01","status":"NotRun"},{"requirement":"REQ-F8A4D8580A3AB0C67C19-R154-02","test":"TEST-F8A4D8580A3AB0C67C19-R154-02","status":"NotRun"}]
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
