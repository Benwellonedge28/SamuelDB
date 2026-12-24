---
document_id: "SDB-DOC-B66F6172965E5987A90A"
title: "Rust contract: crates/samueldb-mvcc/src/vacuum.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/vacuum.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/vacuum.contract.md"
implementation_path: "crates/samueldb-mvcc/src/vacuum.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B66F6172965E5987A90A-813FFB0E44","REQ-B66F6172965E5987A90A-6D2BA34116","REQ-B66F6172965E5987A90A-R150-01","REQ-B66F6172965E5987A90A-R150-02","REQ-B66F6172965E5987A90A-R193-01","REQ-B66F6172965E5987A90A-R196-01","REQ-B66F6172965E5987A90A-R197-01","REQ-B66F6172965E5987A90A-R222-01"]
test_ids: ["TEST-B66F6172965E5987A90A-A2E94225D0","TEST-B66F6172965E5987A90A-E3C1872F0A","TEST-B66F6172965E5987A90A-3557EC113F","TEST-B66F6172965E5987A90A-R150-01","TEST-B66F6172965E5987A90A-R150-02","TEST-B66F6172965E5987A90A-R193-01","TEST-B66F6172965E5987A90A-R196-01","TEST-B66F6172965E5987A90A-R197-01","TEST-B66F6172965E5987A90A-R222-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "8d572632080efa75731c529ac02a51b51fe3bcd4b072840a1ca4f0eaa97d1f1d"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0b77e8bd51282b4f2bbdcbd0f802fa5fd33a399ffe67f8e926697f23c566f55c"
paired_requirement_tests: [{"requirement":"REQ-B66F6172965E5987A90A-R150-01","test":"TEST-B66F6172965E5987A90A-R150-01","status":"NotRun"},{"requirement":"REQ-B66F6172965E5987A90A-R150-02","test":"TEST-B66F6172965E5987A90A-R150-02","status":"NotRun"},{"requirement":"REQ-B66F6172965E5987A90A-R193-01","test":"TEST-B66F6172965E5987A90A-R193-01","status":"NotRun"},{"requirement":"REQ-B66F6172965E5987A90A-R196-01","test":"TEST-B66F6172965E5987A90A-R196-01","status":"NotRun"},{"requirement":"REQ-B66F6172965E5987A90A-R197-01","test":"TEST-B66F6172965E5987A90A-R197-01","status":"NotRun"},{"requirement":"REQ-B66F6172965E5987A90A-R222-01","test":"TEST-B66F6172965E5987A90A-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact conditional reclamation/removal interface, retained horizon evidence and protected-resource publication composition not yet selected."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate."}
approved_design_scopes: ["MVCC-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-mvcc/src/vacuum.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/vacuum.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified reclaim plan and current pin/policy epoch produce scoped reclamation receipt.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Revalidate all conditions before deletion and publish only safe replacement generation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PlanStale refuses candidate if a new pin or hold appeared.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Acquire backup pin after plan creation and verify affected range not deleted.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Historical admission and cleanup fencing (R074)

Check conditional destruction against exact detached object/generation and independently confirm provider removal. Lost result leaves capacity charged and identity nonreusable until Resolve. No refund or mutation against a path now representing a different object.

## MVCC visibility, version evidence and retention (R081)

Keep plan, verified detachment and confirmed provider removal as different evidence states. Revalidate scope, deletion authorization, active pins and immutable identity at destructive execution; reconcile an ambiguous deletion before advancing the reclamation cursor or crediting released capacity. Retrying with a path now bound to another generation must not touch that successor.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-028](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-028), [M14-032](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-032).

A vacuum proposal captures retained boundaries and estimated bytes, but cleanup rechecks live dependencies before detachment. Record attempted, detached and physically reclaimed space separately. A race where a backup dependency still pins an object must not yield refunded capacity or a claim that storage pressure was resolved.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Plan generation G for detached immutable object O after known dependency closure. In control new backup pin before detach causes stale refusal with zero removal calls; in second run lock removal to exact O, lose provider observation and reuse the storage label for independently registered O2 only where permitted. Resolve O against original ID, leave O2 untouched, and do not refund before verified old-object removal. Record estimated, detached, confirmed reclaimed and ambiguity as separate measurements; no physical erase guarantee.

## Paired interface R090 · F13

[Integration rule F13](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f13) · [Counterpart](../../../crates/samueldb-mvcc/src/version.contract.md).

F13 consumer of mvcc/src/version: compare exact candidate identity and required pin closure at disconnection and reclaim decisions. Unproven required oldest version cannot be treated as not retained. Fixture location P reused after previous owner reclaimed version V; a stale reclamation proposal references V only and makes zero removal attempts against new occupant O.

## Implementation acceptance R097-ROOT-13

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D13. Plan retirement of detached immutable Y while X still has a backup dependency. Reclaim only Y under known removal evidence; report verified reclaim Y and retained X, not both. In alternate run lose provider confirmation before physical remove result; retirement may be known but bytes-credit refund cannot be assumed. A later object created at reused path may not be removed by stale Y advice.

## End-to-end schedule R098-T08-3

[Implementation schedule T08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t08) · [Step 1](../../../crates/samueldb-mvcc/src/branch_base.contract.md#end-to-end-schedule-r098-t08-1) · [Step 2](../../../crates/samueldb-mvcc/src/retention.contract.md#end-to-end-schedule-r098-t08-2). Documentary acceptance only; not executed.

T08 · Step 3 of 3, conditional reclamation. Verify exact prior root/member and live dependencies again before detachment. While C still pins, emit retained status and no removal call; once eligible and independently confirmed after C ends, detach/remove as profile permits and refund ownership once. Uncertain confirmation quarantines, not proof of physical erasure or permission to reclaim a reused location.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T08 suspend a candidate reclaim set until after a new applicable owner hold is installed. Compare the final authorization fence against current retention evidence and independently inspect stored members. Preserve the member in the stale branch; fresh eligible reclaim must advance only its scoped maintenance state. No authorization change, fabricated commit or reader-floor bypass may pass.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require an operand set qualified by MVCC/version owner and all retained floors, then submit only a still-current protected-set exclusion to the storage owner. Fence again right before reclaim and separate physical deletion from logical visibility. A stale candidate or unknown protection refuses reclamation while preserving old data and evidence.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A verified retirement candidate is eligible only with current protection evidence and known complete member coverage. If a late hold appears, discard the old candidate; if process lacks comparable owner proof, keep history. Refuse without changing current root or fabricating commit. Retry must reread every relevant current floor, not reuse an old scan's apparent emptiness.

## Master clause reconciliation R117 M14-028

[Pinned master clause M14-028](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L730-L730) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-028). Reviewed-partial; design only, runtime NotRun.

Vacuum proposes only protected-set exclusions at an observed root/floor and must recheck the authoritative protection fence before handing physical reclamation to storage. A late pin or missing owner proof invalidates the proposal. A garbage-collection success cannot rewrite the canonic version history or promote a maintenance coordinate to business commit.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Destructive maintenance requires the independently named retained-history profile; G1-V short read pins alone do not qualify branch, backup or durable reclaim. Verify an active late hold blocks deleting a staged candidate even after earlier plan completion. Leave reclaim disabled if the actual protected set and post-delete authority cannot both be observed.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

MVCC can propose exact reclaim eligibility using core scope, typed version criteria and scoped resource protections. Keep actual physical cleanup and snapshot authorization at their approved owners; direct storage, backup or WAL imports here would turn an advisory floor into a second reclaim authority. Missing complete current protection proof prevents deletion.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet VACUUM-OWNER-RACE, NotRun: in applicable named retention-qualified candidate plan reclaim of V, acquire backup pin after planning, then remove pin and replace physical location with O at new incarnation before a delayed stale delete request. Independent ownership graph denies both unsafe deletes; reviewer checks zero provider removal at reused path, no refunded capacity on unknown deletion and separate matched control with proved detached identity/confirmed removal. G1-V release does not enable durable maintenance.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R088 | Review section |
| Concurrency | L27: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L27: Historical admission and cleanup fencing (R074) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L31: MVCC visibility, version evidence and retention (R081) | Review section |
| Observability | L31: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B66F6172965E5987A90A-813FFB0E44 | 12 | requirement_group |
| REQ-B66F6172965E5987A90A-6D2BA34116 | 17 | requirement_group |
| TEST-B66F6172965E5987A90A-A2E94225D0 | 22 | evidence_group |
| TEST-B66F6172965E5987A90A-E3C1872F0A | 65 | evidence_group |
| TEST-B66F6172965E5987A90A-3557EC113F | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inputs: scoped plan, qualified retained-history/comparator proof, exact detached object/generation, current authorization and owner fence. Output: revalidated proposed destruction and separately confirmed provider reclaim evidence or unknown status. Actual deletion and credit approval are via existing owner seams, not path-derived rights.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [retention.contract.md](retention.contract.md) · [garbage_collection.contract.md](garbage_collection.contract.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md).

### Normative behaviour and paired verification

**REQ-B66F6172965E5987A90A-R150-01.** MUST distinguish planned eligible members, verified detachment, provider-confirmed removal and accounting credit. Revalidate protection/fence and immutable identity at destructive execution; unknown provider result keeps original identity nonreusable and charge retained until resolved. No generic path retry or implied secure erase.

**TEST-B66F6172965E5987A90A-R150-01 (NotRun; verifies REQ-B66F6172965E5987A90A-R150-01).** NotRun: vacuum plan target O1 at generation g, detached with approved proof; provider removal result lost. Storage label now maps to independently qualified O2 at g+1. Attempt delayed retry for O1: no mutation of O2, no credit while O1 outcome unknown; exact O1 resolution confirming removal yields one credit only. Record estimated/detached/removed/credited fields separately.

**REQ-B66F6172965E5987A90A-R150-02.** MUST preserve exact retained-read equivalence under qualified compaction, including predecessor at floor and relevant tombstones; reject stale floor/comparator and late registered hold. If budget cannot preserve complete coverage, pause/refuse before publishing—not remove more data to fit. Logical vacuum eligibility cannot advance transaction frontier or assert durable erasure.

**TEST-B66F6172965E5987A90A-R150-02 (NotRun; verifies REQ-B66F6172965E5987A90A-R150-02).** NotRun: qualified history has k=old at p2, tombstone p4 and unrelated newer data p6, reader pinned p3. Proposed vacuum omits predecessor p2 → refusal. Positive plan retains p2 and tombstone while old version can resurrect; a new pin after plan or one-short budget prevents publish. Compare all retained cuts independently and verify no unsupported physical erasure claim.

### Applicability and open decisions

G1-V reference only releases local drained roots; optional persistent compaction/cleanup is a separately qualified provider profile. Vacuum owns eligibility/observation handoff, not physical storage or WAL cutoff.

**Open before D4:** Need qualified conditional removal interface, complete proof and independent accounting/resolve tests for stale label, lost result and compaction pre/post publication. Runtime NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

For each candidate version, gather its exact key/version identity and all authority-supplied retained horizons/pins. Determine eligibility only, keep predecessor-visible row or tombstone as needed at the lowest retained horizon and preserve every surviving historical view. On pin generation change pause and rederive before conditional removal; uncertainty holds charge and no erase evidence is implied.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md) · [branch_base.contract.md](branch_base.contract.md) · [free_space.contract.md](../../samueldb-storage-native/src/free_space.contract.md).

**REQ-B66F6172965E5987A90A-R193-01.** Vacuum MUST preserve equivalence at all retained horizons and revalidate candidate identity plus surviving pin set immediately before conditional reclamation.

**TEST-B66F6172965E5987A90A-R193-01 (NotRun; verifies REQ-B66F6172965E5987A90A-R193-01).** Versions v1 value at 1, v2 tombstone at 5, v3 value at 9; retain reads at 3 and 7. Keep v1 and tombstone even though current v3 exists. Introduce another read pin before qualified reclaim attempt and expect stale-plan refusal and original retained resource charges.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact conditional reclamation/removal interface, retained horizon evidence and protected-resource publication composition not yet selected..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure visibility plan input complete immutable sorted records (key u64 asc,version u64>0 desc, Put(u64) or Tombstone), no duplicate version; independent all-reader/history/backup retain lower floor F minimal admitted horizon, complete pin generation and overlap proof. Preserve every record version≥F, plus newest preceding version<F per key if any, including tombstone; omit only older records beyond that frontier. Unknown pin/overlap refuses. For F=0 retain all; exact point visibility at H≥F preserved by latest version≤H, including deletion. Count kept/omitted identities first, prehold measured output vectors; second same-input pass fills ordered keep/eligible-only omission plan with exact version identities and original pin generation. No actual removal, refund, erasure or visibility publication. Before using proposed plan caller must revalidate original complete retention proof; stale generation invalidates plan. Linear checked visits/constant key state, charged buffers, grant failure no partial plan.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [branch_base.contract.md](branch_base.contract.md).

**REQ-B66F6172965E5987A90A-R196-01.** Vacuum MUST positively derive exact conservative keep/omit candidate preserving every retained-horizon winner/tombstone under complete original scope and pin proof, no actual removal.

**TEST-B66F6172965E5987A90A-R196-01 (NotRun; verifies REQ-B66F6172965E5987A90A-R196-01).** MV-03: K v10=55,v8=tombstone,v4=9,v2=3,F5 retain10,8,4, omit2; H5→9,H8→absent,H10→55. Pin generation change invalidates omission proposal. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-mvcc/src/vacuum.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MVCC-PLAN-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B66F6172965E5987A90A-R197-01.** Preserve exact approved role crates/samueldb-mvcc/src/vacuum.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B66F6172965E5987A90A-R197-01 (NotRun; verifies REQ-B66F6172965E5987A90A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-mvcc/src/vacuum.contract.md membership and scope MVCC-PLAN-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — MVCC-PLAN-V1 scoped local implementation

**REQ-B66F6172965E5987A90A-R222-01.** Synthetic immutable inventory must be sorted by key ascending and version strictly descending per key with positive versions; consumption is linear checked. Compare independently supplied complete retention observations; verify the floor is the minimum of reader/history/backup reported minima (no reported minima conservatively keeps all at zero). Unknown overlap or incomplete evidence refuses. Two passes count exact identities, prehold both vectors and fill ordered kept and eligible-only omission sets, retaining all at or above floor plus newest predecessor even when tombstone. Exact original observation is stored and current proof revalidation rejects changed generation/floor/scope. No actual removal, capacity refund, erasure or publication authority.

**TEST-B66F6172965E5987A90A-R222-01 (verifies REQ-B66F6172965E5987A90A-R222-01).** mv03_preserves_independent_visibility_all_horizons compares independent latest-version visibility for every fixture key and horizon at floors 0 through 12; mv03_unknown_overlap_and_bad_order_and_refusal checks malformed inventory, conflicting evidence, understated backup protection and cancellation; mv03_budget_refusal_settles_partial_plan checks midpass refusal and exact release. Local selected-source evidence lives in the separate revision register; D0 metadata retains runtime NotRun, and production activation remains excluded.

## Rev254 — Exact synthetic temporal retention inventory revalidation

The pre-existing metadata-only revalidation does not establish that original values, tombstones or membership are unchanged at the same claimed pin generation. A correlated same-generation substitution must not survive the exact inventory check. The selected MVCC-PLAN-V1 plan owns a private charged copy of the complete original sorted record roster (identity and effect) in addition to ordered kept/eligible-only identities. Both original dispositions and immutable record effects are retained; no new encoding, physical storage, pin authority or consumer is introduced.

Before an owner can use this as an inert review candidate, `revalidate_inventory` compares the independently provided current observation and complete independent current roster with the entire retained original roster. A mismatched length, reorder, identity, value, tombstone, generation or independently observed disagreement refuses, even if both current inputs agree with each other. The legacy `revalidate` is explicitly metadata-only and cannot substitute for this check. The owner must separately qualify the real pin/record observations and actual conditional removal gate. A synthetic comparison produces no deletion, erase, durability or refund authority.

Capture charges the exact original count before publication; revalidation uses one checked linear comparison pass and per-record work plus cancellation checks, independent of record count semantics. Budget refusal or cancellation returns no successful validation and retains original plan/custody until its owner releases all three charged buffers. No arbitrary semantic count limit. Scoped acceptance: keep the original six-record fixture and alter even omitted values, surviving predecessor/tombstone, identities, order, or roster count under unchanged generation; actual and independent observations may agree falsely but original mismatch still refuses. Change generation, cancel or exhaust work and require refusal and exact retained resource release. Actual scoped local tests and strict Clippy recorded separately; D0 runtime status and production GC remain unchanged.

## Rev256 — Exact retained successor logical coverage

**REQ-B66F6172965E5987A90A-R256-01.** The existing selected MVCC-PLAN-V1
retained synthetic plan MUST verify the exact logical successor roster,
not only retained identities or unchanged original pin metadata. Revalidate
both complete original current observations against the independently held
immutable original roster at the exact original retention generation.
Require both proposed successor observations to contain exactly every
ordered kept record and its original full effect (including predecessor,
tombstone, and zero Put), without extra, missing, substituted, reordered,
or omitted old-record contents. A same-generation correlated replacement
or equal copied successor labels cannot establish original coverage.
The selected check returns an inert logical success/error only, not a
physical source, actual actor/read lease, erasure/deletion, current
authorization, retention authority or visibility/publication witness.
The actual source owner independently qualifies both physical observations
and conditional removal; below-floor historical availability is not
inferred. No new feature, dependency, source role or Temporal package.

**REQ-B66F6172965E5987A90A-R256-02.** Both inventory revalidation and
successor verification MUST reject a foreign Resource ledger before
charging work. After complete original revalidation, scan the stored
original roster and ordered kept identity subsequence once; one checked
work unit per visited record, constant cursor space, checked cursor
advance, no allocation or arbitrary semantic cardinality limit.
Cancellation and budget failure return no success and preserve the
original plan and exact retained charges until checked release.
Metadata-only revalidation remains explicitly non-authoritative.

**TEST-B66F6172965E5987A90A-R256-01 (Pass, scoped local selected fixture).**
`mv03_exact_retained_successor_preserves_horizon_and_effect` compares
exact logical winners at independent retained horizons (including max
u64, missing keys and tombstones), refuses changed tombstone, predecessor
effect, added/removed/reordered record, independently disagreeing
successor and both current observations falsely agreeing with a changed
original omitted record. Foreign ledger refusal leaves its allowance
unchanged; cancellation refuses, exact original remains reusable and
checked settlement returns both ledgers to zero. Explicit retained zero
Put and an exactly empty qualified inventory also pass without conflating
absence or permitting extra records. Existing 2,048-key/8,192-record
sparse horizon test verifies all 6,144 exact retained effects and independent
roster without arbitrary count caps.

**TEST-B66F6172965E5987A90A-R256-02 (Pass, scoped local selected fixture).**
`mv03_successor_midpass_work_refusal_keeps_exact_plan_and_charges` proves
the original plan and all retained charges remain accounted after a
budget failure mid-successor scan; exact checked release settles to
zero. Existing selected owner tests and strict Clippy pass. Document
frontmatter runtime evidence is unchanged (NotRun for comprehensive
implementation); no physical-GC admission or D4 completeness asserted.
