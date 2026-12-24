---
document_id: "SDB-DOC-FA53195E1C4E0AE151DC"
title: "Rust contract: crates/samueldb-backup/src/distributed_cut.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/distributed_cut.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/distributed_cut.contract.md"
implementation_path: "crates/samueldb-backup/src/distributed_cut.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FA53195E1C4E0AE151DC-813FFB0E44","REQ-FA53195E1C4E0AE151DC-6D2BA34116","REQ-FA53195E1C4E0AE151DC-R154-01","REQ-FA53195E1C4E0AE151DC-R154-02","REQ-FA53195E1C4E0AE151DC-R193-01","REQ-FA53195E1C4E0AE151DC-R196-01","REQ-FA53195E1C4E0AE151DC-R197-01"]
test_ids: ["TEST-FA53195E1C4E0AE151DC-A2E94225D0","TEST-FA53195E1C4E0AE151DC-BD8C88C062","TEST-FA53195E1C4E0AE151DC-765BC025D7","TEST-FA53195E1C4E0AE151DC-R154-01","TEST-FA53195E1C4E0AE151DC-R154-02","TEST-FA53195E1C4E0AE151DC-R193-01","TEST-FA53195E1C4E0AE151DC-R196-01","TEST-FA53195E1C4E0AE151DC-R197-01"]
referenced_requirement_ids: ["F75"]
prior_document_sha256: "8c990f10fb5a74ebf85e4cb9d414f1f0f31d9dba337ebb76ad715d0acc05bbd3"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "041cba0f7bc18551cdf41a62d3afec5eb9ba5a2034fb2dae59b88810b1f5083e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FA53195E1C4E0AE151DC-813FFB0E44","REQ-FA53195E1C4E0AE151DC-6D2BA34116"],"dependency":["TEST-FA53195E1C4E0AE151DC-765BC025D7"],"verification":["TEST-FA53195E1C4E0AE151DC-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-FA53195E1C4E0AE151DC-R154-01","test":"TEST-FA53195E1C4E0AE151DC-R154-01","status":"NotRun"},{"requirement":"REQ-FA53195E1C4E0AE151DC-R154-02","test":"TEST-FA53195E1C4E0AE151DC-R154-02","status":"NotRun"},{"requirement":"REQ-FA53195E1C4E0AE151DC-R193-01","test":"TEST-FA53195E1C4E0AE151DC-R193-01","status":"NotRun"},{"requirement":"REQ-FA53195E1C4E0AE151DC-R196-01","test":"TEST-FA53195E1C4E0AE151DC-R196-01","status":"NotRun"},{"requirement":"REQ-FA53195E1C4E0AE151DC-R197-01","test":"TEST-FA53195E1C4E0AE151DC-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact distributed snapshot/coherence protocol, participant membership proof, topology generation authority and key-retention selected profile remain held."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held."}
approved_design_scopes: ["BKP-CUT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-backup/src/distributed_cut.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/distributed_cut.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified snapshot/frontier + retention/key proof → recoverable descriptor

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pin base+ordered log, stage checked objects and verify cutoff/classification before publish

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Unavailable for missing range, key or coherent cut

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove archived log segment, verify coverage excludes cutoff and restore refused
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Portable archive and independently witnessed drills (R078)

Pin independent coordinator outcome and participant inventory before generating drill artifacts; verify resolved/apply evidence of every writing participant after restart. Matching independent local probes do not prove cross-participant atomic recovery when one promised side is missing.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Cut capture takes authorized participant inventory and one verified compatible decision/apply basis under the named distributed candidate; output scoped recoverable descriptor only after exact participants, evidence and custody agree. Acquire each participant pin and validate it against the preselected cut, then release partial grants if any cannot qualify. Fixture matching participant row counts from different applied cuts do not prove group recovery even when those shards are each healthy.

## Paired interface R092 · P07

[Integration rule P07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p07) · [Counterpart](../../../crates/samueldb-archive-format/src/lib.contract.md).

P07 producer of physical distributed-backup cut evidence; archive-format/src/lib is explicitly a different proof boundary, not the verifier for this cut. Pin exact admitted participant inventory/fences and complete decision/application dependencies, then return scoped descriptor only when the named physical profile proves the compatible cut. Unwind partial pins on provenance failure. Fixture two independently readable exports at different shard cuts do not establish distributed recovery; an AP1 verdict cannot substitute for the missing qualified physical proof.

## Implementation acceptance R095-STORAGE-21

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate COMPATIBLE-APPLICATION: fixture exact named authorized participants and cut, their durable decisions agree but one lacks verified application evidence for promised effect. Do not label the distributed cut recoverable merely from matching local pack layout. Matching qualifying outcomes, application and dependencies on same cut can produce descriptor; incomplete collection cancels borrowers without deleting authoritative participant data or silently retrying on newer heads.

## End-to-end schedule R099-S08-1

[Implementation schedule S08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s08) · [Step 2](../../../crates/samueldb-backup/src/backup.contract.md#end-to-end-schedule-r099-s08-2) · [Step 3](../../../crates/samueldb-backup/src/verification.contract.md#end-to-end-schedule-r099-s08-3). Documentary acceptance only; not executed.

S08 named distributed candidate capture, phase 1: accept exact authorized participant inventory and independently verified compatible cross-shard cut under explicitly qualified design. Control all writing participants prove applicable outcome and application basis, with required pins. Fault one has matching rows but missing application alignment; scoped distributed-cut evidence refuses even if other shards qualify. Drain partially acquired snapshots and retain only owned required proof.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: only in the separately named distributed backup candidate fixture, record exact participant inventory, independently proved decision/application frontier and per-member pin/custody evidence. Remove one participant's applied-cut proof while holding all shard-local row values equal to expected control. Any qualified recoverable descriptor from row parity or scan from a newer participant head blocks sign-off; drain partially acquired proof readers.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require authorized exact participant roster, compatible advertised cut and independently proven decision/application closure supplied by composing qualified distributed owners through scoped data, not direct cluster/replication imports. Collect matching source pins before descriptor assembly and reject mixed participant heads. Return candidate evidence to backup job only when complete; missing applied participant is not substituted by a healthy shard or metric.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete compatible participant application/decision closure and eligible pins can yield an authorized named candidate cut. Missing member, stale placement/custody or unresolved participant proof blocks recoverability despite matching local rows. Drain acquired capture-only borrows without closing independently required participant evidence. Retry capture under current exact approved coordinated cut, not by swapping a shard to latest head.

## Master clause reconciliation R118 M23-009

[Pinned master clause M23-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1128-L1128) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m23-009). Reviewed-partial; design only, runtime NotRun.

A region-bound backup candidate must record exact authorized destination custody/placement and compatible per-source cut evidence before becoming eligible. Data copy accepted in one region is not evidence that independent recovery can reach required keys/receipts in the permitted target region. Test destination-only availability under the named candidate, and refuse when closure depends on a prohibited location or unavailable authority; no global multi-region production claim is implied.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later named distributed backup candidate must receive exact authorized roster and independently confirmed common decision/apply cut plus current destination custody/placement. Independent shard snapshots or equal row totals don't qualify it. Stop capture and release incomplete private borrowers without changing live owners; requalify all mandatory compatible fronts and cold dependencies, not a weaker replica or latest local reads.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: authorized roster/cut proof comes from existing qualified composing distributed owner as scoped evidence, while this crate consumes permitted checkpoint/WAL/storage/recovery/security seams. No direct consensus/cluster/replication import to collect or invent another decision boundary. Missing independent applied closure or cold destination custody refuses same-cut recoverability despite complete local rows.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet NAMED-CUT-MISSING-PARTICIPANT-APPLY, NotRun: only under separately qualified distributed backup candidate, seed fixed roster and compatible source cut with independently counted writing participants. Fault leaves one member at matching row values but absent exact application proof. Expected refusal without mixed-generation fallback; reviewer retains per-source scope/cut/apply witnesses, allowed-placement and pin-release trace. No single-node D1C or production certification implied.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L39: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FA53195E1C4E0AE151DC-813FFB0E44 | 12 | requirement_group |
| REQ-FA53195E1C4E0AE151DC-6D2BA34116 | 17 | requirement_group |
| TEST-FA53195E1C4E0AE151DC-A2E94225D0 | 22 | evidence_group |
| TEST-FA53195E1C4E0AE151DC-BD8C88C062 | 55 | evidence_group |
| TEST-FA53195E1C4E0AE151DC-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Cut capture takes authorized participant inventory and one verified compatible decision/apply basis under the named distributed candidate; output scoped recoverable descriptor only after exact participants, evidence and custody agree. Acquire each participant pin and validate it against the preselected cut, then release partial grants if any cannot qualify. Fixture matching participant row counts from different applied cuts do not prove group recovery even when those shards are each healthy. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Pin base+ordered log, stage checked objects and verify cutoff/classification before publish; existing IDs REQ-FA53195E1C4E0AE151DC-813FFB0E44, REQ-FA53195E1C4E0AE151DC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Dependency and authority boundary: authorized roster/cut proof comes from existing qualified composing distributed owner as scoped evidence, while this crate consumes permitted checkpoint/WAL/storage/recovery/security seams. No direct consensus/cluster/replication import to collect or invent another decision boundary. Missing independent applied closure or cold destination custody refuses same-cut recoverability despite complete local rows.; existing IDs TEST-FA53195E1C4E0AE151DC-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: Failure decision: complete compatible participant application/decision closure and eligible pins can yield an authorized named candidate cut. Missing member, stale placement/custody or unresolved participant proof blocks recoverability despite matching local rows. Drain acquired capture-only borrows without closing independently required participant evidence. Retry capture under current exact approved coordinated cut, not by swapping a shard to latest head. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: Worksheet NAMED-CUT-MISSING-PARTICIPANT-APPLY, NotRun: only under separately qualified distributed backup candidate, seed fixed roster and compatible source cut with independently counted writing participants. Fault leaves one member at matching row values but absent exact application proof. Expected refusal without mixed-generation fallback; reviewer retains per-source scope/cut/apply witnesses, allowed-placement and pin-release trace. No single-node D1C or production certification implied.; existing IDs TEST-FA53195E1C4E0AE151DC-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FA53195E1C4E0AE151DC-813FFB0E44, REQ-FA53195E1C4E0AE151DC-6D2BA34116 and existing verification identifiers TEST-FA53195E1C4E0AE151DC-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified snapshot/frontier and retention/key proof -> recoverable descriptor scoped to coherent cut.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [snapshot.contract.md](snapshot.contract.md) · [verification.contract.md](verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-FA53195E1C4E0AE151DC-R154-01.** Distributed cut verifier MUST require mutually coherent partition cut evidence rather than per-partition latest observations.

**TEST-FA53195E1C4E0AE151DC-R154-01 (NotRun; verifies REQ-FA53195E1C4E0AE151DC-R154-01).** NotRun: Supply latest partition A snapshot and older B snapshot from incompatible cuts; no combined recovery descriptor.

**REQ-FA53195E1C4E0AE151DC-R154-02.** Distributed cut MUST retain complete required log ranges and keys for each member of declared cut before publication.

**TEST-FA53195E1C4E0AE151DC-R154-02 (NotRun; verifies REQ-FA53195E1C4E0AE151DC-R154-02).** NotRun: Remove a single partition log segment while all other objects pass; reject cutoff without downgrading requested cut.

### Applicability and remaining decisions

This is backup consumer of qualified cut evidence, not distributed consensus or membership owner.

**Open before D4:** Cross-partition oracle and key-custody evidence remain to be qualified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Model a cut proposal as the exact declared participating identities and the qualified snapshot/frontier evidence for each, tied to one admitted topology generation. Hold required retained ranges and key handles until backup publication is confirmed or cleanup completes. A later partition report cannot patch a different coherent cut in place. Failed or unresolved capture is distinct from a durable recoverable artifact.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [384-r057-cross-region-recovery-contract.md](../../../docs/implementation/384-r057-cross-region-recovery-contract.md) · [incremental.contract.md](incremental.contract.md).

**REQ-FA53195E1C4E0AE151DC-R193-01.** Distributed cut selection MUST bind participant inventory and topology generation before comparing per-partition frontier evidence; missing or changed participant disqualifies the cut.

**TEST-FA53195E1C4E0AE151DC-R193-01 (NotRun; verifies REQ-FA53195E1C4E0AE151DC-R193-01).** Declared participants P1,P2 at topology generation 4; P1 evidence arrives and P2 report arrives at generation 5 after membership transition. Refuse publication even if numeric frontiers coincide; do not drop retained P1 range until cleanup is confirmed.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact distributed snapshot/coherence protocol, participant membership proof, topology generation authority and key-retention selected profile remain held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Exact fixture request contains global cut identity B16 nonzero, topology generation u64>0, expected sorted unique participant IDs B16, required per-participant origin-local inclusive interval [lo,hi] valid u64, root/cut digest or immutable source identity supplied independently, retention token scope. Do not derive global cut from local latest. Receive complete immutable owner observation inventory one per declared participant, same global-cut ID/topology generation and exact local interval/root binding plus independently admitted retention covering entire required range. Compare ordered inventories at simultaneous exact EOF; no numeric frontier comparison across partitions. For each match preserve participant-specific local bounds and pinned evidence identity as candidate; complete positive coherent plan only after all participants match, no duplicate, extra, missing or mixed generation. Empty participant set refused this cell. Original retention held, output copies fixed identifiers/bounds into separately measured candidate, no real retain/release from label or backup publication. Linear merge of sorted vectors, checked counts/work, incomplete observation not absence. Global coherence supplied by independent coordinator fixture; actual distributed snapshot algorithms outside.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [384-r057-cross-region-recovery-contract.md](../../../docs/implementation/384-r057-cross-region-recovery-contract.md).

**REQ-FA53195E1C4E0AE151DC-R196-01.** BKP-CUT-V1 MUST positively match complete externally supplied global cut and independently retained participant coordinate inventory without synthesizing global coherence.

**TEST-FA53195E1C4E0AE151DC-R196-01 (NotRun; verifies REQ-FA53195E1C4E0AE151DC-R196-01).** BC-02: P1 interval[4,9],P2[100,105] same global C/gen4 matching receipts gives coherent private vector; missing P2, gen5 or [101,105] refuses, no artifact. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-backup/src/distributed_cut.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): BKP-CUT-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-FA53195E1C4E0AE151DC-R197-01.** Preserve exact approved role crates/samueldb-backup/src/distributed_cut.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-FA53195E1C4E0AE151DC-R197-01 (NotRun; verifies REQ-FA53195E1C4E0AE151DC-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-backup/src/distributed_cut.contract.md membership and scope BKP-CUT-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-FA53195E1C4E0AE151DC-R235-FIXTURE-01.** Exact ordered global cut and topology with participant-specific valid retained local interval/root/evidence identity, complete inventory and checked output, no actual coordinator. Prior broader runtime and protected cryptographic activation remain held.

**TEST-FA53195E1C4E0AE151DC-R235-FIXTURE-01 (NotRun in design; verifies REQ-FA53195E1C4E0AE151DC-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
