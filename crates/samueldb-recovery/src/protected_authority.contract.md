---
document_id: "SDB-DOC-95236197B7A7C7F74F5D"
title: "Contract: crates/samueldb-recovery/src/protected_authority.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/protected_authority.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/protected_authority.contract.md"
implementation_path: "crates/samueldb-recovery/src/protected_authority.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-95236197B7A7C7F74F5D-R151-01","REQ-95236197B7A7C7F74F5D-R151-02","REQ-95236197B7A7C7F74F5D-R163-01","REQ-95236197B7A7C7F74F5D-R165-01","REQ-95236197B7A7C7F74F5D-R193-01","REQ-95236197B7A7C7F74F5D-R196-01","REQ-95236197B7A7C7F74F5D-R197-01","REQ-95236197B7A7C7F74F5D-R197-02","REQ-95236197B7A7C7F74F5D-R222-01"]
test_ids: ["TEST-95236197B7A7C7F74F5D-1307838DCB","TEST-95236197B7A7C7F74F5D-80780B3686","TEST-95236197B7A7C7F74F5D-R151-01","TEST-95236197B7A7C7F74F5D-R151-02","TEST-95236197B7A7C7F74F5D-R163-01","TEST-95236197B7A7C7F74F5D-R165-01","TEST-95236197B7A7C7F74F5D-R193-01","TEST-95236197B7A7C7F74F5D-R196-01","TEST-95236197B7A7C7F74F5D-R197-01","TEST-95236197B7A7C7F74F5D-R197-02","TEST-95236197B7A7C7F74F5D-R222-01"]
referenced_requirement_ids: ["P011","P012","P099"]
prior_document_sha256: "bd9e8436def4ee33487e59181776914a469949fb68082c55d35c7ed5db6ef507"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3b50aeb06f3d7527516150f615e59bb0944484ac35f90585ee110da1a01c8fd3"
paired_requirement_tests: [{"requirement":"REQ-95236197B7A7C7F74F5D-R151-01","test":"TEST-95236197B7A7C7F74F5D-R151-01","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R151-02","test":"TEST-95236197B7A7C7F74F5D-R151-02","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R163-01","test":"TEST-95236197B7A7C7F74F5D-R163-01","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R165-01","test":"TEST-95236197B7A7C7F74F5D-R165-01","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R193-01","test":"TEST-95236197B7A7C7F74F5D-R193-01","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R196-01","test":"TEST-95236197B7A7C7F74F5D-R196-01","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R197-01","test":"TEST-95236197B7A7C7F74F5D-R197-01","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R197-02","test":"TEST-95236197B7A7C7F74F5D-R197-02","status":"NotRun"},{"requirement":"REQ-95236197B7A7C7F74F5D-R222-01","test":"TEST-95236197B7A7C7F74F5D-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Selected protected provider/authority and current freshness/writer proof prerequisites still held; no new cryptographic construction."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun."}
approved_design_scopes: ["REC-EVIDENCE-V1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-recovery/src/protected_authority.rs

**Revision 042 P012:** [Candidate refinement](../../../docs/implementation/214-p012-protected-wal-frontier.md). Existing authority remains controlling.

**Revision 041 P011:** [Controlling candidate refinement](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md); no authority transfer.

**Proposed Safe Rust source, not implemented.** Owner: recovery. [Profile](../../../docs/implementation/168-p1r1-protected-object-format.md) · [Authority and restore](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Reconcile current protected root, authenticated bootstrap, exact WAL frontier and external freshness decision.

## Required acceptance
P04/P10/P12; no implicit stale root fallback.

## Restart-safe rewrap runs (R072)

Resolve a rewrap crash using the same authoritative operation/manifest decision and exact target epoch. Crash after CAS before progress publication is reconciled once from receipt; readable staged wrapper, provider success alone, or presence of only a newer key cannot establish publication. Stale runs cannot resume under a different epoch.

## Protected freshness remains independent of readable bytes (R082)

Reconcile current live freshness independently before treating authenticated encrypted members as current state. Pin exact provider/scope and compare authority generation, writer fence, key epoch, manifest identity and required WAL boundary; treat an exact verified historical root as available only through its separately authorized history path. If live freshness is unavailable, neither a valid local MAC nor a previous authority answer bootstraps current live authority after restart. An unresolved rewrap cannot replace the required frontier; this does not enable protected writable promotion.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-032](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-032), [M13-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-014), [M39-181](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-181).

Use separately approved freshness and context-bound custody proof under the existing protected profile. Reject a correctly formatted but stale wrapper paired with a later authenticated root; do not retry against historical keys as a current-live fallback. If retained historical custody remains authorized, secure erasure cannot be reported simply because the active wrapper changed. This does not enable writable promotion.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Protected root Resolve receives pinned external freshness provider, admitted exact operation and authenticated root candidate. Check trust binding, writer fence, key epoch and exact manifest/WAL evidence before interpreting ambiguous publication; preserve old authority only if proved still required rather than merely readable. Release private unwrap grants on refusal, never erase necessary evidence. Fixture local ciphertext valid under its old root plus unreachable freshness service does not permit current live open.

## Paired interface R089 · S09

[Integration rule S09](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s09) · [Counterpart](../../../crates/samueldb-storage-native/src/protected_frame.contract.md).

S09 consumer of storage-native/src/protected_frame authentication evidence through existing storage interface: first qualify current external freshness/root and custody, then require independently expected full member coverage and matching object facts. No bootstrap from only authenticated old bytes, and no current write/adoption if freshness unresolved. Release failed private unwrap grants without dropping root evidence. Fixture authentic stale root with unavailable freshness does not become current read/write; separate qualified historical inspection remains distinct.

## Implementation acceptance R096-STORAGE-09

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CURRENT-ROOT-NOT-LOCAL-FRESHNESS: use valid authentically protected older root then inject loss of trusted freshness response for proposed newer authority. Reopen cannot choose old local root as current, upload new writer credentials, or reuse wrong wrapper. Preserve current attempt and required scoped evidence while releasing drained grant buffers. Authorized independent historical inspection can still assess old history under its own rules; it must produce no live-read or writer readiness.

## End-to-end schedule R098-S06-1

[Implementation schedule S06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s06) · [Step 2](../../../crates/samueldb-storage-native/src/protected_frame.contract.md#end-to-end-schedule-r098-s06-2) · [Step 3](../../../crates/samueldb-backup/src/protected_cut.contract.md#end-to-end-schedule-r098-s06-3). Documentary acceptance only; not executed.

S06 protected source, phase 1: before protected current open, query authorized independent scope-bound freshness and exact root/fence/epoch proof. Script one authenticated stale root with loss of current freshness provider and one control with exact current proof. Stale readable bytes cannot authorize current live open; release rejected private unwrap grants, retain resolution dependencies. No protected writable qualification or substitute offline authority follows.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: at named restricted P1R1 authority verification, instrument selected scope, independently trusted freshness result, expected wrapper/key epoch and exact WAL/frontier verdict without exposing key material. Script reachable authentic old root with current authority unavailable. No current ready, unwrap of unrelated scope or silent substitution permitted. Authorized historical inspection is separate, and successful control verifies only restricted profile, not writable promotion.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: receive already authorized trust/freshness and candidate context through composition and existing storage scope instead of adding direct native/security import. Match current protected root/epoch, expected closure and exact required WAL evidence before interpreting outcome. Missing external freshness or custody remains isolated; a historic authentic object may qualify separate historical inspection, not current open or protected writable readiness.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: authenticated current protected root needs independently proved freshness, exact required context and qualified custody before serving eligibility. Valid old ciphertext with unavailable current freshness is not permission to open current or alternate root; do not derive from local MAC. Return private unwrap or read grants on refusal, keep scoped ambiguity evidence. Separately authorized historical read remains distinct and this does not activate writable P1R1.

## Master clause reconciliation R120 M12-032

[Pinned master clause M12-032](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L649-L649) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m12-032). Reviewed-partial; design only, runtime NotRun.

Encrypted storage reopen must establish current independent authority before treating successful contextual decryption as evidence that protected material belongs to selected root. Failed or denied decryption conveys no plaintext and does not identify a replacement range to search in old roots. Distinguish current freshness failure, valid separately authorized historical root, and unexpected scoped custody outage; none licenses fallback to weaker storage or automatic writable protection.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: restricted protected verification requires independently qualified external freshness, exact current root and wrapper/key context, plus applicable evidenced frontier. Authentic historic bytes or correct old key cannot release current-open, especially while freshness owner unavailable. Remain isolated and release private failed unwrap work; requalify same live authority with matching custody, or explicitly authorize separate history scope, never protective write promotion.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: receive scoped independently qualified external freshness and custody/context evidence through existing owning composition/provider contracts; recovery's allowed StoragePort, checkpoint, WAL, catalog and transaction inputs handle own phases. No direct platform/security/native edge to auto-acquire keys or bootstrap authority. Unavailable external proof keeps selected current scope isolated; valid older protected history does not establish live access.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet P1R1-FRESHNESS-INDEPENDENCE, NotRun: authenticated older protected bytes and verified historical key control, but deny pinned current freshness authority for attempted live reopen. Independent expected role/fence/manifest lineage shows no current proof. Reviewer checks old root not promoted, no fallback unwrap or writes, and discarded transient leases. Separately authorized historical inspection is not current readiness or P1R1 writable qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L21: literal candidate | Review context |
| Ownership | L1: Contract: crates/samueldb-recovery/src/protected_authority.rs | Review section |
| Does not own | L1: Contract: crates/samueldb-recovery/src/protected_authority.rs | Review section |
| Requirements | L23: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L33: literal candidate | Review context |
| Dependencies | L59: Build prerequisites and handoff R110 | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L29: Implementation handoff R088 | Review section |
| Behaviour | L27: literal candidate | Review context |
| Integration | L29: Implementation handoff R088 | Review section |
| Concurrency | L21: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L65: Failure decisions R113 | Review section |
| Recovery | L1: Contract: crates/samueldb-recovery/src/protected_authority.rs | Review section |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L77: Release qualification relevance R123 | Review section |
| Observability | L53: Implementation sign-off evidence R104 | Review section |
| Testing | L12: Required acceptance | Review section |
| Acceptance criteria | L12: Required acceptance | Review section |
| Traceability | L23: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-95236197B7A7C7F74F5D-1307838DCB | 53 | evidence_group |
| TEST-95236197B7A7C7F74F5D-80780B3686 | 89 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume authenticated bootstrap and exact current protected candidate root under P1R1 plus separate trusted freshness, custody epoch, fence and required WAL evidence. Resolve original protected adoption/rewrap operation using matching authoritative manifest receipt; history inspection separately authorized, never live fallback.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [protected_frame.contract.md](../../samueldb-storage-native/src/protected_frame.contract.md) · [recovery_state.contract.md](recovery_state.contract.md).

### Normative behaviour and paired verification

**REQ-95236197B7A7C7F74F5D-R151-01.** MUST verify live freshness independently of decryptability or MAC, binding exact provider, scope, authority generation, fence, key epoch, manifest and required WAL frontier. Missing current freshness blocks current ordinary readiness even if an older ciphertext authenticates.

**TEST-95236197B7A7C7F74F5D-R151-01 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R151-01).** Keep valid authentic root R7 and wrapper K7 on disk, current independently identified root R8 requires K8; make freshness service unreachable. Current open remains blocked, no stale write/read or key downgrade. An explicitly authorized historical inspection of R7 may report only historical status, never current live permission.

**REQ-95236197B7A7C7F74F5D-R151-02.** MUST reconcile interrupted rewrap with original operation and exact manifest CAS/receipt and epoch; a staged wrapper, provider success signal or newer key by itself cannot prove publication. Retain necessary historical custody/evidence, release failed private unwrap grants, and forbid resuming a stale attempt under a different epoch.

**TEST-95236197B7A7C7F74F5D-R151-02 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R151-02).** Inject crash after CAS could have succeeded but before run-progress publication. Present staged wrapper K9 and provider success without verified receipt: state remains unresolved and no protected write promotion. Supply matched receipt for original root/operation and epoch, reconcile once; delayed callback under K10 cannot finish K9 attempt or declare legacy erasure.

### Applicability and open decisions

Only separately qualified protected provider/authority profile; not implied by D1C plain recovery; does not grant protected writable promotion or authorize key rotation.

**Open before D4:** Freshness provider qualification, concrete key custody integration, authority-binding and protected fault harness remain independently reviewed.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-95236197B7A7C7F74F5D-R163-01.** Protected recovery authority MUST resolve the original conditional operation against authoritative current evidence, including authoritative ancestry or original decision proof if the root moved again; allocation-only evidence settles the exact allocation and never infers a Commit, TxAbort or fresh admission.

**TEST-95236197B7A7C7F74F5D-R163-01 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R163-01).** NotRun: Lose reserve CAS reply, then see newer current root. If original exact allocation ancestry is independently proved, retain burn and original scope Unknown; if ancestry cannot be proved, remain fenced.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Protected authority MUST preserve a separate unqualified verdict when archive bytes validate but current external writer authority is unavailable; no ordinary or protected write bypass may be inferred. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-95236197B7A7C7F74F5D-R165-01.** Protected authority MUST preserve a separate unqualified verdict when archive bytes validate but current external writer authority is unavailable; no ordinary or protected write bypass may be inferred.

**TEST-95236197B7A7C7F74F5D-R165-01 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R165-01).** Supply a fully qualified protected historical read cut but no current authoritative writer decision. Retain permitted historical status only; refuse live open and do not try unprotected fallback.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep authenticated object/cut identity, external freshness/writer authority, candidate root and WAL evidence as independent facts. A prior valid object authentication under one context cannot authorize selection of a new bootstrap/root under a different incarnation. Until all qualified authority dimensions settle, maintain read-only diagnostic disposition and do not advance selected frontier or permit writer reopening.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md).

**REQ-95236197B7A7C7F74F5D-R193-01.** Protected recovery MUST refuse writable authority when authenticated bytes are complete but external freshness or writer fence is unavailable.

**TEST-95236197B7A7C7F74F5D-R193-01 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R193-01).** Provide complete admitted protected structural/authentication evidence from a prior allowed cut, but omit current external freshness and writer-fence proof. No selected writable root, append, reclaim or implicit unprotected fallback.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Selected protected provider/authority and current freshness/writer proof prerequisites still held; no new cryptographic construction..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure protected evidence reconciliation accepts independently admitted synthetic expected complete authority tuple B16 store/scope/provider identity and immutable incarnation, manifest/root descriptor identity, exact authority generation, writer fence, key epoch, WAL boundary and operation outcome identity. Separate opaque fixture proof records from authenticated-bootstrap authority, original exact frame/manifest provider and external freshness/writer authority; no signatures, keys or actual crypto operations in this cell. Compare each exact required tuple component and current purpose (historical-read vs current-live) against expected independent context. Positive EvidenceMatch only if every required observation is confirmed, same original tuple and freshness/lease evidence valid for requested purpose; historical proof never current-live, unknown/refused evidence remains unavailable. For rewrap receipt exact original operation and epoch, already-confirmed receipt matches inert cursor proposal once; otherwise unresolved, never infer from newer wrapper. Report fixed matched/mismatched/unavailable dimensions independently; no raw secret field or new writer token. Logical comparison/work bounded, no provider invocation; full operational P1R1/real proof qualification and actual recovery decision outside.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md).

**REQ-95236197B7A7C7F74F5D-R196-01.** Protected recovery pure evidence evaluator MUST positively reconcile exact context-bound supplied evidence where all dimensions match and preserve independent freshness/outcome without minting actual recovery authority.

**TEST-95236197B7A7C7F74F5D-R196-01 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R196-01).** RE-02: exact store S/root R/key epoch2/fence4/WAL10 confirmed current freshness matches all; swap key epoch or freshness from historical/other invocation→Mismatch/Unavailable, no positive current authority. Replayed exact original rewrap receipt only inert progress proposal. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-recovery/src/protected_authority.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): REC-EVIDENCE-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-95236197B7A7C7F74F5D-R197-01.** Preserve exact approved role crates/samueldb-recovery/src/protected_authority.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-95236197B7A7C7F74F5D-R197-01 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-recovery/src/protected_authority.contract.md membership and scope REC-EVIDENCE-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

parser scope REC-BOOT-STRUCT1. REC-BOOT-STRUCT1: proposed default-off rec-boot-struct1 recovery selector, exactly existing lib.rs and protected_authority.rs plus inherited Error seven roles (lib,error,error_category,error_code,error_context,diagnostic,result), one normal Recovery→Error only; Error→none. No dev/build/native/external/proc-macro/host provider, Resource edge, actual manifest or other recovery selector. Native x86_64-unknown-linux-gnu Rust1.97.1/edition2021/resolver2 proposed same reference basis; existing REC-EVIDENCE-V1 unchanged.

Private structural P011 v1.0 parser accepts independently admitted complete immutable envelope span and caller-preheld checked inspection-work allowance, no authority supplied by bytes. Caller scope/profile/completeness/current stop already admitted; local inspect only authorized span, charge actual read/check before each referenced byte; unobserved/resource stop returns actual scoped refusal, never malformed verdict for uninspected content. Require ≥16 bytes completed span before header inspection, exact ASCII SDBBOOT1, decode major/minor little-endian and metadata u32; prove 16+extent equals actual span using checked conversion/add. If registered envelope extent valid but unsupported version, Unsupported without interpreting fields. For exact 1.0 require metadata length125 and file length141. Walk six fields strictly ordered IDs1..6, each header 8 bytes id LE16, flags LE16 exactly1, value length LE32; checked remaining extent before each bounded read, fixed widths [4,16,8,1,32,16]. ID1 exact P1R1; ID2 nonzero StoreID; ID3 generation u64 LE; ID4 one byte equal generation mod2 (0/1); ID5 exact opaque 32-byte claimed digest, not recomputed as proof; ID6 nonzero 16-byte proof-context ID. End precisely141, no trailing. Return structural borrowed BootMetadataView including original exact slice and six typed field views (generation/slot inline); no allocation/normalized reserialization or actual digest/crypto. Verified complete malformed domain returns InvalidValue; unsupported version Unsupported; exhausted inspection/cancel actual reached disposition. Generation value not current authority; zero not automatically invalid because original registry does not specify nonzero generation; parity required. No root/slot lookup, API accepts no path or key, no future minor registry or fallback. Independent scope check BootMatches(view, expected StoreID,generation,slot,digest,proof context) compares field claims with separately admitted expected exact fixture values, returns typed structural match/mismatch only, never evidence of signature/freshness/open or semantic authority. Current expected record deliberately comes from fixture author, not parsed data. No new Error codes/format assignment. Immutable original backing caller-owned, borrow lifetime only; no protected plaintext or provider effects.

One private cfg(test)-only child of crates/samueldb-recovery/src/protected_authority.rs under exact default-off rec-boot-struct1 selected native library/unit invocation, relative path ../../../tests/compatibility/protected_bootstrap_metadata.rs resolves to original tests/compatibility/protected_bootstrap_metadata.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [protected_authority.contract.md](protected_authority.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [protected_bootstrap_metadata.contract.md](../../../tests/compatibility/protected_bootstrap_metadata.contract.md).

**REQ-95236197B7A7C7F74F5D-R197-02.** parser MUST preserve exact positive structural P011 parser/match without authenticated root or live capability. Structure parser unit graph MUST attach only exact bootstrap metadata child under rec-boot-struct1.

**TEST-95236197B7A7C7F74F5D-R197-02 (NotRun; verifies REQ-95236197B7A7C7F74F5D-R197-02).** PB-P01 fixture parses six exact fields; proved invalid slot/flag/truncation fails, mismatch separate. Rust NotRun. PB-A01 actual private child path and cfg under selected graph, absent normal graph; Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev222 — REC-EVIDENCE-V1 scoped reference implementation

**REQ-95236197B7A7C7F74F5D-R222-01.** The synthetic FixtureBank supplies independent full tuples for bootstrap, frame/manifest, freshness, writer lease and outcome; freshness and lease include explicit historical/current purpose. Fixed report independently distinguishes 11 dimension statuses and 5 source statuses. Every required source and dimension MUST agree for evidence_match; Unknown/Refused cannot match; historical evidence cannot satisfy CurrentLive. The separate non-clone RewrapCursor admits an exact original tuple, target epoch and receipt ID once; replay reports already proposed and a different wrapper remains unresolved. No allocation, I/O, signatures, actual key or recovered authority.

**TEST-95236197B7A7C7F74F5D-R222-01 (verifies REQ-95236197B7A7C7F74F5D-R222-01).** Local exact tuple and current-purpose tests, 55 single-source mutations (11 dimensions x 5) and exact original replay/unknown/later epoch test pass. Operational P1R1 proof and freshness qualification remain NotRun. Final integrated evidence remains in the separate register; this does not activate broader profiles.

Rev222 independent audit correction: the report has private status fields and read-only accessors; callers cannot forge an all-Match report via a public literal. Compile-negative facade test covers this boundary.


## Revision 237 — Actual isolated P011 structural fixture evidence

Actual isolated private P011 v1.0 parser borrows the original complete admitted envelope; exact 16-byte header, fixed 125-byte six-field sequence, strict IDs/flags/lengths, scope/context nonzero, generation parity. Foreign version refuses before field reads; checked finite inspection allowance, refusal before view on incomplete or stopped observation. Independent expected exact fields compare Match/Mismatch only, never authenticate the claimed digest or infer current scope/root. Exact independent 141-byte fixture, same-slice identity, changed expected context/generation, changed valid generation/slot, malformed field/extent and denied/stop controls exercised locally. No key, cipher, external provider, root, writer or backup/recovery authority.
