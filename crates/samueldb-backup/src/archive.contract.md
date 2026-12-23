---
document_id: "SDB-DOC-F1619E4FC4D194882A14"
title: "Rust contract: crates/samueldb-backup/src/archive.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 173
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/archive.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/archive.contract.md"
implementation_path: "crates/samueldb-backup/src/archive.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F1619E4FC4D194882A14-9E73E878F3","REQ-F1619E4FC4D194882A14-53D0C7ED15","REQ-F1619E4FC4D194882A14-R154-01","REQ-F1619E4FC4D194882A14-R154-02","REQ-F1619E4FC4D194882A14-R162-01","REQ-F1619E4FC4D194882A14-R163-01","REQ-F1619E4FC4D194882A14-R173-01"]
test_ids: ["TEST-F1619E4FC4D194882A14-2B1D6194EB","TEST-F1619E4FC4D194882A14-045C4D0ACB","TEST-F1619E4FC4D194882A14-65BCA1FC25","TEST-F1619E4FC4D194882A14-R154-01","TEST-F1619E4FC4D194882A14-R154-02","TEST-F1619E4FC4D194882A14-R162-01","TEST-F1619E4FC4D194882A14-R163-01","TEST-F1619E4FC4D194882A14-R173-01"]
referenced_requirement_ids: ["F19","F58","F64","F75"]
prior_document_sha256: "a5d7404620670743ccedc10e67767f68a5fb015a9b0af504eeeb226fd4b3d2d7"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f9831af1fa9b8dfd75bd786ded79e8de523ae920d89c39fc9a38b76c359c0870"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F1619E4FC4D194882A14-9E73E878F3","REQ-F1619E4FC4D194882A14-53D0C7ED15"],"dependency":["TEST-F1619E4FC4D194882A14-65BCA1FC25"],"verification":["TEST-F1619E4FC4D194882A14-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-F1619E4FC4D194882A14-R154-01","test":"TEST-F1619E4FC4D194882A14-R154-01","status":"NotRun"},{"requirement":"REQ-F1619E4FC4D194882A14-R154-02","test":"TEST-F1619E4FC4D194882A14-R154-02","status":"NotRun"},{"requirement":"REQ-F1619E4FC4D194882A14-R162-01","test":"TEST-F1619E4FC4D194882A14-R162-01","status":"NotRun"},{"requirement":"REQ-F1619E4FC4D194882A14-R163-01","test":"TEST-F1619E4FC4D194882A14-R163-01","status":"NotRun"},{"requirement":"REQ-F1619E4FC4D194882A14-R173-01","test":"TEST-F1619E4FC4D194882A14-R173-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-backup/src/archive.rs

**D1C-B1 seam:** Accept only the canonical exact member set, with checked lengths and digest domains; the bundle parser provides no caller-controlled extraction path and no write authority. [B1 specification](../../../docs/implementation/77-d1c-b1-archive-byte-format.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/archive.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified data cut or receipt sequence and approved policy → ordered archive descriptor

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Stage and verify full chain, source/key scope and snapshot cut before claiming complete

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt or Unsupported on chain gap or incomparable profile

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove one required descriptor and verify no complete archive
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Shared backup bytes and independent archive authority (R076)

BACKUP-SHARE1 optionally reuses immutable internal backing bytes only within an exactly matched qualified class, scope/key, residency and lifecycle domain. Verify complete byte identity; hash/index match is not logical membership authority. Publish each logical archive edge (archive digest, member identity, expected bytes, lineage and custody generation) only after independent verification and an authoritative backing pin. Standalone portable B1 still emits every required byte.

## Portable archive and independently witnessed drills (R078)

A standalone portable export materializes and verifies each required byte despite internal backing reuse. Never outbound a manifest with private local handles. External dependencies require a different explicitly registered profile; missing shared blob cannot seal self-contained archive.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input live exact B1 cut, output grant and fresh authorized destination reference; output published archive receipt or unresolved publication. Bound planned length, stream each ordered required entry once, verify destination independently, then apply existing fresh no-overwrite and namespace barriers. Release source pins only after their owned reads drain; uncertain destination remains for matching proof rather than deletion. Existing destination with another identity never becomes this archive.

## Paired interface R089 · S06

[Integration rule S06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s06) · [Counterpart](../../../crates/samueldb-backup/src/snapshot.contract.md).

S06 consumer of backup/src/snapshot: validate exact generation and complete frozen B1 inventory before copy, then verify ordered bytes, independently read staged destination and perform fresh no-overwrite publication with parent proof. Drain borrowed source reads before releasing capture pins; lost publish resolves by exact attempt and artifact identity. Fixture append after lease issuance never enters B1; source buffer synthesized by cutting framed WAL back to header is refused upstream.

## Implementation acceptance R094-STORAGE-20

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate FRESH-DESTINATION: stage exact ordered B1 members under one authorized fresh output identity, independently verify length/digest, then require approved no-overwrite publish and parent proof. Fault create conflicting destination after staging but before install; refuse without modifying it. If publish reply lost and target matches expected digest, resolve using authorized exact attempt and destination, not digest alone or automatic overwrite.

## End-to-end schedule R098-S04-2

[Implementation schedule S04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s04) · [Step 1](../../../crates/samueldb-backup/src/snapshot.contract.md#end-to-end-schedule-r098-s04-1) · [Step 3](../../../crates/samueldb-backup/src/restore.contract.md#end-to-end-schedule-r098-s04-3). Documentary acceptance only; not executed.

S04 export, phase 2: stream frozen B1 members to fresh authorized destination; independently verify ordered exact digests/member lengths then run qualified no-overwrite and parent barriers. Interrupt after authorized rename may have landed, delaying reply; mark publication unresolved, preserve destination attempt and require exact resolution, with no overwrite or recapture. Previously borrowed source readers may drain only once; sealed bytes remain unchanged.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: qualify B1 export target with instrumented fresh destination, checked budget and independent archive fixture digest, then schedule lost parent barrier after possible publish. Expected outcome is original unresolved publication, not trusted digest from an advisory alias. Replacement occupant must not be overwritten or deleted. Only complete approved bytes and confirmed owner proof can pass; keep unresolved attempt scope and return only drained staging credits.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: after exact B1 snapshot and destination custody authorization, consume read-only frozen members and qualified storage-api destination guarantees; privately pack and verify exact bytes, then invoke approved fresh publication and parent proof. Export physical B1 independently of AP1 logical archive crate. If destination barrier/identity is unknown, preserve attempt rather than overwriting alternate alias or reusing different capture.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: B1 candidate copied/verified privately may be discarded only on proved no publication and after owned readers drain. Lost destination publish/parent proof keeps original destination and artifact identity for backup publication owner; do not overwrite alias, recapture newer cut or treat bytes readable as intended receipt. Confirmed exact publication proves artifact only; isolated restore/custody and promotion have separate owners and gates.

## Master clause reconciliation R117 M23-002

[Pinned master clause M23-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1121-L1121) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m23-002). Reviewed-partial; design only, runtime NotRun.

For full B1 capture, independently determine artifact completeness against captured authorized cut inventory, not number of bytes successfully copied. If copy work is resumed after a process interruption in any later qualified implementation, bind the attempt to exact prior frozen scope and compare retained destination contents; a renewed current cut is a separate artifact, never a repair of old full-backup proof. Existing limited B1 staging rules still gate actual resume and publication.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: B1 artifact becomes publishable only after verified frozen source, exact fresh authorized destination and independently checked complete bytes under required file/namespace guarantees. A verified stage or lost parent barrier gives no published artifact receipt. Keep original destination and scoped candidate protected until owner proof; do not overwrite, infer publication from alias or restart from newer source cut as same backup.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: physical B1 export uses scoped backup-owned cut plus approved checkpoint/WAL, storage-api destination operations and security custody. Do not add direct archive-format AP1 codec, concrete native provider or migration/publication shortcuts. Missing same-attempt destination proof or incomplete frozen ownership leaves archive unqualified, even when temporary bytes are readable; exact fresh authorized publication remains required.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet B1-INSTALL-LOST-REPLY, NotRun: stage verified complete frozen bundle to eligible fresh destination, simulate possible install but lost parent barrier response, and compare to complete known control. Independent artifact digest, exact operation scope and destination identity anchor expected outcome. Reviewer requires no Published receipt from readable file, no new copy over possible artifact and no source modification. Preserve original attempt until matched publication proof.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: Shared backup bytes and independent archive authority (R076) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R112 | Review section |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F1619E4FC4D194882A14-9E73E878F3 | 14 | requirement_group |
| REQ-F1619E4FC4D194882A14-53D0C7ED15 | 19 | requirement_group |
| TEST-F1619E4FC4D194882A14-2B1D6194EB | 24 | evidence_group |
| TEST-F1619E4FC4D194882A14-045C4D0ACB | 61 | evidence_group |
| TEST-F1619E4FC4D194882A14-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: Input live exact B1 cut, output grant and fresh authorized destination reference; output published archive receipt or unresolved publication. Bound planned length, stream each ordered required entry once, verify destination independently, then apply existing fresh no-overwrite and namespace barriers. Release source pins only after their owned reads drain; uncertain destination remains for matching proof rather than deletion. Existing destination with another identity never becomes this archive. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Stage and verify full chain, source/key scope and snapshot cut before claiming complete; existing IDs REQ-F1619E4FC4D194882A14-9E73E878F3, REQ-F1619E4FC4D194882A14-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Dependency check: physical B1 export uses scoped backup-owned cut plus approved checkpoint/WAL, storage-api destination operations and security custody. Do not add direct archive-format AP1 codec, concrete native provider or migration/publication shortcuts. Missing same-attempt destination proof or incomplete frozen ownership leaves archive unqualified, even when temporary bytes are readable; exact fresh authorized publication remains required.; existing IDs TEST-F1619E4FC4D194882A14-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R112; L78: Failure-decision sheet: B1 candidate copied/verified privately may be discarded only on proved no publication and after owned readers drain. Lost destination publish/parent proof keeps original destination and artifact identity for backup publication owner; do not overwrite alias, recapture newer cut or treat bytes readable as intended receipt. Confirmed exact publication proves artifact only; isolated restore/custody and promotion have separate owners and gates. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: Worksheet B1-INSTALL-LOST-REPLY, NotRun: stage verified complete frozen bundle to eligible fresh destination, simulate possible install but lost parent barrier response, and compare to complete known control. Independent artifact digest, exact operation scope and destination identity anchor expected outcome. Reviewer requires no Published receipt from readable file, no new copy over possible artifact and no source modification. Preserve original attempt until matched publication proof.; existing IDs TEST-F1619E4FC4D194882A14-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F1619E4FC4D194882A14-9E73E878F3, REQ-F1619E4FC4D194882A14-53D0C7ED15 and existing verification identifiers TEST-F1619E4FC4D194882A14-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified cut/receipt sequence and policy -> ordered archive descriptor and complete/incomplete evidence.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [backup.contract.md](backup.contract.md) · [verification.contract.md](verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-F1619E4FC4D194882A14-R154-01.** Archive descriptor MUST bind every required occurrence to source, key scope and ordered extent.

**TEST-F1619E4FC4D194882A14-R154-01 (NotRun; verifies REQ-F1619E4FC4D194882A14-R154-01).** NotRun: Replace required descriptor with byte-identical object from another source scope; completion denied despite equal digests.

**REQ-F1619E4FC4D194882A14-R154-02.** Archive construction MUST refuse gaps in required chain before claiming complete.

**TEST-F1619E4FC4D194882A14-R154-02 (NotRun; verifies REQ-F1619E4FC4D194882A14-R154-02).** NotRun: Insert later valid descriptor after one missing interval; report incomplete and preserve private stage without a restorable claim.

### Applicability and remaining decisions

Archive descriptor does not grant restoration or writer promotion.

**Open before D4:** Archive-specific framing and independent coverage tests remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-F1619E4FC4D194882A14-R162-01.** Archive staging MUST reject an existing immutable destination and report published only after exact file content barrier, qualified same-parent publication and containing-directory evidence, retaining original staging identity on ambiguity.

**TEST-F1619E4FC4D194882A14-R162-01 (NotRun; verifies REQ-F1619E4FC4D194882A14-R162-01).** NotRun: Lose only directory barrier outcome after possible publication in a synthetic root; content readable does not authorize a duplicate name or Published, and prior verified archive remains intact.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Archive MUST refuse wrong archival custody context even when ciphertext identity, content and size match; it MUST NOT use live or unprotected fallback. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-F1619E4FC4D194882A14-R163-01.** Archive MUST refuse wrong archival custody context even when ciphertext identity, content and size match; it MUST NOT use live or unprotected fallback.

**TEST-F1619E4FC4D194882A14-R163-01 (NotRun; verifies REQ-F1619E4FC4D194882A14-R163-01).** Supply member and wrapper from matching data bytes but wrapper belongs to another archive; refuse qualification without live key lookup or plaintext output.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [verification.contract.md](verification.contract.md).

**REQ-F1619E4FC4D194882A14-R173-01.** MUST distinguish a closed AP1 structural report from provider-owned durable backup and publication evidence. AP1 path/member closure alone cannot imply synced source, independently pinned coherent checkpoint, or qualified durable format.

**TEST-F1619E4FC4D194882A14-R173-01 (NotRun; verifies REQ-F1619E4FC4D194882A14-R173-01).** NotRun: A closed AP1 fixture has complete files but no authoritative source checkpoint or destination publication evidence. Archive report does not mark backup successful or qualified for recovery.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 238 — Detached B1/H1 exact reference fixture

B1-ID1 136-byte header, exact selected 1.1 flags1, 68-byte ordered member prefixes, exact legal kind/pair roles, mandatory singleton closure, no duplicate pair, nonempty bounded payload, exact registered StorageApi-forwarded B1Member/B1Bundle hashes and EOF. Detached archive view only. Independent Doc67/80 2009-byte literal actual local parser and private assembly roundtrip pass; byte tamper refusal. Publication barriers and actual destination authority not provided.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — Exact retained-source archive observation

Rev239 legacy/default-absent source regression exercises missing bootstrap under independently named media/cut and verifies no manifest/roster/active read occurs before typed refusal. Existing independent literal B1 reserve-only test preserved. Native exact source comparison independently tested by local scratch fixture; its concrete Native dependency is not added to Backup or active host graph. All archive proof remains detached and read-only.
