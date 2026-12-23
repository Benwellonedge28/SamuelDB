---
document_id: "SDB-DOC-7624D720B58A9EFB446B"
title: "Rust contract: crates/samueldb-recovery/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/validation.contract.md"
implementation_path: "crates/samueldb-recovery/src/validation.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7624D720B58A9EFB446B-813FFB0E44","REQ-7624D720B58A9EFB446B-6D2BA34116","REQ-7624D720B58A9EFB446B-R151-01","REQ-7624D720B58A9EFB446B-R151-02","REQ-7624D720B58A9EFB446B-R159-01","REQ-7624D720B58A9EFB446B-R160-01","REQ-7624D720B58A9EFB446B-R162-01","REQ-7624D720B58A9EFB446B-R163-01","REQ-7624D720B58A9EFB446B-R224-01"]
test_ids: ["TEST-7624D720B58A9EFB446B-A2E94225D0","TEST-7624D720B58A9EFB446B-BD8C88C062","TEST-7624D720B58A9EFB446B-765BC025D7","TEST-7624D720B58A9EFB446B-R151-01","TEST-7624D720B58A9EFB446B-R151-02","TEST-7624D720B58A9EFB446B-R159-01","TEST-7624D720B58A9EFB446B-R160-01","TEST-7624D720B58A9EFB446B-R162-01","TEST-7624D720B58A9EFB446B-R163-01","TEST-7624D720B58A9EFB446B-R224-01"]
referenced_requirement_ids: ["F11","F19","F75"]
prior_document_sha256: "108a8040cb733b16e5492be11d8846da3b311e6257bd7bd5f7d778bfac5ec318"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b7f70d401ebb0d20518f6ae5ad695cd6d395bf5aa929a2ee3b2cd2d4d0eff7a2"
paired_requirement_tests: [{"requirement":"REQ-7624D720B58A9EFB446B-R151-01","test":"TEST-7624D720B58A9EFB446B-R151-01","status":"NotRun"},{"requirement":"REQ-7624D720B58A9EFB446B-R151-02","test":"TEST-7624D720B58A9EFB446B-R151-02","status":"NotRun"},{"requirement":"REQ-7624D720B58A9EFB446B-R159-01","test":"TEST-7624D720B58A9EFB446B-R159-01","status":"NotRun"},{"requirement":"REQ-7624D720B58A9EFB446B-R160-01","test":"TEST-7624D720B58A9EFB446B-R160-01","status":"NotRun"},{"requirement":"REQ-7624D720B58A9EFB446B-R162-01","test":"TEST-7624D720B58A9EFB446B-R162-01","status":"NotRun"},{"requirement":"REQ-7624D720B58A9EFB446B-R163-01","test":"TEST-7624D720B58A9EFB446B-R163-01","status":"NotRun"},{"requirement":"REQ-7624D720B58A9EFB446B-R224-01","test":"TEST-7624D720B58A9EFB446B-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-recovery/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/validation.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Expected published root, qualified profile, exact cut and member/terminal coverage → verified recovery basis or quarantine/refusal.

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate physical structural verification, authority eligibility, full dependency coverage and logical replay requirements before readiness.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Report typed unsupported profile, authorization refusal or structural/logical recovery damage. Matching bytes from private staging cannot satisfy publication proof.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A matching valid checkpoint member without required selected-root or receipt coverage cannot establish a replay base.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Recovery boundary and independently checked evidence (R081)

Separate structural decode, exact authority/dependency verification and admission of logical replay. Reject unsupported required schema or profile even if header and checksum are valid; a compatible-looking payload from another root is not substitutable. Verification must fail before installing any ordinary read or write readiness when required evidence diverges.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Recovery validation consumes expected profile and verified scope with exact framed inputs. Check structural fields and bounds, qualify descriptor and authorization, then return evidence of eligible replay without applying. On failure clean decode scratch while preserving selected scope for diagnosis. Fixture header and checksum from a valid unsupported profile yield typed refusal, and valid current bytes under another StoreID do not satisfy the selected root.

## Paired interface R090 · B11

[Integration rule B11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b11) · [Counterpart](../../../crates/samueldb-checkpoint/src/checkpoint.contract.md).

B11 consumer of selected published evidence originating from checkpoint/src/checkpoint and its authority owner: validate expected cut, member inventory and publication basis before admitting logical replay, rather than applying generic schema/type normalization. Release verifier scratch and retain required root pins if selected dependencies fail. Fixture exact candidate bytes without proof of publication cannot qualify current base. Repair generic initial “accepted checked record”, Inexact and implied conversion rubric to phase-specific physical/coherent/logical replay evidence, unsupported required profile and corruption/quarantine mapping.

## Implementation acceptance R096-STORAGE-10

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROLE-AND-PREIMAGE: feed two structurally valid nominal member objects with identical payload but different expected StoreID/role from separately selected authority. Only exact matched identity/role under approved profile can progress; other request stops before ordinary readiness despite healthy CRC. Fault after checksum pass and before ownership check leaves no exposed logical objects and returns decoder allocation on cancellation.

## End-to-end schedule R099-S02-3

[Implementation schedule S02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s02) · [Step 1](../../../crates/samueldb-checkpoint/src/metadata.contract.md#end-to-end-schedule-r099-s02-1) · [Step 2](../../../crates/samueldb-checkpoint/src/checkpoint.contract.md#end-to-end-schedule-r099-s02-2). Documentary acceptance only; not executed.

S02 independent reopen eligibility, phase 3: consume exact published root evidence only if owner later qualifies it; compare receipts and physical terminal ancestry separately from empty row state. Negative stage with zero commits but missing abort cannot be classified as a genesis replay basis or justify WAL retirement. Matching qualified published abort cut establishes exact recoverability facts without changing writer readiness or cleanup authorization. Drain scratch and preserve selected required dependencies.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: test selected D1C recovery validator using independently fixed authority, role, exact closure and required schema/profile. Provide locally well-framed matching rows under unrelated StoreID or wrong active prefix; layout verification may succeed but scoped replay qualification must refuse. Any ordinary read/write readiness from structural bytes only or choosing an older root to satisfy expected checks blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: receive exact selected physical authority from storage-api observations, independently matched checkpoint/WAL closure and qualified catalog/profile descriptors, then compare structural integrity, required logical evidence and scope in that order. Return scoped checked prerequisites to analysis/replay owners without exposing new write authority. Unsupported required descriptor or missing outcome blocks the validated plan; no typed reinterpretation or older-root fallback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: locally valid bytes under wrong store/role/protected requirements reject logical eligibility; only verified scoped dependency closure and authorized profile may feed owning replay. Preserve missing required dependencies and return decoder scratch on failure. Any retry must independently reconcile same selected scope, not synthesize data, use readable older root or change expected cut to match candidate.

## Master clause reconciliation R119 M13-010

[Pinned master clause M13-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L683-L683) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m13-010). Reviewed-partial; design only, runtime NotRun.

An integrity assessment that checks only the exact eligible subset needed for one scoped recovery plan must not mark unrelated or unscanned retained members verified. Return affected extent and selected root before available work is retired, so later validation can requalify a remaining dependency under its still-current identity. Bounds-incomplete, unsupported and detected corruption are distinct decisions and none establishes partial normal readiness.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic local D1C logical replay validation follows separately verified structural/layout, exact selected authority and mandatory catalog/receipt dependencies. Valid bytes for wrong scope or missing required evidence block replay/ordinary Ready without adopting predecessor. Requalify exact current root, profile and complete selected dependency set through recovery owner; preserve damage quarantine and drain inspection scratch.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: consume matched storage-api facts, allowed checkpoint/WAL rooted coverage and catalog semantics before offering exact eligible replay scope to transaction owner. No direct native/encoding/profile-loader shortcut around owning proof, nor backup/migration import to recover missing current evidence. Valid structure with defective required outcome closure remains isolated, not same-row equivalence.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet D1C-BOUND-OBJECT-AND-OUTCOME, NotRun: give valid F1 containers and same logical cut under two different StoreID/root contexts. Control all exact selected dependencies and authorized terminal locators qualify; negative swaps structurally healthy outcome object from other scope. Reviewer retains independent source/selected membership ledger, typed rejection phase and no logical readiness. Remove private verification buffers, not affected authority evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/validation.rs | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7624D720B58A9EFB446B-813FFB0E44 | 12 | requirement_group |
| REQ-7624D720B58A9EFB446B-6D2BA34116 | 17 | requirement_group |
| TEST-7624D720B58A9EFB446B-A2E94225D0 | 22 | evidence_group |
| TEST-7624D720B58A9EFB446B-BD8C88C062 | 55 | evidence_group |
| TEST-7624D720B58A9EFB446B-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input expected independently selected root, authorized qualified profile/scope, framed physical members and exact terminal/descriptor/receipt coverage obligations. Output verified replay-eligible basis only after structural integrity, scope/authority eligibility, full dependency closure and logical checks are distinct and complete.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [analysis.contract.md](analysis.contract.md) · [replay.contract.md](replay.contract.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [validation.contract.md](../../samueldb-checkpoint/src/validation.contract.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md).

### Normative behaviour and paired verification

**REQ-7624D720B58A9EFB446B-R151-01.** MUST validate supported format and profile, checked bounded extents and typed semantic compatibility separately from selected publication proof. Correct checksum or matching member bytes from private candidate, another scope, or older root cannot satisfy current authority.

**TEST-7624D720B58A9EFB446B-R151-01 (NotRun; verifies REQ-7624D720B58A9EFB446B-R151-01).** Present fully parseable candidate checkpoint with good checksum and correct row digest but wrong StoreID and unverified authority-slot publication. Refuse before ordinary read/write readiness or replay, release only verifier scratch. Matched exact published root with required proof is separate positive case.

**REQ-7624D720B58A9EFB446B-R151-02.** MUST confirm complete physical terminal coverage including abort-only receipts, independently pinned expected cut and required logical invariants; report missing independent evidence or budget stop as blocked, verified inconsistencies as quarantine. Never infer coverage from count or equal logical commit position.

**TEST-7624D720B58A9EFB446B-R151-02 (NotRun; verifies REQ-7624D720B58A9EFB446B-R151-02).** Old root at c20 has commit receipt A; next physical abort B at same c20. Candidate has only A with valid structural checksum and matching catalog, claims B terminal cut. Full verified expected suffix reveals contradiction, quarantine. If independent suffix unavailable instead block as unverified; preserve pins, no replay from candidate.

### Applicability and open decisions

D1C mode-2 exact required verification; optional protected/replicated profile eligibility must first be independently qualified. No new format or authority assignment.

**Open before D4:** Actual bounded read/validation, checksum/domain proof and logical oracle instrumentation remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Recovery validation MUST reject intact higher authority whose required manifest data is missing without silently reopening older authority. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-7624D720B58A9EFB446B-R159-01.** Recovery validation MUST reject intact higher authority whose required manifest data is missing without silently reopening older authority.

**TEST-7624D720B58A9EFB446B-R159-01 (NotRun; verifies REQ-7624D720B58A9EFB446B-R159-01).** P09 higher B validates but references absent outcome object; quarantine even with healthy A.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Recovery validation MUST reject mixed modes, contradictory allocation records and any unproved allocation gap rather than reconstructing H from live objects. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-7624D720B58A9EFB446B-R160-01.** Recovery validation MUST reject mixed modes, contradictory allocation records and any unproved allocation gap rather than reconstructing H from live objects.

**TEST-7624D720B58A9EFB446B-R160-01 (NotRun; verifies REQ-7624D720B58A9EFB446B-R160-01).** Snapshot lists committed 03 and has H=3 but omits aborted 02; reject even with valid current Catalog rows.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-7624D720B58A9EFB446B-R162-01.** Recovery validation MUST separately verify whole same-anchor extent, exact historical cutoff and eligible receipt set; reject contradictory required suffix even if the cut precedes it and never publish the working full-validation state.

**TEST-7624D720B58A9EFB446B-R162-01 (NotRun; verifies REQ-7624D720B58A9EFB446B-R162-01).** NotRun: Valid R2 cutoff followed by sealed R4 with missing R3; fail with no selected output or unauthorized later existence report.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-7624D720B58A9EFB446B-R163-01.** Protected recovery validation MUST compare the exact current root scope, expected profile and claimed complete retained allocation/terminal membership; refuse a valid tagged but mismatched prefix without attempting alternative scope, opener or provider.

**TEST-7624D720B58A9EFB446B-R163-01 (NotRun; verifies REQ-7624D720B58A9EFB446B-R163-01).** NotRun: Same root-generation policy and H, but wrong StoreID or a missing aborted reservation member; refuse without fallback.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-7624D720B58A9EFB446B-R224-01.** Physical coordinates require nonzero original writer/file and checked ordinal successor; corruption, denied scope, unavailability and checked exhaustion distinct. No predecessor by filename/ordinal coincidence.

**TEST-7624D720B58A9EFB446B-R224-01 (verifies REQ-7624D720B58A9EFB446B-R224-01).** Exact writer/file/ordinal and scanned chain checks from replay; provider proof NotRun. Actual integrated evidence is recorded in the separate register.
