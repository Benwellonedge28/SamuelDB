---
document_id: "SDB-DOC-BB6BEA57ECA192AFB5B4"
title: "Rust contract: crates/samueldb-cluster/src/rebalancing.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/rebalancing.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/rebalancing.contract.md"
implementation_path: "crates/samueldb-cluster/src/rebalancing.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BB6BEA57ECA192AFB5B4-813FFB0E44","REQ-BB6BEA57ECA192AFB5B4-6D2BA34116","REQ-BB6BEA57ECA192AFB5B4-R154-01","REQ-BB6BEA57ECA192AFB5B4-R154-02","REQ-BB6BEA57ECA192AFB5B4-R193-01","REQ-BB6BEA57ECA192AFB5B4-R195-01","REQ-BB6BEA57ECA192AFB5B4-R196-01"]
test_ids: ["TEST-BB6BEA57ECA192AFB5B4-A2E94225D0","TEST-BB6BEA57ECA192AFB5B4-5C3208C2F6","TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5","TEST-BB6BEA57ECA192AFB5B4-R154-01","TEST-BB6BEA57ECA192AFB5B4-R154-02","TEST-BB6BEA57ECA192AFB5B4-R193-01","TEST-BB6BEA57ECA192AFB5B4-R195-01","TEST-BB6BEA57ECA192AFB5B4-R196-01"]
referenced_requirement_ids: ["F29","F30","F32"]
prior_document_sha256: "1f29fc86586fe05dad3b8d40859a23c79efb4a11c0bcd564c61812648637064e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "58235c159e3b92e287ceeecfee1c72a3eafda2f10ca2b8f8ebc2a8cb7ec58a50"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BB6BEA57ECA192AFB5B4-813FFB0E44","REQ-BB6BEA57ECA192AFB5B4-6D2BA34116"],"dependency":["TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5"],"verification":["TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-BB6BEA57ECA192AFB5B4-R154-01","test":"TEST-BB6BEA57ECA192AFB5B4-R154-01","status":"NotRun"},{"requirement":"REQ-BB6BEA57ECA192AFB5B4-R154-02","test":"TEST-BB6BEA57ECA192AFB5B4-R154-02","status":"NotRun"},{"requirement":"REQ-BB6BEA57ECA192AFB5B4-R193-01","test":"TEST-BB6BEA57ECA192AFB5B4-R193-01","status":"NotRun"},{"requirement":"REQ-BB6BEA57ECA192AFB5B4-R195-01","test":"TEST-BB6BEA57ECA192AFB5B4-R195-01","status":"NotRun"},{"requirement":"REQ-BB6BEA57ECA192AFB5B4-R196-01","test":"TEST-BB6BEA57ECA192AFB5B4-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact planner costs/layout and distributed movement handoff contract remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["PLACE-FIX0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/rebalancing.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/rebalancing.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Observed peer/topology and approved group/placement proposal → staged qualified change

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Authenticate and stage snapshot/log, keep old authority until verified frontier/fence and committed new epoch

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unavailable or PolicyDenied if old owner not fenced or residency denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A discovered untrusted node never votes or accepts writes
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Per-source shard copy convergence (R077)

Reserve all source retention pins and destination capacity before convergence. Bounded backlog can pause, but loses proof if any required pin expires; destination stage remains private and requires re-admitted rebuild. Never shrink coverage to available budget.

## Exact ownership through movement and replication (R081)

Keep policy selection of destinations distinct from committed authority transfer. Evaluate residency and provider eligibility for each affected scope, then expire staged plans on predecessor change; a lease loss before activation cannot beautify a blocked proposal into partial success. Distinguish destination capacity failure from currently committed ownership.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProposePlacement accepts predecessor committed epoch, typed covered ranges, target eligibility and recorded cross-owner dependencies. Order by canonical range, independently verify no gap and no overlap, then pass inert proposal for scoped authorization and fence. Test current parent still owns [0,20) while proposed [0,10),[10,20) is staging; revoke target eligibility and preserve old placement. Complete copy is not evidence of fenced cutover.

## Paired interface R092 · R10

[Integration rule R10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r10) · [Counterpart](../../../crates/samueldb-distributed/src/query.contract.md).

R10 producer for distributed/src/query: provide committed routing change boundary and exact affected scope, distinguish private staged destination from authorized map. Do not annotate a new route as eligible because transfer finished. For overlapping old/new candidate copies, reads cannot double-count both because bytes are present; keep exact historical pin eligibility separate.

## Implementation acceptance R097-STORAGE-06

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NODE-MOVE-PHASES: stage target node snapshot under exact move attempt, then invalidate target membership before requesting install. Known private stage can be discarded after owned borrowers drain; uncertain prior install must be reconciled, and old source role/history protected. Positive control independently proves target frontier, current allowed placement and owner fence before the qualified transition rather than using private stage presence.

## End-to-end schedule R101-T05-2

[Implementation schedule T05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t05) · [Step 1](../../../crates/samueldb-cluster/src/node.contract.md#end-to-end-schedule-r101-t05-1) · [Step 3](../../../crates/samueldb-distributed/src/partition.contract.md#end-to-end-schedule-r101-t05-3). Documentary acceptance only; not executed.

T05 · Step 2 of 3. Pin old source and queue bounded copy to B2; at resume compare the stage and identity against qualifying authority. Negative leaves the committed source owner unchanged and cleans partial destination staging only; valid B2 can finish verified staging without changing ownership.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T05 record old source ownership, stage owner, applied prefix proof and cleanup after B2's grant expires. Read the authoritative routing map separately from staged routing output so copied bytes cannot impersonate publish. B3 must not continue the B2 stage by reusing an endpoint or capability nickname, and failure may release only private destination holds.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Pin the topology owner's committed source ownership and the target's admitted incarnation/grant before building a private copy. Deliver applied-prefix evidence under the same grant to the routing publication owner only after validation. Expired grant or changed incarnation stops promotion and drains only private destination holds; copied bytes do not change ownership.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A private copy bound to the original source, verified current placement and exact target incarnation can be caught up, but its completion cannot change ownership. If the destination incarnation or placement proof changes before adoption, the source stays authoritative and the losing target stage remains isolated until qualified cleanup. Use a fresh qualified stage/fence or resolve the same original decision if its outcome is uncertain.

## Master clause reconciliation R119 M19-037

[Pinned master clause M19-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1020-L1020) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m19-037). Reviewed-partial; design only, runtime NotRun.

A reachable regional replacement is a candidate, not a current owner. Preserve old routing until the qualified committed authority verifies exact target coverage, old-owner fence and the required closure of enrolled/prepared work. A region outage or apparently complete copy is insufficient for promotion; keep unrelated protections intact while status remains uncertain.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Optional topology movement requires exact copy scope, verified catch-up, committed predecessor and prepared-work drain proof. The target restart or replacement-incarnation fixture must show its old stage privately abandoned without ownership change. Keep balance automation disabled when either copied extent or actual old authority is unobserved.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use scoped cluster evidence and allowed platform/protocol interfaces for candidate transport/placement, leaving actual distributed coordination and predecessor closure proof to their qualified owners. A new reverse edge to distributed, replication or concrete storage cannot be justified by needing faster staging. Missing current fence retains the old committed map and legal source protections.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Stage a private destination copy for B2 while authoritative routing remains with source A. Expire B2's grant, then offer B3 at the same endpoint with the full stage digest but without the predecessor gate. Expect no map publication or inherited stage ownership and only private owned holds released. Retain independent route history, copied prefix extent, expiry and stage ownership/cleanup evidence.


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
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L39: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BB6BEA57ECA192AFB5B4-813FFB0E44 | 12 | requirement_group |
| REQ-BB6BEA57ECA192AFB5B4-6D2BA34116 | 17 | requirement_group |
| TEST-BB6BEA57ECA192AFB5B4-A2E94225D0 | 22 | evidence_group |
| TEST-BB6BEA57ECA192AFB5B4-5C3208C2F6 | 59 | evidence_group |
| TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: ProposePlacement accepts predecessor committed epoch, typed covered ranges, target eligibility and recorded cross-owner dependencies. Order by canonical range, independently verify no gap and no overlap, then pass inert proposal for scoped authorization and fence. Test current parent still owns [0,20) while proposed [0,10),[10,20) is staging; revoke target eligibility and preserve old placement. Complete copy is not evidence of fenced cutover. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Authenticate and stage snapshot/log, keep old authority until verified frontier/fence and committed new epoch; existing IDs REQ-BB6BEA57ECA192AFB5B4-813FFB0E44, REQ-BB6BEA57ECA192AFB5B4-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Use scoped cluster evidence and allowed platform/protocol interfaces for candidate transport/placement, leaving actual distributed coordination and predecessor closure proof to their qualified owners. A new reverse edge to distributed, replication or concrete storage cannot be justified by needing faster staging. Missing current fence retains the old committed map and legal source protections.; existing IDs TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: A private copy bound to the original source, verified current placement and exact target incarnation can be caught up, but its completion cannot change ownership. If the destination incarnation or placement proof changes before adoption, the source stays authoritative and the losing target stage remains isolated until qualified cleanup. Use a fresh qualified stage/fence or resolve the same original decision if its outcome is uncertain. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Stage a private destination copy for B2 while authoritative routing remains with source A. Expire B2's grant, then offer B3 at the same endpoint with the full stage digest but without the predecessor gate. Expect no map publication or inherited stage ownership and only private owned holds released. Retain independent route history, copied prefix extent, expiry and stage ownership/cleanup evidence.; existing IDs TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BB6BEA57ECA192AFB5B4-813FFB0E44, REQ-BB6BEA57ECA192AFB5B4-6D2BA34116 and existing verification identifiers TEST-BB6BEA57ECA192AFB5B4-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Observed topology and approved membership/placement proposal to private staged change.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [placement.contract.md](placement.contract.md) · [membership.contract.md](membership.contract.md).

### Normative behaviour and paired acceptance

**REQ-BB6BEA57ECA192AFB5B4-R154-01.** Rebalancing MUST preserve incumbent ownership until authorized committed transition.

**TEST-BB6BEA57ECA192AFB5B4-R154-01 (NotRun; verifies REQ-BB6BEA57ECA192AFB5B4-R154-01).** NotRun — Copy shard to node D, interrupt before transition witness; D remains nonserving.

**REQ-BB6BEA57ECA192AFB5B4-R154-02.** Rebalancing MUST refuse untrusted targets even when discovery reports healthy capacity.

**TEST-BB6BEA57ECA192AFB5B4-R154-02 (NotRun; verifies REQ-BB6BEA57ECA192AFB5B4-R154-02).** NotRun — Peer U self-advertises 1 TB free but registry has no trust proof; no staging admission.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Track requested target, admitted topology generation, planned range/peer and staging status separately from committed movement. On stale topology before execution, mark proposal obsolete; after movement handoff retain original operation and resolve owner rather than auto-retargeting. Resource cleanup cannot dissolve committed move.

Readiness: targeted design refinement only. Exact planner costs/layout and distributed movement handoff contract remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-BB6BEA57ECA192AFB5B4-R193-01.** Cluster rebalance MUST never retarget a possibly dispatched movement merely because the destination becomes unhealthy.

**TEST-BB6BEA57ECA192AFB5B4-R193-01 (NotRun; verifies REQ-BB6BEA57ECA192AFB5B4-R193-01).** Plan move to D under topology E; handoff, lose response, refresh topology removing D. Hold original move unresolved until distributed owner proof; no automatic D→F move.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact planner costs/layout and distributed movement handoff contract remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Model immutable proposed movement identity and before/after possible-handoff boundary under topology changes; old plan obsolete predispatch, possibly dispatched plan unresolved until exact terminal marker.

Scoped only to PLACE-FIX0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [334-r049-replication-recovery-evidence.md](../../../docs/implementation/334-r049-replication-recovery-evidence.md).

**REQ-BB6BEA57ECA192AFB5B4-R195-01.** Rebalance planning reference MUST not silently retarget unknown dispatched operation.

**TEST-BB6BEA57ECA192AFB5B4-R195-01 (NotRun; verifies REQ-BB6BEA57ECA192AFB5B4-R195-01).** PF0-03 C removed after handoff keeps original unresolved; no D replacement.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/rebalancing.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): PLACE-FIX0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BB6BEA57ECA192AFB5B4-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/rebalancing.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BB6BEA57ECA192AFB5B4-R196-01 (NotRun; verifies REQ-BB6BEA57ECA192AFB5B4-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/rebalancing.contract.md membership and scope PLACE-FIX0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-BB6BEA57ECA192AFB5B4-R234-01.** Maintain exact original move identity including range, target, incarnation and epoch. Before handoff changed epoch obsoletes; possible handoff stays unresolved until exact original terminal fixture marker, no dispatch. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-BB6BEA57ECA192AFB5B4-R234-01 (NotRun in design; verifies REQ-BB6BEA57ECA192AFB5B4-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.
