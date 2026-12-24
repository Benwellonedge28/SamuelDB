---
document_id: "SDB-DOC-AB0D741C909E66A5A75C"
title: "Rust contract: crates/samueldb-distributed/src/shard.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/shard.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/shard.contract.md"
implementation_path: "crates/samueldb-distributed/src/shard.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AB0D741C909E66A5A75C-813FFB0E44","REQ-AB0D741C909E66A5A75C-6D2BA34116","REQ-AB0D741C909E66A5A75C-R154-01","REQ-AB0D741C909E66A5A75C-R154-02","REQ-AB0D741C909E66A5A75C-R193-01","REQ-AB0D741C909E66A5A75C-R195-01","REQ-AB0D741C909E66A5A75C-R196-01"]
test_ids: ["TEST-AB0D741C909E66A5A75C-A2E94225D0","TEST-AB0D741C909E66A5A75C-25FC8B2EAD","TEST-AB0D741C909E66A5A75C-D7459C4D65","TEST-AB0D741C909E66A5A75C-R154-01","TEST-AB0D741C909E66A5A75C-R154-02","TEST-AB0D741C909E66A5A75C-R193-01","TEST-AB0D741C909E66A5A75C-R195-01","TEST-AB0D741C909E66A5A75C-R196-01"]
referenced_requirement_ids: ["F31","F32","F33","P099"]
prior_document_sha256: "bc86fdb733b720c46bc868510140855063bc36ade12716609c85bf4cc1e29482"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "14d0932cf49a68b6ef20db56b3547b5c2da5fb92149cb9c599cde069a33cbc19"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AB0D741C909E66A5A75C-813FFB0E44","REQ-AB0D741C909E66A5A75C-6D2BA34116"],"dependency":["TEST-AB0D741C909E66A5A75C-D7459C4D65"],"verification":["TEST-AB0D741C909E66A5A75C-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-AB0D741C909E66A5A75C-R154-01","test":"TEST-AB0D741C909E66A5A75C-R154-01","status":"NotRun"},{"requirement":"REQ-AB0D741C909E66A5A75C-R154-02","test":"TEST-AB0D741C909E66A5A75C-R154-02","status":"NotRun"},{"requirement":"REQ-AB0D741C909E66A5A75C-R193-01","test":"TEST-AB0D741C909E66A5A75C-R193-01","status":"NotRun"},{"requirement":"REQ-AB0D741C909E66A5A75C-R195-01","test":"TEST-AB0D741C909E66A5A75C-R195-01","status":"NotRun"},{"requirement":"REQ-AB0D741C909E66A5A75C-R196-01","test":"TEST-AB0D741C909E66A5A75C-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Owner/fence persistence, handoff and routing evidence contracts remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/shard.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/shard.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Shard identity, half-open typed range, map epoch and current owner evidence → scoped shard handle.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Require matching range and topology epoch, with a single admitted writer; never implicitly use a redirected shard as authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleOwner or OutOfRange returns no write grant or partial effect.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Place key m at split [a,m) and [m,z), then assert only the right range's current owner may admit it.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Per-source shard copy convergence (R077)

Project each authoritative source commit using old and new keys. A write crossing split boundary yields paired tombstone and insert tied to the same source commit/mutation ordinal. A current destination posting is not proof that the opposite range received its tombstone.

## Exact ownership through movement and replication (R081)

Bind each handle to scoped shard incarnation, qualified range and role. Two successive owners of identical ranges do not share writer authorization. Historical read pins, where retained, do not confer new admission. A delayed old-incarnation command after cutover fails even if unchanged comparator and key bounds match.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M19-024](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m19-024).

A custom placement provider may submit an inert range and destination plan. Validate exact comparator, normalized half-open coverage, residency and authority generations outside the provider before activation. A plan omitting the middle range or advertising two writable owners is rejected without changing the committed topology.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input shard incarnation, role evidence and typed operation lease; output scoped read/write eligibility for named cut. Track readable application progress separately from current writer authority and never reissue old writer leases after restart. When role retires, fence fresh admissions while protected owned work drains. A caught-up but not currently authorized member can satisfy no stronger read or write promise just because its local rows match.

## Paired interface R091 · M07

[Integration rule M07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m07) · [Counterpart](../../../crates/samueldb-cluster/src/topology.contract.md).

M07 consumer of cluster/src/topology: authorize write only against current committed mapping, exact covered typed key range and current writer incarnation. Reject stale redirect hints or overlapping membership before dispatch. Fixture returned exact p=10 under valid split goes to [10,20) once; an older full-range owner cannot start a new write even if it still serves its qualified old reader.

## Implementation acceptance R097-STORAGE-10

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate APPLIED-NOT-WRITER: present a verified same-cut readable shard and separately expired write lease. Read eligibility remains only under actually named independently qualified mode; lease lapse refuses writes and doesn't authorize a stronger read. Close late owner work only after proper fence and drain. Fixture a replica with exact current row cut but no permitted role cannot open ordinary writer.

## End-to-end schedule R099-T05-3

[Implementation schedule T05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t05) · [Step 1](../../../crates/samueldb-cluster/src/membership.contract.md#end-to-end-schedule-r099-t05-1) · [Step 2](../../../crates/samueldb-distributed/src/rebalance.contract.md#end-to-end-schedule-r099-t05-2). Documentary acceptance only; not executed.

T05 · Step 3 of 3. Authorize new writer only after committed topology and fence, not a candidate's diagnostic. Reject delayed old-writer preparation at moved key after activation; this local refusal cannot imply global abort of a different already-enrolled operation. Observe old reader eligibility, new write scope and actual effect count separately.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T05 record independently observed old writer fence, exact committed topology and prospective new-writer admissions. A candidate carrying new epoch claims can neither accept work nor reset old holds before the real predecessor fence and membership commit. Positive activation must prove no overlap of authorized writers at the affected range.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require the topology authority's committed affected-range epoch and its predecessor writer fence before admitting any new owner. Validate the two together, then provide the new scoped writer admission to transaction routing without overlap with old ownership. A candidate epoch, open predecessor fence or unknown protection state stops activation rather than clearing existing holds.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A verified current owner fence and committed exact topology can open the authorized writer. A proposed successor with correct-looking range but missing predecessor closure must not start it or close old protections. Rebind only after independent committed transition; stale arrivals cannot rewrite scope or give both owners active write conditions.

## Master clause reconciliation R119 M19-006

[Pinned master clause M19-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L975-L975) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m19-006). Reviewed-partial; design only, runtime NotRun.

Bind candidate shard placement to the exact logical range, target incarnation, source predecessor and qualified placement evidence before staging. Current committed topology and verified predecessor fence, not a region label, permit activation of the new writer. A copied full range cannot itself establish ownership or remove the current source's retained protections.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A later multi-shard profile must prove no dual writer during ownership transition using current committed topology and predecessor fences. Advertising a successor while unverified old authority can still write blocks this profile. Keep the candidate inert until actual qualifying membership, closure and authority secure the same range.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consume committed range ownership/configuration through the qualified cluster and coordination owners and scope transaction via its allowed interface. Do not import physical storage to grant a writer from copied state or borrow host discovery as membership. A stale predecessor or missing exact current fence keeps the prospective writer closed without releasing the original owner's resources.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DF09: Use a fragment receipt from the correct shard name and applied position but the previous group incarnation. The current cut must not count it. Compare with same-scope authenticated receipt and retain the full scope/group/range/incarnation/local-coordinate tuple so equality of human-readable names or index alone cannot pass.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AB0D741C909E66A5A75C-813FFB0E44 | 12 | requirement_group |
| REQ-AB0D741C909E66A5A75C-6D2BA34116 | 17 | requirement_group |
| TEST-AB0D741C909E66A5A75C-A2E94225D0 | 22 | evidence_group |
| TEST-AB0D741C909E66A5A75C-25FC8B2EAD | 65 | evidence_group |
| TEST-AB0D741C909E66A5A75C-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input shard incarnation, role evidence and typed operation lease; output scoped read/write eligibility for named cut. Track readable application progress separately from current writer authority and never reissue old writer leases after restart. When role retires, fence fresh admissions while protected owned work drains. A caught-up but not currently authorized member can satisfy no stronger read or write promise just because its local rows match. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Require matching range and topology epoch, with a single admitted writer; never implicitly use a redirected shard as authority.; existing IDs REQ-AB0D741C909E66A5A75C-813FFB0E44, REQ-AB0D741C909E66A5A75C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Consume committed range ownership/configuration through the qualified cluster and coordination owners and scope transaction via its allowed interface. Do not import physical storage to grant a writer from copied state or borrow host discovery as membership. A stale predecessor or missing exact current fence keeps the prospective writer closed without releasing the original owner's resources.; existing IDs TEST-AB0D741C909E66A5A75C-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: A verified current owner fence and committed exact topology can open the authorized writer. A proposed successor with correct-looking range but missing predecessor closure must not start it or close old protections. Rebind only after independent committed transition; stale arrivals cannot rewrite scope or give both owners active write conditions. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: R133-DF09: Use a fragment receipt from the correct shard name and applied position but the previous group incarnation. The current cut must not count it. Compare with same-scope authenticated receipt and retain the full scope/group/range/incarnation/local-coordinate tuple so equality of human-readable names or index alone cannot pass.; existing IDs TEST-AB0D741C909E66A5A75C-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AB0D741C909E66A5A75C-813FFB0E44, REQ-AB0D741C909E66A5A75C-6D2BA34116 and existing verification identifiers TEST-AB0D741C909E66A5A75C-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Shard ID, typed range, epoch and committed owner to scoped handle.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [routing.contract.md](routing.contract.md) · [partition.contract.md](partition.contract.md).

### Normative behaviour and paired acceptance

**REQ-AB0D741C909E66A5A75C-R154-01.** Shard MUST enforce half-open key boundary at admission.

**TEST-AB0D741C909E66A5A75C-R154-01 (NotRun; verifies REQ-AB0D741C909E66A5A75C-R154-01).** NotRun — Map [0,50),[50,90); key 50 rejected by left shard, right eligible only with owner proof.

**REQ-AB0D741C909E66A5A75C-R154-02.** Shard MUST not reuse stale handle after epoch changes even if range text unchanged.

**TEST-AB0D741C909E66A5A75C-R154-02 (NotRun; verifies REQ-AB0D741C909E66A5A75C-R154-02).** NotRun — Group G loses ownership of [0,10) to H; G handle epoch 8 refuses write at 9.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep logical range identity, current owner generation and writer fence separate. Staged new replica may catch up without writable authority; each write admission checks current owner and fence. Equal data hashes at old/new owner do not prove exclusive authority.

Readiness: targeted design refinement only. Owner/fence persistence, handoff and routing evidence contracts remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-AB0D741C909E66A5A75C-R193-01.** Shard MUST deny mutation at staged successor until exact committed new-owner epoch and fencing proof qualify.

**TEST-AB0D741C909E66A5A75C-R193-01 (NotRun; verifies REQ-AB0D741C909E66A5A75C-R193-01).** Target T catches up and digest matches source S while route remains E. Attempt writes at T and S with old epoch after qualified cutover E+1: T before cutover and S after cutover both refuse.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Owner/fence persistence, handoff and routing evidence contracts remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Classify fixture writer predicate by exact owner group/epoch/current fence, stage-only target cannot qualify; no live publication or writer capability.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-AB0D741C909E66A5A75C-R195-01.** Shard model MUST disallow simultaneous old/source and staged successor eligibility under same map generation.

**TEST-AB0D741C909E66A5A75C-R195-01 (NotRun; verifies REQ-AB0D741C909E66A5A75C-R195-01).** DTM-05 B staged while A,E authoritative; after E+1 A stale, B eligible only as fixture predicate.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/shard.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AB0D741C909E66A5A75C-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/shard.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AB0D741C909E66A5A75C-R196-01 (NotRun; verifies REQ-AB0D741C909E66A5A75C-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/shard.contract.md membership and scope DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-AB0D741C909E66A5A75C-R235-01.** Exact current group/epoch/fence and non-stage-only fixture writer predicate. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-AB0D741C909E66A5A75C-R235-01 (NotRun in design; verifies REQ-AB0D741C909E66A5A75C-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
