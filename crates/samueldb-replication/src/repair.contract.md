---
document_id: "SDB-DOC-68DD6911725386CDAE6E"
title: "Rust contract: crates/samueldb-replication/src/repair.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/repair.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/repair.contract.md"
implementation_path: "crates/samueldb-replication/src/repair.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-68DD6911725386CDAE6E-813FFB0E44","REQ-68DD6911725386CDAE6E-6D2BA34116","REQ-68DD6911725386CDAE6E-R154-01","REQ-68DD6911725386CDAE6E-R154-02","REQ-68DD6911725386CDAE6E-R193-01","REQ-68DD6911725386CDAE6E-R195-01","REQ-68DD6911725386CDAE6E-R196-01"]
test_ids: ["TEST-68DD6911725386CDAE6E-A2E94225D0","TEST-68DD6911725386CDAE6E-53324E2052","TEST-68DD6911725386CDAE6E-28E4535CA7","TEST-68DD6911725386CDAE6E-R154-01","TEST-68DD6911725386CDAE6E-R154-02","TEST-68DD6911725386CDAE6E-R193-01","TEST-68DD6911725386CDAE6E-R195-01","TEST-68DD6911725386CDAE6E-R196-01"]
referenced_requirement_ids: ["F75"]
prior_document_sha256: "509c694279c974574d94d291cc74627abdc9122e5620f3fcfdd638168a4303c7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0223c8a0d934b2bbdda00d96b4c943868b62154f77ea254fcead4c793a74fc9e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-68DD6911725386CDAE6E-813FFB0E44","REQ-68DD6911725386CDAE6E-6D2BA34116"],"dependency":["TEST-68DD6911725386CDAE6E-28E4535CA7"],"verification":["TEST-68DD6911725386CDAE6E-28E4535CA7"]}}
paired_requirement_tests: [{"requirement":"REQ-68DD6911725386CDAE6E-R154-01","test":"TEST-68DD6911725386CDAE6E-R154-01","status":"NotRun"},{"requirement":"REQ-68DD6911725386CDAE6E-R154-02","test":"TEST-68DD6911725386CDAE6E-R154-02","status":"NotRun"},{"requirement":"REQ-68DD6911725386CDAE6E-R193-01","test":"TEST-68DD6911725386CDAE6E-R193-01","status":"NotRun"},{"requirement":"REQ-68DD6911725386CDAE6E-R195-01","test":"TEST-68DD6911725386CDAE6E-R195-01","status":"NotRun"},{"requirement":"REQ-68DD6911725386CDAE6E-R196-01","test":"TEST-68DD6911725386CDAE6E-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Qualified source-selection, repair install/fence evidence and registry remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/repair.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/repair.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified manifest, retained pins and ordered verified data/evidence → bounded recovery or repair step

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

Bind durable attempt to root/fence, operation ID, exact damaged identity, repair mode and donor proof. Resume only verified matching private stage; unrecorded files cannot adopt themselves. A changed root requires fresh plan, and unknown publication keeps candidate isolated until exact Resolve.

## Reconfiguration identity and vote qualification (R078)

Repairing bytes never independently restores a voting role. Verify applicable configuration lineage, term, persisted vote, custody and acknowledged prefix; fence old process and obtain membership authorization before participating.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input current group authority, exact required damage/coverage and authorized target; output verified staging or qualified rejoin eligibility. Verify all obligated objects and prefix before conditional replacement, then prove role eligibility independently; keep old required history while adoption uncertain. A readable predecessor snapshot with missing accepted applied receipts may provide diagnostics but cannot become authoritative fallback.

## Paired interface R091 · M09

[Integration rule M09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m09) · [Counterpart](../../../crates/samueldb-replication/src/verification.contract.md).

M09 consumer of replication/src/verification: recheck current repair scope/expected predecessor, conserved required pins and exact selected source before rooted adoption. On uncertain compare retain old required backing and privately staged copy until original operation resolves. Fixture freeze admissible source at cut 8, advance target generation while copy in flight; old verified bytes may not overwrite new root.

## Implementation acceptance R095-ROOT-20

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-20. Plan copy with exact source proof, immutable member X and expected destination root generation 4. Copy then advance destination to generation 5 using separate authority before adopt. Old compare fails, and bytes at private stage neither become active nor authorize deleting generation 5. Retain or clean private copy per proof and verify no reclamation while any durable/pin claim remains.

## End-to-end schedule R100-T06-2

[Implementation schedule T06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t06) · [Step 1](../../../crates/samueldb-replication/src/verification.contract.md#end-to-end-schedule-r100-t06-1) · [Step 3](../../../crates/samueldb-replication/src/lag.contract.md#end-to-end-schedule-r100-t06-3). Documentary acceptance only; not executed.

T06 · Step 2 of 3. Stage H's verified replacement privately. Interrupt after staging by invalidating the current repair fence; no owner is overwritten. Control permits replacement only after equivalent proof at target and separately qualified atomic adoption. Retain D and quarantine evidence for stale or missing suffix; do not repair by synthesizing decisions.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Pause R100-T06 after private stage, invalidate adoption fence, and independently record both original and successor authoritative handles/frontiers. Preserve original plus qualified quarantine facts on negative; adoption count stays zero despite byte parity. For stable control prove an actual atomic adoption before declaring repair rather than counting read-only verification.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use only comparable verified source root and independently authorized target/fence from verification and current ownership. Keep replacement private while rechecking exact scope, confirmed frontier and retained references, then hand the replacement to qualified atomic adoption. Missing suffix, changed fence or damaged source leaves original custody quarantined or preserved; repair cannot invent decisions or grant leadership.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

When current scope, comparable root and qualified copy proof all agree, the authorized receiver can stage and separately adopt a repair. A hash at a different frontier is incomparable; a stale fence after staging cannot replace the authoritative root. Close losing scratch with quarantine/retention evidence intact, and start repair again only with independently current proof, never by transplanting leader authority.

## Master clause reconciliation R118 M19-033

[Pinned master clause M19-033](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1012-L1012) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-033). Reviewed-partial; design only, runtime NotRun.

Matching root bytes permit at most a private repair proposal until current owner agrees on exact frontier, source proof and adoption fence. If any are stale, preserve owner protections and stop; a previous successful byte validation cannot release quarantine or replace receiver authority. Only authorized atomic adoption may advertise repaired application state.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release this optional repair capability only when scoped source integrity, exact comparable target and verified live adoption fence are independently exercised. A changed fence after private copy must leave old root/owner unchanged with cleanup or quarantine evidence; missing observation blocks repair, not all local reads. No automatic leader promotion or fresh source guessing.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Dependency boundary: use cluster membership qualification, WAL/StoragePort expected exact prefix/member facts and existing transaction application ownership when accepted replay decisions apply. Do not import recovery, backup or concrete native provider to select an alternate root or fabricate readiness; requested repair uses scoped authorized evidence supplied by owners. Missing rooted identity, complete coverage or allowed same-attempt adoption keeps isolated, protects required inputs and forbids readable-older-root fallback.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-REPF17: Stage a synthetic repair selected by qualified authority but change the authorized root or attempt evidence before promotion. The prior active replica remains untouched; a same-root positive fixture may proceed only after owner verification and fence. Keep staged and active root inventories separate so successful copy cannot be misreported as promoted repair.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-68DD6911725386CDAE6E-813FFB0E44 | 12 | requirement_group |
| REQ-68DD6911725386CDAE6E-6D2BA34116 | 17 | requirement_group |
| TEST-68DD6911725386CDAE6E-A2E94225D0 | 22 | evidence_group |
| TEST-68DD6911725386CDAE6E-53324E2052 | 59 | evidence_group |
| TEST-68DD6911725386CDAE6E-28E4535CA7 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Input current group authority, exact required damage/coverage and authorized target; output verified staging or qualified rejoin eligibility. Verify all obligated objects and prefix before conditional replacement, then prove role eligibility independently; keep old required history while adoption uncertain. A readable predecessor snapshot with missing accepted applied receipts may provide diagnostics but cannot become authoritative fallback. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use only qualified redundant history; quarantine ambiguity; never reclaim live pins or invent a commit; existing IDs REQ-68DD6911725386CDAE6E-813FFB0E44, REQ-68DD6911725386CDAE6E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Dependency boundary: use cluster membership qualification, WAL/StoragePort expected exact prefix/member facts and existing transaction application ownership when accepted replay decisions apply. Do not import recovery, backup or concrete native provider to select an alternate root or fabricate readiness; requested repair uses scoped authorized evidence supplied by owners. Missing rooted identity, complete coverage or allowed same-attempt adoption keeps isolated, protects required inputs and forb […]; existing IDs TEST-68DD6911725386CDAE6E-28E4535CA7 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: When current scope, comparable root and qualified copy proof all agree, the authorized receiver can stage and separately adopt a repair. A hash at a different frontier is incomparable; a stale fence after staging cannot replace the authoritative root. Close losing scratch with quarantine/retention evidence intact, and start repair again only with independently current proof, never by transplanting leader authority. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R132; L100: R132-REPF17: Stage a synthetic repair selected by qualified authority but change the authorized root or attempt evidence before promotion. The prior active replica remains untouched; a same-root positive fixture may proceed only after owner verification and fence. Keep staged and active root inventories separate so successful copy cannot be misreported as promoted repair.; existing IDs TEST-68DD6911725386CDAE6E-28E4535CA7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-68DD6911725386CDAE6E-813FFB0E44, REQ-68DD6911725386CDAE6E-6D2BA34116 and existing verification identifiers TEST-68DD6911725386CDAE6E-28E4535CA7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified source/frontier, pins and ordered evidence to bounded repair step.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [verification.contract.md](verification.contract.md) · [stream.contract.md](stream.contract.md).

### Normative behaviour and paired acceptance

**REQ-68DD6911725386CDAE6E-R154-01.** Repair MUST verify required contiguous prefix and scoped source before replacing damaged extent.

**TEST-68DD6911725386CDAE6E-R154-01 (NotRun; verifies REQ-68DD6911725386CDAE6E-R154-01).** NotRun — Target requires log 5–8; provider supplies 5,6,8; refuse repair completion.

**REQ-68DD6911725386CDAE6E-R154-02.** Repair MUST retain protected source/target history through uncertain adoption.

**TEST-68DD6911725386CDAE6E-R154-02 (NotRun; verifies REQ-68DD6911725386CDAE6E-R154-02).** NotRun — Copied repaired extent is checksum-valid but adoption reply lost; both relevant pins retained.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Classify mismatch only after same-scope comparable complete challenge evidence. Repair stages separately verified authoritative snapshot and needed suffix, preserves original quarantined copy until authorized installation and placement. Transport success cannot clear quarantine or promote membership.

Readiness: targeted design refinement only. Qualified source-selection, repair install/fence evidence and registry remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-68DD6911725386CDAE6E-R193-01.** Repair MUST preserve quarantined state when the replacement proof or current install authority is missing.

**TEST-68DD6911725386CDAE6E-R193-01 (NotRun; verifies REQ-68DD6911725386CDAE6E-R193-01).** Mismatch at cut 40 under current configuration; stage logically matching source snapshot but change config before install. No quarantine clear or voting grant; requalify under new attempt or discard staged copy.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Qualified source-selection, repair install/fence evidence and registry remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Model fresh rejoin attempt from quarantined to staged to CatchUpVerified candidate, requiring exact attempt/group/config and completion marker; no Serving/Voter transition.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-68DD6911725386CDAE6E-R195-01.** Repair model MUST not clear quarantine or confer serving authority from stale-stage proof.

**TEST-68DD6911725386CDAE6E-R195-01 (NotRun; verifies REQ-68DD6911725386CDAE6E-R195-01).** RM-05 attempt7/E proof under E+1 held; matching complete proof records candidate catch-up only.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/repair.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-68DD6911725386CDAE6E-R196-01.** Preserve exact approved role crates/samueldb-replication/src/repair.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-68DD6911725386CDAE6E-R196-01 (NotRun; verifies REQ-68DD6911725386CDAE6E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/repair.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-68DD6911725386CDAE6E-R235-01.** Exact same group/config/attempt and complete installed fixture marker allows CatchUpVerified only, stale remains held. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-68DD6911725386CDAE6E-R235-01 (NotRun in design; verifies REQ-68DD6911725386CDAE6E-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
