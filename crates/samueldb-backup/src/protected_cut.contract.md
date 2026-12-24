---
document_id: "SDB-DOC-17CAF46997079C652612"
title: "Contract: crates/samueldb-backup/src/protected_cut.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/protected_cut.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/protected_cut.contract.md"
implementation_path: "crates/samueldb-backup/src/protected_cut.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-17CAF46997079C652612-R154-01","REQ-17CAF46997079C652612-R154-02","REQ-17CAF46997079C652612-R163-01","REQ-17CAF46997079C652612-R193-01","REQ-17CAF46997079C652612-R196-01","REQ-17CAF46997079C652612-R197-01","REQ-17CAF46997079C652612-R197-02"]
test_ids: ["TEST-17CAF46997079C652612-1AF5B1B171","TEST-17CAF46997079C652612-5847B9D4D7","TEST-17CAF46997079C652612-R154-01","TEST-17CAF46997079C652612-R154-02","TEST-17CAF46997079C652612-R163-01","TEST-17CAF46997079C652612-R193-01","TEST-17CAF46997079C652612-R196-01","TEST-17CAF46997079C652612-R197-01","TEST-17CAF46997079C652612-R197-02"]
referenced_requirement_ids: ["P018"]
prior_document_sha256: "a7c4ab91f4ca7d341ec2b0086e06bcbe7c02c66ef700c6ea90b091db3bc2a4e0"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0192ecb319563d52ad89b2598d8d77f48686b7d2d1c32a60bef5c30f7a57c3a5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-17CAF46997079C652612-5847B9D4D7"],"verification":["TEST-17CAF46997079C652612-5847B9D4D7"]}}
paired_requirement_tests: [{"requirement":"REQ-17CAF46997079C652612-R154-01","test":"TEST-17CAF46997079C652612-R154-01","status":"NotRun"},{"requirement":"REQ-17CAF46997079C652612-R154-02","test":"TEST-17CAF46997079C652612-R154-02","status":"NotRun"},{"requirement":"REQ-17CAF46997079C652612-R163-01","test":"TEST-17CAF46997079C652612-R163-01","status":"NotRun"},{"requirement":"REQ-17CAF46997079C652612-R193-01","test":"TEST-17CAF46997079C652612-R193-01","status":"NotRun"},{"requirement":"REQ-17CAF46997079C652612-R196-01","test":"TEST-17CAF46997079C652612-R196-01","status":"NotRun"},{"requirement":"REQ-17CAF46997079C652612-R197-01","test":"TEST-17CAF46997079C652612-R197-01","status":"NotRun"},{"requirement":"REQ-17CAF46997079C652612-R197-02","test":"TEST-17CAF46997079C652612-R197-02","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Protected backup wrapper/key custody profile, cold target/source and independent outcome/freshness qualification remain held."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact verification-only attachment to approved BKP-CUT-V1. Actual protected restore, physical replica repair, media extraction, cryptographic digest/tag/key custody and real reader adoption remain unqualified. Rust NotRun."}
approved_design_scopes: ["BKP-CUT-V1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-backup/src/protected_cut.rs

**Revision 044 P018:** [Candidate refinement](../../../docs/implementation/254-p018-portable-protected-backup.md). Existing authority remains controlling.

**Proposed Safe Rust source, not implemented.** Owner: backup. [Profile](../../../docs/implementation/168-p1r1-protected-object-format.md) · [Authority and restore](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Pin exact cut and membership, construct and verify independent archive wrappers, and verify isolated read-only restore.

## Required acceptance
P06–P08; incomplete custody or stale grant cannot publish success.

## Portable archive and independently witnessed drills (R078)

Destination-only recovery requires evidence from fresh isolated handles without source authority or key-service dependency. Warm plaintext/cache or previous successful unwrap is not evidence. Cold destination denial may coexist with verified archive bytes.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Protected capture receives pinned exact verified cut, original wrapper bindings and separate authorized archive custody. Check inventory, obtain context-bound destination wraps while keeping immutable ciphertext bytes, verify complete protected coverage, then allow only the qualified publication operation. Reconcile interrupted stages privately without releasing in-use source pins. Fixture successful live unwrap plus missing archive authorization cannot publish protected backup or justify readable restore.

## Paired interface R091 · H09

[Integration rule H09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h09) · [Counterpart](../../../crates/samueldb-backup/src/lib.contract.md).

H09 consumer of admitted protected capture intent from backup/src/lib: revalidate exact pinned source cut and qualifying live unwrap plus distinct destination custody before each required wrap handoff, then verify full immutable ciphertext inventory and wrapper context. Abort private stage or preserve uncertain receipt identity as applicable. Fixture live unwrap succeeds but archive grant missing: no published backup and no fallback to copying live wrappers in place of archive wrappers.

## Implementation acceptance R094-STORAGE-23

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CUSTODY-COMPLETE: qualify frozen exact protected cut and independent current archive wraps bound to object/cut context, verify entire member inventory before limited publication. Fixture last wrapper can unwrap under live service but not under authorized cold archive destination; record protected capture/restore evidence separately, and do not report destination recoverable or reuse live wrap. Clean isolated stage on known refusal, preserving unresolved destination ownership.

## End-to-end schedule R098-S06-3

[Implementation schedule S06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s06) · [Step 1](../../../crates/samueldb-recovery/src/protected_authority.contract.md#end-to-end-schedule-r098-s06-1) · [Step 2](../../../crates/samueldb-storage-native/src/protected_frame.contract.md#end-to-end-schedule-r098-s06-2). Documentary acceptance only; not executed.

S06 protected archive, phase 3: consider only the qualified restricted protected capture/inspection tranche. After frame/member controls, supply independent archive wrapping custody for every exact member; control verifies all in fresh isolated destination, fault omits final destination wrapper while live service still can unwrap. No destination recoverability or complete protected publication from fallback live keys. Release isolated candidate resources on known refusal and hold only unresolved staging ownership on uncertainty.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: under restricted protected archive capture/inspection, record independently authorized cut, exact required object inventory and archive-specific wrapper evidence. Cold isolated control must not reuse live handles; script one final wrapper missing while runtime could still unwrap via source. No publish/recoverable status or silent old-key fallback permitted. Cleanup drains failed private custody buffers without deleting confirmed artifacts or freeing unresolved destination evidence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: under restricted protected capture require verified exact cut and security-owned separate archive-custody grants before copying existing immutable ciphertext and creating context-bound wrappers. Verify full independent archive dependency inventory before returning to backup publication owner. Live unwrap or valid source permission cannot fill missing destination custody; preserve possible publication evidence on ambiguity without activating P1R1 writes.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: exact qualified source cut and complete independent archive custody can be verified for existing restricted capture; successful source unwrap alone cannot report cold destination recoverability. Missing final wrapper is closure refusal; known-private staging drains on owner cleanup while uncertain published wrapper/ciphertext evidence stays scoped for Resolve. Do not swap live keys or auto-enable protected writes.

## Master clause reconciliation R118 M23-010

[Pinned master clause M23-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1129-L1129) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m23-010). Reviewed-partial; design only, runtime NotRun.

Protected archive custody verification must not accept a live runtime wrapper or a neighboring object's archive wrapper by shared key version, successful unrelated unwrap, or warm plaintext cache. Check archive/object/cut binding per required wrapper before declaring custody completeness. On missing expected wrapper, bytes may remain structurally sound while protected recoverability fails; fail restricted backup success without reusing live grants or widening writable support.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later restricted P1R1 protected capture/inspection requires separately qualified freshness, exact protected artifact custody and independent destination-side scoped grants for every required wrapper. Valid live unwrap and ciphertext bytes alone do not release destination recovery, protected writable promotion or authority. Missing cold custody stops capture/inspection success and preserves scoped uncertain destination work for resolution.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: consume qualified frozen source cut and security-owned context-bound custody plus storage/recovery evidence; do not import protected native framing internals or invoke serving writer authority to derive archive permission. Preserve immutable ciphertext and distinct archive wrappers as admitted by existing profile. Missing independent archive custody blocks success; warm source unwrap is not destination cold recovery proof.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet P1R1-COLD-ARCHIVE-CUSTODY, NotRun: restricted protected archive fixture independently inventories wrappers and ciphertext digests for exact authorized cut. Control fresh isolated destination resolves every archive wrapper; fault last wrapper missing while live/warm context can unwrap. Reviewer checks verified denied live dependency, exact no-plaintext-ready outcome and unmodified ciphertext. No protected writer, KMS product or production claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: Responsibility | Review section |
| Does not own | L71: Dependency and authority boundary R127 | Review section |
| Requirements | L27: literal candidate | Review context |
| Invariants | L45: literal candidate | Review context |
| Dependencies | L47: Build prerequisites and handoff R110 | Review section |
| Data model | L33: literal candidate | Review context |
| Interfaces | L13: Portable archive and independently witnessed drills (R078) | Review section |
| Behaviour | L75: literal candidate | Review context |
| Integration | L17: Implementation handoff R088 | Review section |
| Concurrency | L75: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L53: Failure decisions R113 | Review section |
| Recovery | L53: Failure decisions R113 | Review section |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L65: Release qualification relevance R122 | Review section |
| Observability | L41: Implementation sign-off evidence R104 | Review section |
| Testing | L10: Required acceptance | Review section |
| Acceptance criteria | L10: Required acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-17CAF46997079C652612-1AF5B1B171 | 41 | evidence_group |
| TEST-17CAF46997079C652612-5847B9D4D7 | 77 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L18–23, Implementation handoff R088; L22: Protected capture receives pinned exact verified cut, original wrapper bindings and separate authorized archive custody. Check inventory, obtain context-bound destination wraps while keeping immutable ciphertext bytes, verify complete protected coverage, then allow only the qualified publication operation. Reconcile interrupted stages privately without releasing in-use source pins. Fixture successful live unwrap plus missing archive authorization cannot publish protected backup or justify readab […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L72–77, Dependency and authority boundary R127; L76: Dependency and authority boundary: consume qualified frozen source cut and security-owned context-bound custody plus storage/recovery evidence; do not import protected native framing internals or invoke serving writer authority to derive archive permission. Preserve immutable ciphertext and distinct archive wrappers as admitted by existing profile. Missing independent archive custody blocks success; warm source unwrap is not destination cold recovery proof.; existing IDs TEST-17CAF46997079C652612-5847B9D4D7 | Review applicability and completeness |
| Failure/recovery | L54–59, Failure decisions R113; L58: Failure decisions: exact qualified source cut and complete independent archive custody can be verified for existing restricted capture; successful source unwrap alone cannot report cold destination recoverability. Missing final wrapper is closure refusal; known-private staging drains on owner cleanup while uncertain published wrapper/ciphertext evidence stays scoped for Resolve. Do not swap live keys or auto-enable protected writes. | Review applicability and completeness |
| Acceptance evidence | L78–84, Implementation evidence packet R132; L82: Worksheet P1R1-COLD-ARCHIVE-CUSTODY, NotRun: restricted protected archive fixture independently inventories wrappers and ciphertext digests for exact authorized cut. Control fresh isolated destination resolves every archive wrapper; fault last wrapper missing while live/warm context can unwrap. Reviewer checks verified denied live dependency, exact no-plaintext-ready outcome and unmodified ciphertext. No protected writer, KMS product or production claim.; existing IDs TEST-17CAF46997079C652612-5847B9D4D7 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned verified protected-object cut and distinct authorized archive custody -> verified immutable ciphertext inventory/wrap evidence.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [lib.contract.md](lib.contract.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

### Normative behaviour and paired acceptance

**REQ-17CAF46997079C652612-R154-01.** Protected capture MUST reject live unwrap authority as substitute for archive destination-wrap authority.

**TEST-17CAF46997079C652612-R154-01 (NotRun; verifies REQ-17CAF46997079C652612-R154-01).** NotRun: Permit live source unwrap and deny archive custody; no published protected backup despite verified ciphertext.

**REQ-17CAF46997079C652612-R154-02.** Protected cut MUST qualify cold destination recovery independently of warmed source cache or prior live unwrap.

**TEST-17CAF46997079C652612-R154-02 (NotRun; verifies REQ-17CAF46997079C652612-R154-02).** NotRun: Clear source key cache and deny destination fresh key access; verified bytes may remain valid but isolated readable restore does not pass.

### Applicability and remaining decisions

P1R1 only; wrapper context and destination custody established by existing security owner.

**Open before D4:** Actual wrapper/keys and independent cold recovery drill remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Protected cut MUST bind source incarnation, authenticated eligible cut and outcome witness, current custody authority and full member evidence; readable identical bytes do not establish freshness. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-17CAF46997079C652612-R163-01.** Protected cut MUST bind source incarnation, authenticated eligible cut and outcome witness, current custody authority and full member evidence; readable identical bytes do not establish freshness.

**TEST-17CAF46997079C652612-R163-01 (NotRun; verifies REQ-17CAF46997079C652612-R163-01).** Old authenticated cut and current requested cut share object bytes; no current authority match exists, so reject the current-cut request.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Protected cut staging must retain a destination custody descriptor tied to the exact cut, target scope and permitted wrapper profile as distinct from source live access. If destination custody changes between staging and publication, do not reuse earlier cold verification under the new destination. Confirm original outcome and all member identities before isolated read-only restoration; unknown publication retains original protections.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md).

**REQ-17CAF46997079C652612-R193-01.** Protected cut MUST invalidate only the affected proposal when destination custody evidence changes, not convert source unwrap ability or prior warm reads into proof of cold destination eligibility.

**TEST-17CAF46997079C652612-R193-01 (NotRun; verifies REQ-17CAF46997079C652612-R193-01).** Stage protected candidate with destination authority D1 and source A; switch destination to D2 while source live unwrap remains possible. No published verified artifact or cold-read claim. Retain original resource/retention obligations until qualified settlement.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Protected backup wrapper/key custody profile, cold target/source and independent outcome/freshness qualification remain held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure protected custody plan accepts independent synthetic source/cut/member and original outcome identities; independently authorized destination-wrapper scope/epoch and complete cold-target verification evidence from a declared separate fixture authority, not live unwrap or cached source proof. Compare exact source/cut/destination tuples and ordered member identities against expected complete inventory; exact cold evidence must cover every required wrapper and member with same destination epoch and verified isolated read-only condition (no plaintext bytes, cryptographic keys, decryption, signature or provider operations in this model). Positive custody-evidence Match record only, separate from actual protected recoverability/cryptography; missing cold proof, wrong target or unresolved outcome refuse. Do not derive verified signature/custody from raw data. Return private fixed report/source-independent copies, original holds retained externally.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-17CAF46997079C652612-R196-01.** Protected-cut planner MUST positively reconcile matching independently admitted cold destination evidence without converting source-live readability into protected backup qualification.

**TEST-17CAF46997079C652612-R196-01 (NotRun; verifies REQ-17CAF46997079C652612-R196-01).** BC-04: source A cut C outcome R, destination D epoch2, two expected member proofs and matching cold isolated target evidence → private tuple Match. Change destination epoch3, remove cold proof or outcome unresolved: Incomplete/Mismatch, no restore or artifact. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-backup/src/protected_cut.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): BKP-CUT-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-17CAF46997079C652612-R197-01.** Preserve exact approved role crates/samueldb-backup/src/protected_cut.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-17CAF46997079C652612-R197-01 (NotRun; verifies REQ-17CAF46997079C652612-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-backup/src/protected_cut.contract.md membership and scope BKP-CUT-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-backup/src/protected_cut.rs under exact default-off bkp-cut-v1 selected native library/unit invocation, relative path ../../../tests/integration/protected_media_and_replica_evidence.rs resolves to original tests/integration/protected_media_and_replica_evidence.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun. Source-local test obligations: Invoke actual pure protected custody-evidence comparator through private child; compare exact admitted source/cut/revision/target and complete wrapper proof.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [protected_media_and_replica_evidence.contract.md](../../../tests/integration/protected_media_and_replica_evidence.contract.md) · [protected_cut.contract.md](protected_cut.contract.md).

**REQ-17CAF46997079C652612-R197-02.** BKP-CUT-V1 source leaf MUST bind its private child to the exact scoped semantic operation and expose no live effect.

**TEST-17CAF46997079C652612-R197-02 (NotRun; verifies REQ-17CAF46997079C652612-R197-02).** PC-SOURCE01: Invoke actual pure protected custody-evidence comparator through private child; compare exact admitted source/cut/revision/target and complete wrapper proof. Actual source-local Rust invocation NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact verification-only attachment to approved BKP-CUT-V1. Actual protected restore, physical replica repair, media extraction, cryptographic digest/tag/key custody and real reader adoption remain unqualified. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-17CAF46997079C652612-R235-FIXTURE-01.** Exact independent admitted cold isolated read-only destination evidence, complete wrapper/member tuple and resolved original outcome, no keys, crypto or recoverability. Prior broader runtime and protected cryptographic activation remain held.

**TEST-17CAF46997079C652612-R235-FIXTURE-01 (NotRun in design; verifies REQ-17CAF46997079C652612-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
