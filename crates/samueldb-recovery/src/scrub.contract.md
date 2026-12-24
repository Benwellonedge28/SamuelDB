---
document_id: "SDB-DOC-98E4AE65106B90B27884"
title: "Rust contract: crates/samueldb-recovery/src/scrub.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/scrub.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/scrub.contract.md"
implementation_path: "crates/samueldb-recovery/src/scrub.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-98E4AE65106B90B27884-C6867AC191","REQ-98E4AE65106B90B27884-7DB322AFFE","REQ-98E4AE65106B90B27884-R151-01","REQ-98E4AE65106B90B27884-R151-02","REQ-98E4AE65106B90B27884-R159-01","REQ-98E4AE65106B90B27884-R193-01","REQ-98E4AE65106B90B27884-R196-01","REQ-98E4AE65106B90B27884-R197-01","REQ-98E4AE65106B90B27884-R222-01"]
test_ids: ["TEST-98E4AE65106B90B27884-1190F25CA0","TEST-98E4AE65106B90B27884-8A66E5B011","TEST-98E4AE65106B90B27884-C62C5C0C20","TEST-98E4AE65106B90B27884-R151-01","TEST-98E4AE65106B90B27884-R151-02","TEST-98E4AE65106B90B27884-R159-01","TEST-98E4AE65106B90B27884-R193-01","TEST-98E4AE65106B90B27884-R196-01","TEST-98E4AE65106B90B27884-R197-01","TEST-98E4AE65106B90B27884-R222-01"]
referenced_requirement_ids: ["F75","P016","P017","P099"]
prior_document_sha256: "e7912ea01e956b56335298a14f0600f07ef852b7c93a48921fd9876f6b02abf9"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b57e073230798ef09d9966d330537662c5c6aaffe3236abbd900ccb56e0c4ff1"
paired_requirement_tests: [{"requirement":"REQ-98E4AE65106B90B27884-R151-01","test":"TEST-98E4AE65106B90B27884-R151-01","status":"NotRun"},{"requirement":"REQ-98E4AE65106B90B27884-R151-02","test":"TEST-98E4AE65106B90B27884-R151-02","status":"NotRun"},{"requirement":"REQ-98E4AE65106B90B27884-R159-01","test":"TEST-98E4AE65106B90B27884-R159-01","status":"NotRun"},{"requirement":"REQ-98E4AE65106B90B27884-R193-01","test":"TEST-98E4AE65106B90B27884-R193-01","status":"NotRun"},{"requirement":"REQ-98E4AE65106B90B27884-R196-01","test":"TEST-98E4AE65106B90B27884-R196-01","status":"NotRun"},{"requirement":"REQ-98E4AE65106B90B27884-R197-01","test":"TEST-98E4AE65106B90B27884-R197-01","status":"NotRun"},{"requirement":"REQ-98E4AE65106B90B27884-R222-01","test":"TEST-98E4AE65106B90B27884-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact scrub inventory/expected digest and qualified provider/read identity contract not selected; repair remains separate."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held."}
approved_design_scopes: ["REC-EVIDENCE-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-recovery/src/scrub.rs

**Revision 044 P017:** [Candidate refinement](../../../docs/implementation/253-p017-replica-repair-evidence.md). Existing authority remains controlling.

**Revision 043 P016:** [Candidate refinement](../../../docs/implementation/235-p016-corruption-isolation.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/scrub.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified manifest, retained pins and ordered verified data/evidence → bounded recovery or repair step

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use only qualified redundant history; quarantine ambiguity; never reclaim live pins or invent a commit

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Quarantined or Unsupported; no speculative fallback

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject required-prefix gap and confirm refusal; safe pin remains protected
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Repair against the authoritative root (R077)

Bind detected damage to the winning authority root, exact object incarnation and affected range/kind. Authenticate the expected descriptor independently of available bytes. Surviving unrelated portions or same path names do not establish integrity of the required set.

## Recovery boundary and independently checked evidence (R081)

Evaluate bounded scrub work against pinned expected descriptor authority. Cancellation or budget stop preserves inspected-prefix evidence but cannot mark the remaining object range clean. A checksum comparison under one old root cannot exonerate a replacement under a changed identity and must not clear that different object's damage status.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M13-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010), [M39-090](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-090).

Record bounded scanned extent, independently expected root/member digest and separate unsupported/corrupt/unverified outcomes. A cancelled scrub checks no unscanned regions, and a required damaged object remains unhealthy even if neighbouring segments verify. Scrub reports evidence; it cannot promote a substitute, relax the selected root, or delete the examined bytes.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Scrub accepts a bounded root-qualified member region and expected independent integrity metadata; check exact coverage before reporting clean. Produce scoped damage/checked-prefix facts, not mutation or adoption; advance work cursor only after a verified exact interval. Stop on lost pin and drain reads and buffers. Fixture cancellation after one healthy interval leaves the remaining region unverified, and a clean predecessor does not heal an authoritative current member.

## Paired interface R092 · P06

[Integration rule P06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p06) · [Counterpart](../../../crates/samueldb-storage-lsm/src/lib.contract.md).

P06 producer of qualified physical observations to composing maintenance owner; storage-lsm/src/lib is a candidate provider-side consumer only through existing authority ports, no dependency addition. Identify root, object role/generation, affected range and exact required proof before reporting damage; incomplete scans remain unverified. Release scratch, retain owner-scoped pins as required. Fixture optional Bloom bytes rejected while required run verifies is advice to bypass pruning; damage to required run itself remains quarantined, not merely a filter issue.

## Implementation acceptance R094-STORAGE-18

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate DAMAGE-SCOPE: retain the exact selected root during bounded checks; issue verified-clean only for proven completed regions, distinguish unsupported from damage and end on pin loss. Fixture a repair swaps physical member identity mid-scrub: result remains tied to original member; does not erase successor damage or pronounce readiness. Return private scratch at cancellation and keep governed damage evidence.

## End-to-end schedule R101-S05-3

[Implementation schedule S05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s05) · [Step 1](../../../crates/samueldb-storage-native/src/lib.contract.md#end-to-end-schedule-r101-s05-1) · [Step 2](../../../crates/samueldb-storage-native/src/page.contract.md#end-to-end-schedule-r101-s05-2). Documentary acceptance only; not executed.

S05 regional inspection, phase 3: evaluate matched native observations and checked member scope against separately expected original descriptor. A failed selected member remains damaged despite a healthy predecessor or previously verified adjacent pages. Cancellation after validated prefix yields only that prefix's inspection evidence; control complete scan can establish checked region, never itself adopt repair or activate service. Drain scrub scratch, protect recorded exact damage dependencies.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: instrument exact selected-root/member identity and inspected byte ranges under a qualified bounded scrub scope. Independent fixture pauses after first checked range, then switches current object generation and supplies old successful callback. Later callback must neither exonerate successor nor mark untouched ranges clean. Mutating source or releasing another inspector's pin is no-go; dispose only drained private probe state.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: take selected qualified root and bounded read evidence through StoragePort; pin affected member and independently expected descriptor before physical inspection. Report exact checked/damaged/unverified intervals to recovery owner, without mutation, automatic root substitution or generic repair request to concrete providers. If timeout or read limit prevents completion, keep unknown coverage explicit and release only private scratch.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified examined interval yields only scoped clean/damage findings for exact member generation; resource stop or changed selected identity leaves remaining interval unverified. Drop exhausted private scan work while retaining current protected root pins as owned. Later owner can requalify scope and recheck, not auto-repair, choose predecessor, or classify a new object clean from old results.

## Master clause reconciliation R119 M12-010

[Pinned master clause M12-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L620-L620) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-010). Reviewed-partial; design only, runtime NotRun.

A resumable scrutiny cursor is coverage over exact selected-root member identity and qualified examined byte range, not a generic reader offset. After reuse or replacement, inherited scrub position cannot declare unexamined bytes clean. When recording a prefix as independently verified, include precise evidence boundaries to permit bounded repetition; missing input, denied access and incomplete scan remain separate from detected corruption.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: qualified physical scrub may report only exact selected immutable member/root ranges actually verified; healthy neighboring range is not release of affected required member. Scope drift, cancellation or incomplete reads leave unexamined coverage explicitly unknown and drain temporary reads; preserve owner damage evidence. Requalify current exact root and permission at resumed scope before any further declaration or independent maintenance.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: use approved StoragePort to inspect exact required physical members and checkpoint/WAL scope evidence as applicable. Do not import concrete native/media implementation or security providers to rewrite corrupt data during scrub; controlled repair owners consume diagnostics separately. Loss of scope or completeness yields unverified interval, never implicit healthy range, rescan through another old root or automatic repair authorization.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet ROOT-SCOPED-SCRUB-GAP, NotRun: authorized bounded member inspection checks first interval, then interrupts while a new physical generation appears. Independent expected checked-prefix and selected identity trace verifies old proof cannot exonerate new or unscanned bytes. Reviewer retains exact read extent, failure/unknown distinction and cleanup accounting; scrub performs no repair, root switch or durable release.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L35: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R110 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R088 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/scrub.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R124 | Review section |
| Observability | L35: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-98E4AE65106B90B27884-C6867AC191 | 16 | requirement_group |
| REQ-98E4AE65106B90B27884-7DB322AFFE | 21 | requirement_group |
| TEST-98E4AE65106B90B27884-1190F25CA0 | 26 | evidence_group |
| TEST-98E4AE65106B90B27884-8A66E5B011 | 69 | evidence_group |
| TEST-98E4AE65106B90B27884-C62C5C0C20 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume selected root and immutable member identity, scoped range, independently expected integrity/coverage evidence, retained pins and finite grant. Emit bounded inspected-prefix and typed damage/unknown facts; no mutation or promotion.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [analysis.contract.md](analysis.contract.md) · [validation.contract.md](validation.contract.md) · [235-p016-corruption-isolation.md](../../../docs/implementation/235-p016-corruption-isolation.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md).

### Normative behaviour and paired verification

**REQ-98E4AE65106B90B27884-R151-01.** MUST compare measured integrity against independent root-bound exact expected member identity and complete scoped coverage. A healthy neighboring segment, same pathname, checksum under old root or matching logical row count does not verify the required object.

**TEST-98E4AE65106B90B27884-R151-01 (NotRun; verifies REQ-98E4AE65106B90B27884-R151-01).** Selected root R2 expects object O2 ranges [0,4096) and [4096,8192). Present old O1 bytes at reused pathname with valid old checksum, and healthy neighbor O3. Scrub reports current O2 unverified/damaged per evidence, not clean; no authority substitution or delete.

**REQ-98E4AE65106B90B27884-R151-02.** MUST report cancellation/exhaustion as incomplete for unchecked ranges and retain required evidence; advance durable inspection cursor only for qualified covered intervals. Scrub reports facts to repair planning and may not adopt replacements or clear another incarnation’s damage marker.

**TEST-98E4AE65106B90B27884-R151-02 (NotRun; verifies REQ-98E4AE65106B90B27884-R151-02).** Verify first 4096 bytes of a pinned 8192-byte region, cancel before second interval. Output checked [0,4096), remaining unverified; no clean result. Resume under a new root where same path resolves to new incarnation; previous checked prefix cannot transfer absent exact qualification, old cleanup only when ownership permits.

### Applicability and open decisions

Qualified corruption isolation and bounded inspection; repair/adoption and reclamation are separate owners. No physical fallback inferred from readability.

**Open before D4:** Digest/provider expectations, pin-loss behavior, precise partial-coverage and resource accounting evidence remain to implement/test.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Scrub MUST report bounded findings without authorizing in-place mutation or promoting cached data into authority. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [68-g2-binary-recovery-cases.md](../../../docs/implementation/68-g2-binary-recovery-cases.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-98E4AE65106B90B27884-R159-01.** Scrub MUST report bounded findings without authorizing in-place mutation or promoting cached data into authority.

**TEST-98E4AE65106B90B27884-R159-01 (NotRun; verifies REQ-98E4AE65106B90B27884-R159-01).** At byte cut F cached reads still succeed in diagnostics; report required corruption, no ordinary readiness.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Freeze the exact scan inventory and source generation at admission, report per-coordinate verified, damaged or unobserved separately, and mark complete coverage only from original EOF/closure. Scrub is observational; do not clear a defect marker merely because a later page/extent with the same locator is healthy. A repair proposal must enter its own qualified owner path.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md) · [page_id.contract.md](../../samueldb-storage-native/src/page_id.contract.md) · [page.contract.md](../../samueldb-storage-native/src/page.contract.md).

**REQ-98E4AE65106B90B27884-R193-01.** Scrub MUST mark interrupted or differently scoped extent as unobserved and MUST NOT clear damage or publish repair from incomplete coverage.

**TEST-98E4AE65106B90B27884-R193-01 (NotRun; verifies REQ-98E4AE65106B90B27884-R193-01).** Inventory P1,P2,P3, verify P1, observe P2 damaged, interrupt before P3. Report P3 unobserved and scan incomplete. Later same locator healthy under new incarnation does not clear P2 damage in original scan; zero writes.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact scrub inventory/expected digest and qualified provider/read identity contract not selected; repair remains separate..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Select complete original sealed synthetic observed extent inventory with ordered unique scoped occupant/coordinate IDs and exact original byte spans; independently admitted expected matching ordered IDs and exact expected bytes from fixture author (not from observed source, no digest primitive/real scrub authority). Align by identity, same source generation, checked length and monotone per-byte exact comparison. For each expected member, report ExactMatch only after full comparison; known length/byte mismatch Damaged; unavailable/uninspected original member Unobserved. Missing/extra only after complete declared inventory closure; incomplete observation no synthesized missing/healthy. Caller supplies preheld fixed report slots; each scoped coordinate result retains allowed identity/state, no raw byte exposure. Work precharged locally before each inspection, deterministic order; grant stop can return explicitly incomplete report over confirmed prefix plus Unobserved remainder if original expected inventory fully admitted, never complete health. No writes, repair/reset marker or credential/copy of sensitive payload. Real source/provider checksum/repair qualification separately held.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md) · [protected_authority.contract.md](protected_authority.contract.md).

**REQ-98E4AE65106B90B27884-R196-01.** Scrub fixture MUST positively report exact comparison findings from original and independent expected bytes, distinguishing observed damage from unobserved coverage.

**TEST-98E4AE65106B90B27884-R196-01 (NotRun; verifies REQ-98E4AE65106B90B27884-R196-01).** RE-03: expected P1=[1],P2=[2],P3=[3]; observed P1 same,P2=[9],stop before P3 → Match,Damaged,Unobserved incomplete. Complete P3 same gives closed report still damaged P2; no repair or marker clear. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-recovery/src/scrub.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): REC-EVIDENCE-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-98E4AE65106B90B27884-R197-01.** Preserve exact approved role crates/samueldb-recovery/src/scrub.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-98E4AE65106B90B27884-R197-01 (NotRun; verifies REQ-98E4AE65106B90B27884-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-recovery/src/scrub.contract.md membership and scope REC-EVIDENCE-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev222 — REC-EVIDENCE-V1 scoped reference implementation

**REQ-98E4AE65106B90B27884-R222-01.** The scrub fixture checks independent original expected and observed coordinate-ordered byte spans with one generation, locally debiting work before metadata and byte-pair inspection. Caller supplies exclusive preheld slots sized to checked expected plus observed upper bound. Match needs complete exact bytes; observed differing length/byte is Damaged. Unknown comparison remains Unobserved; Missing/Extra require declared closed inventory and all comparisons completed, otherwise no Missing/Extra writes are performed, all unresolved slots remain Unobserved, and extras are withheld. Report contains only coordinate/status, no payload, writes, marker clear or repair. Invalid order/scope refuses; no capacity or semantic limit beyond caller backing.

**TEST-98E4AE65106B90B27884-R222-01 (verifies REQ-98E4AE65106B90B27884-R222-01).** Local exact P1/P2/P3 coverage/damage, partial-work boundary, closed missing/extra, empty and length mismatch, duplicate/order/generation and insufficient-slot refusals all pass. Actual provider/scrub repair remains NotRun. Final integrated evidence remains in the separate register; this does not activate broader profiles.

Rev222 independent audit correction: validate both observed and expected metadata without touching caller slots; then precharge the exact expected-slot initialization traversal. Known invalid inputs and any validation/initialization refusal leave all caller slots exactly unchanged. If observed validation is interrupted, an incomplete report requires the entire expected slot initialization to fit, otherwise refuse untouched. Missing/Extra writes are deferred until the complete closed comparison and exact additional coordinate-replay work precharge. No rollback scan is required; all_match is a cached private Boolean derived during the charged comparison and never rescans slots. The stop matrix covers the replay precharge boundary.

Rev222 refusal atomicity test uses non-default sentinel slot contents, malformed second entries on both sides and work budgets across both validation and initialization; no refusal mutates any slot. Exact admitted replay succeeds at work 14 for the two-member gap fixture; zero expected members can report incomplete with no slot mutation.
