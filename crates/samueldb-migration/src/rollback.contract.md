---
document_id: "SDB-DOC-A2426556C42F5D98880C"
title: "Rust contract: crates/samueldb-migration/src/rollback.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/rollback.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/rollback.contract.md"
implementation_path: "crates/samueldb-migration/src/rollback.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A2426556C42F5D98880C-813FFB0E44","REQ-A2426556C42F5D98880C-6D2BA34116","REQ-A2426556C42F5D98880C-R154-01","REQ-A2426556C42F5D98880C-R154-02","REQ-A2426556C42F5D98880C-R165-01","REQ-A2426556C42F5D98880C-R193-01","REQ-A2426556C42F5D98880C-R196-01","REQ-A2426556C42F5D98880C-R197-01"]
test_ids: ["TEST-A2426556C42F5D98880C-A2E94225D0","TEST-A2426556C42F5D98880C-E3641F06A0","TEST-A2426556C42F5D98880C-66BC268FF8","TEST-A2426556C42F5D98880C-R154-01","TEST-A2426556C42F5D98880C-R154-02","TEST-A2426556C42F5D98880C-R165-01","TEST-A2426556C42F5D98880C-R193-01","TEST-A2426556C42F5D98880C-R196-01","TEST-A2426556C42F5D98880C-R197-01"]
referenced_requirement_ids: ["F27","F58","F61","F64"]
prior_document_sha256: "92bf3a2796e5c8655131f0125b12154d3537dcee90cc6f65beb6b3a05670d14f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d0b04aa3318ff6df60c407b834d9e550ab6d93110ea76b0c27f6f90f27d753b3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A2426556C42F5D98880C-813FFB0E44","REQ-A2426556C42F5D98880C-6D2BA34116"],"dependency":["TEST-A2426556C42F5D98880C-66BC268FF8"],"verification":["TEST-A2426556C42F5D98880C-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-A2426556C42F5D98880C-R154-01","test":"TEST-A2426556C42F5D98880C-R154-01","status":"NotRun"},{"requirement":"REQ-A2426556C42F5D98880C-R154-02","test":"TEST-A2426556C42F5D98880C-R154-02","status":"NotRun"},{"requirement":"REQ-A2426556C42F5D98880C-R165-01","test":"TEST-A2426556C42F5D98880C-R165-01","status":"NotRun"},{"requirement":"REQ-A2426556C42F5D98880C-R193-01","test":"TEST-A2426556C42F5D98880C-R193-01","status":"NotRun"},{"requirement":"REQ-A2426556C42F5D98880C-R196-01","test":"TEST-A2426556C42F5D98880C-R196-01","status":"NotRun"},{"requirement":"REQ-A2426556C42F5D98880C-R197-01","test":"TEST-A2426556C42F5D98880C-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held."}
approved_design_scopes: ["MIG-MOVEPLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/rollback.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/rollback.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Current and previous writer fences, reverse compatibility and verified post-cut write history → allowed rollback plan or blocked result.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Prove preservation/replay of all required new writes before staging prior or successor target, then use a fresh epoch and verified cutover authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
IrreversibleMigration or MissingPostCutHistory prevents silently discarding acknowledged target writes.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** After a new target-only commit with unavailable reverse mapping, refuse rollback and keep current verified writer authority.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Treat rollback as a new authority transition. Verify contiguous acknowledged post-cut coverage through its fence, with original receipts and representable target state. Equal row counts do not excuse a missing terminal event.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProposeReversal accepts exact activated target, source compatibility evidence and complete acknowledged frontier to prove reversible effect history. Verify receipts and representations across replay window, compare current fence, then offer a new scoped transition. A missing abort-only terminal or concurrent unknown acknowledgment blocks reversal even when both visible row sets match; leave current writer intact.

## Paired interface R092 · R15

[Integration rule R15](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r15) · [Counterpart](../../../crates/samueldb-migration/src/compatibility.contract.md).

R15 consumer of migration/src/compatibility: require matching version/direction, complete post-cut effect/receipt evidence and exact predecessor compare before proposing fresh owner handoff. Do not use successful read-only backward compatibility to reopen old writer. If a concurrent commit arrives after the evaluated fence, revalidate or refuse rather than dropping late effects.

## Implementation acceptance R096-ROOT-26

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C26. Source history after qualified switch includes one commit and one abort-only terminal. Candidate proving matching rows and commit but missing original abort receipt cannot qualify reversing the whole promised scope. Supply complete evidence and expected current ownership as positive eligibility only, not eager writer activation. Advance current generation before actual compare: old plan refuses, no partially restored routes.

## End-to-end schedule R099-T07-3

[Implementation schedule T07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t07) · [Step 1](../../../crates/samueldb-migration/src/branch_merge.contract.md#end-to-end-schedule-r099-t07-1) · [Step 2](../../../crates/samueldb-migration/src/executor.contract.md#end-to-end-schedule-r099-t07-2). Documentary acceptance only; not executed.

T07 · Step 3 of 3. Treat rollback as new scoped proposal with exact current winner and complete acknowledged range. When an additional terminal effect appears after evaluated fence, require updated evidence rather than reverting pointer and losing it. Clean only private abandoned stage with demonstrated nonreachability; original committed transition survives delivery loss, no branch receipt substituted for parent authority.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T07 compare baseline authorized rollback against a request whose current-winner identity changed since approval. Observe the actual parent root, protected effects and source of each permission independently. A stale rollback cannot reset the winning root; a negative leaves intervening effects intact and only loses its private resources, not authoritative history.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

After actual cutover has separate authoritative proof, resolve current winner, affected span and original acknowledgment evidence before forming a new scoped rollback proposal. Check current authority and whether the rollback preserves later legitimate effects, then hand to the owner for a new decision. Refuse guessing an old winner or reversing unrelated writes from a historical backup label.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: old layout compatibility and independently verified preservation of every required post-cut write permit proposing reverse transfer under fresh epoch, not recommissioning old writer. Missing, uncertain or conflicting write history blocks rollback and pins both qualifying histories; do not treat unresolved publish as absent. Resume after exact owner reconciliation and fresh fence approval, cleaning only detached private candidate state with protection proved.

## Master clause reconciliation R120 M26-007

[Pinned master clause M26-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1187-L1187) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m26-007). Reviewed-partial; design only, runtime NotRun.

Plan a reverse transfer only when old format compatibility and independently verified preservation of every required post-cut write are available. Keep both qualifying histories protected if any original outcome is unresolved. Returning service to the old target requires a fresh fence and transaction authority, not simply an old checkpoint, compatible decoder or absence of a reply.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Rollback of a later migration requires verified old-format compatibility, preservation of all required writes and a new authorized writer fence. Missing post-cut history or assuming an unresolved original publish never happened blocks release. Keep restoration of the former writer disabled, retain qualifying histories, resolve the owner outcome and requalify the reverse plan before applying it.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use allowed backup and catalog/core witnesses to verify old-target compatibility and preservation of all required post-cut writes, then require security and transaction owners to authorize a fresh reverse fence. Do not import WAL/storage to rewrite an original decision or treat old files as a writer. Missing original disposition or retention proof blocks rollback and leaves necessary histories protected.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

After forward cutover, fixture two committed new-target writes that must survive rollback. Verify reverse preservation against an independently enumerated receipt/write set; remove the second receipt and check old writer stays fenced and both relevant histories protected. Even the complete proof only enables a fresh authorized reverse transition. Retain current writer/epoch timeline, covered operation IDs and pin dispositions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-migration/src/rollback.rs | Review section |
| Serialization | L77: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A2426556C42F5D98880C-813FFB0E44 | 12 | requirement_group |
| REQ-A2426556C42F5D98880C-6D2BA34116 | 17 | requirement_group |
| TEST-A2426556C42F5D98880C-A2E94225D0 | 22 | evidence_group |
| TEST-A2426556C42F5D98880C-E3641F06A0 | 55 | evidence_group |
| TEST-A2426556C42F5D98880C-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: ProposeReversal accepts exact activated target, source compatibility evidence and complete acknowledged frontier to prove reversible effect history. Verify receipts and representations across replay window, compare current fence, then offer a new scoped transition. A missing abort-only terminal or concurrent unknown acknowledgment blocks reversal even when both visible row sets match; leave current writer intact. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Prove preservation/replay of all required new writes before staging prior or successor target, then use a fresh epoch and verified cutover authority.; existing IDs REQ-A2426556C42F5D98880C-813FFB0E44, REQ-A2426556C42F5D98880C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use allowed backup and catalog/core witnesses to verify old-target compatibility and preservation of all required post-cut writes, then require security and transaction owners to authorize a fresh reverse fence. Do not import WAL/storage to rewrite an original decision or treat old files as a writer. Missing original disposition or retention proof blocks rollback and leaves necessary histories protected.; existing IDs TEST-A2426556C42F5D98880C-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: old layout compatibility and independently verified preservation of every required post-cut write permit proposing reverse transfer under fresh epoch, not recommissioning old writer. Missing, uncertain or conflicting write history blocks rollback and pins both qualifying histories; do not treat unresolved publish as absent. Resume after exact owner reconciliation and fresh fence approval, cleaning only detached private candidate state with protection proved. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: After forward cutover, fixture two committed new-target writes that must survive rollback. Verify reverse preservation against an independently enumerated receipt/write set; remove the second receipt and check old writer stays fenced and both relevant histories protected. Even the complete proof only enables a fresh authorized reverse transition. Retain current writer/epoch timeline, covered operation IDs and pin dispositions.; existing IDs TEST-A2426556C42F5D98880C-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A2426556C42F5D98880C-813FFB0E44, REQ-A2426556C42F5D98880C-6D2BA34116 and existing verification identifiers TEST-A2426556C42F5D98880C-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Current and previous fences with reverse mapping and exact post-cut write history -> allowed staged rollback or blocked outcome.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [executor.contract.md](executor.contract.md) · [validator.contract.md](validator.contract.md).

### Normative behaviour and paired acceptance

**REQ-A2426556C42F5D98880C-R154-01.** Rollback MUST retain all acknowledged target-only writes through verified reverse/replay mapping before any prior target adoption.

**TEST-A2426556C42F5D98880C-R154-01 (NotRun; verifies REQ-A2426556C42F5D98880C-R154-01).** NotRun: Target commits record Z after cutover but reverse codec unavailable; refuse rollback and preserve current writer.

**REQ-A2426556C42F5D98880C-R154-02.** Rollback MUST require a fresh fenced writer grant rather than reuse historical predecessor lease.

**TEST-A2426556C42F5D98880C-R154-02 (NotRun; verifies REQ-A2426556C42F5D98880C-R154-02).** NotRun: Complete reverse parity but present expired old writer grant; refuse adoption and leave authorized current writer unchanged.

### Applicability and remaining decisions

Rollback uses independent owner authority; no discard of acknowledged target writes.

**Open before D4:** Reverse history oracle, fence lifecycle and actual recovery remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Rollback MUST act only on independently owned private migration staging and MUST NOT change source/target writer status or discard a verified archive to recover a failed inspection or mapping attempt. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-A2426556C42F5D98880C-R165-01.** Rollback MUST act only on independently owned private migration staging and MUST NOT change source/target writer status or discard a verified archive to recover a failed inspection or mapping attempt.

**TEST-A2426556C42F5D98880C-R165-01 (NotRun; verifies REQ-A2426556C42F5D98880C-R165-01).** Fail after staging while path now refers to a preexisting verified archive. Refuse cleanup of aliased artifact and leave committed source and target unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

A rollback proposal covers previous and current writer fences and the exact verified post-cut write history. Before the owner changes a fence, revalidate no unaccounted writes or unresolved decisions lie outside that history. If old-format reverse mapping cannot represent post-cut effects, block rather than silently discard them; a rollback is a distinct approved publication, not an undo of arbitrary committed rows.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [executor.contract.md](executor.contract.md) · [validator.contract.md](validator.contract.md).

**REQ-A2426556C42F5D98880C-R193-01.** Rollback MUST require complete verified post-cut history and exact current fence before proposing a safe reverse transition.

**TEST-A2426556C42F5D98880C-R193-01 (NotRun; verifies REQ-A2426556C42F5D98880C-R193-01).** Cutover A→B at generation 4; confirmed B receipt R occurs after cut, but reverse representation unavailable for R. Block rollback despite old A still readable. Lose R delivery and verify unknown still blocks rather than selecting A.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure reversible-data fixture: exact independently supplied previous/current writer fence identities as inert observed context (not issued here), complete source/target same-type nullable i128 schemas with one-to-one field mapping supplied, exact original target rows and independently verified post-cut ordered receipt inventory (fixture operation IDs unique, row stable IDs, before/after exact values or explicit row deletion). Reconcile full receipt sequence using checked contiguous ordinal with no gaps/duplicates, match each before-state to current private target candidate, apply after-state to preheld private copy in order. Reverse-map final current values into old field order using checked one-to-one inverse (no narrowing/unsupported types); explicit insertion/deletion by stable row ID allowed only exact before/after receipt, bounded linear lookup/copy into preheld fixed row slots, no growth. Complete verified original context and new/old fences independently match; unknown receipt or changed fence refuses. Positive returned reverse-data suggestion preserves all post-cut effects; no actual writer reactivation, CAS or rollback approval; no real source mutation. Missing evidence/type mismatch never silently discards after-cut writes.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md).

**REQ-A2426556C42F5D98880C-R196-01.** Rollback fixture MUST positively calculate reverse data candidate with all exact admitted post-cut effects under complete current/prior context, not issue actual fence transition.

**TEST-A2426556C42F5D98880C-R196-01 (NotRun; verifies REQ-A2426556C42F5D98880C-R196-01).** MM-03: old field order [A,B], new [B,A], post-cut row target [2,1]→[3,1], reverse candidate [1,3] preserves new change; lost receipt or before mismatch/current fence changes blocks complete plan. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-migration/src/rollback.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MIG-MOVEPLAN-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A2426556C42F5D98880C-R197-01.** Preserve exact approved role crates/samueldb-migration/src/rollback.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A2426556C42F5D98880C-R197-01 (NotRun; verifies REQ-A2426556C42F5D98880C-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-migration/src/rollback.contract.md membership and scope MIG-MOVEPLAN-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-A2426556C42F5D98880C-R234-FIXTURE-01.** Reconcile exact ordered original post-cut receipt inventory and prior/current observed fence scope, checked before/after private row-state changes incl insertion/deletion, reverse map by stable field IDs, scrub scratch and failed outputs; no writer reactivation. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-A2426556C42F5D98880C-R234-FIXTURE-01 (NotRun in design; verifies REQ-A2426556C42F5D98880C-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
