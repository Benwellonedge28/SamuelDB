---
document_id: "SDB-DOC-434B57B605D5DF34550E"
title: "Rust contract: crates/samueldb-cluster/src/placement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/placement.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/placement.contract.md"
implementation_path: "crates/samueldb-cluster/src/placement.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-434B57B605D5DF34550E-813FFB0E44","REQ-434B57B605D5DF34550E-6D2BA34116","REQ-434B57B605D5DF34550E-R154-01","REQ-434B57B605D5DF34550E-R154-02","REQ-434B57B605D5DF34550E-R165-01","REQ-434B57B605D5DF34550E-R193-01","REQ-434B57B605D5DF34550E-R195-01","REQ-434B57B605D5DF34550E-R196-01"]
test_ids: ["TEST-434B57B605D5DF34550E-A2E94225D0","TEST-434B57B605D5DF34550E-E3641F06A0","TEST-434B57B605D5DF34550E-765BC025D7","TEST-434B57B605D5DF34550E-R154-01","TEST-434B57B605D5DF34550E-R154-02","TEST-434B57B605D5DF34550E-R165-01","TEST-434B57B605D5DF34550E-R193-01","TEST-434B57B605D5DF34550E-R195-01","TEST-434B57B605D5DF34550E-R196-01"]
referenced_requirement_ids: ["F11","F29","F30","F32"]
prior_document_sha256: "2a865ce3a3929826e3966e2459762e99b833dfd3ee370d558fb3c664cd7486d3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "41632162b2c904a8ee3cceca838e513cdd5309a144d1eaa9a3746ac8485299c2"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-434B57B605D5DF34550E-813FFB0E44","REQ-434B57B605D5DF34550E-6D2BA34116"],"dependency":["TEST-434B57B605D5DF34550E-765BC025D7"],"verification":["TEST-434B57B605D5DF34550E-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-434B57B605D5DF34550E-R154-01","test":"TEST-434B57B605D5DF34550E-R154-01","status":"NotRun"},{"requirement":"REQ-434B57B605D5DF34550E-R154-02","test":"TEST-434B57B605D5DF34550E-R154-02","status":"NotRun"},{"requirement":"REQ-434B57B605D5DF34550E-R165-01","test":"TEST-434B57B605D5DF34550E-R165-01","status":"NotRun"},{"requirement":"REQ-434B57B605D5DF34550E-R193-01","test":"TEST-434B57B605D5DF34550E-R193-01","status":"NotRun"},{"requirement":"REQ-434B57B605D5DF34550E-R195-01","test":"TEST-434B57B605D5DF34550E-R195-01","status":"NotRun"},{"requirement":"REQ-434B57B605D5DF34550E-R196-01","test":"TEST-434B57B605D5DF34550E-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact placement constraint schema, tie-break policy and region qualification owner review remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["PLACE-FIX0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/placement.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/placement.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Tenant placement policy, shard requirements and qualified node capabilities → eligible target set or blocked plan.

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate residency, media, key-custody and capacity before proposing a recipient, including staging and backup copies.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PlacementDenied or NoQualifiedTarget disallows copy instead of falling back to a forbidden zone.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A cheaper forbidden zone is absent from candidate targets even if it alone has enough temporary capacity.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Reconfiguration identity and vote qualification (R078)

Revalidate learner residence and key-domain eligibility at promotion, not just during initial copy. A physically verified current prefix cannot confer current election or placement authority after grant revocation. For derived exports separately qualify exact relay/target and key-processing locations; a replaced alias stops movement without implicit reroute.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input scoped placement request, current policy versions and approved inventory; output eligible candidate with proof or policy denial. Filter residency/trust/capability before ranking, then revalidate at owner publication; release a reservation if evidence expires before installation. Fixture latency improves in forbidden region, but no data or key is staged there and no unrestricted default is supplied.

## Paired interface R090 · F11

[Integration rule F11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f11) · [Counterpart](../../../crates/samueldb-distributed/src/partition.contract.md).

F11 producer for distributed/src/partition: emit an inert generation-bound provider and range proposal carrying required residency/media/key-custody and coverage constraints. A destination that qualifies capacity but not approved residency is ineligible even for transient staging. Implementations cannot use placement planner to mint topology activation.

## Implementation acceptance R097-STORAGE-05

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ELIGIBILITY-THEN-COST: prepare equally qualified candidates A/B with different costs and deterministic tie-break basis; revoke cheaper A's applicable residency/custody grant before authorized handoff. Revalidate before placing bytes: old A recommendation yields refusal without acting on B automatically; a separately selected and revalidated B can qualify. Release stale reservation and leave current placement in force.

## End-to-end schedule R100-T05-2

[Implementation schedule T05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t05) · [Step 1](../../../crates/samueldb-cluster/src/discovery.contract.md#end-to-end-schedule-r100-t05-1) · [Step 3](../../../crates/samueldb-cluster/src/topology.contract.md#end-to-end-schedule-r100-t05-3). Documentary acceptance only; not executed.

T05 · Step 2 of 3. Check the current tenant placement rule and key custody; J is otherwise fast but wrong region, K satisfies proof and is only eligible before its policy is changed. Freeze the corpus and comparison epoch. A staging copy must obey the same placement rule, not only final ownership.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

R100-T05 run the wrong-region J and approved K case with identical claimed resources and separately verified residency/key custody facts. Check actual destination object creations, including staging and backup, against allowed policy. A high-capacity wrong-region candidate must not create bytes or transfer a grant even if the final map remains unchanged.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Take capacity hints from discovery and independently current residency/key-custody evidence from policy and destination owners. Qualify the destination for all data roles before sending an eligible candidate to topology/rebalancing. Wrong-region or missing custody proof blocks staging, backups and grant transfer even if the candidate has sufficient advertised resources.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Qualified current policy and custody may nominate an eligible target before copy. Matching capacity in a disallowed zone or a changed policy generation cannot authorize even temporary staging; release any unadopted target grant while preserving source and independent holds. Re-evaluate current residency and target proof instead of quietly trying a forbidden fallback.

## Master clause reconciliation R117 M19-040

[Pinned master clause M19-040](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1023-L1023) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-040). Reviewed-partial; design only, runtime NotRun.

Apply approved data-residency restrictions to temporary copies and shadow stages as well as final owner candidates. Check region and key-custody proof before copy admission. Matching capacity in a forbidden zone is no fallback, and changing placement policy invalidates old proof even if logical data remains unchanged.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later distributed placement requires an independently verified tenant rule and explicit verified custody for both staging and final targets. An otherwise capable wrong-region or unqualified-key node must receive no bytes; lack of actual staging observation leaves this claim Incomplete. Keep the move disabled until allowed and denied controls run in one named topology profile.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing cluster topology scope, permitted security/host capability inputs and resource evidence to qualify candidates. Do not import concrete storage tiers, rebalancing decision authority from distributed, or cloud/vendor discovery as a policy bypass. Preserve old placement when exact residency/key custody or copy authorization is absent.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-CM13: Give a synthetic residency policy allowing one region while only out-of-region nodes satisfy requested replica capacity. Independent policy/capacity table yields no feasible plan; no affinity or resource preference overrides the required region. With an eligible node added, preserve candidate ordering/reasons separately from applied membership authorization.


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
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-434B57B605D5DF34550E-813FFB0E44 | 12 | requirement_group |
| REQ-434B57B605D5DF34550E-6D2BA34116 | 17 | requirement_group |
| TEST-434B57B605D5DF34550E-A2E94225D0 | 22 | evidence_group |
| TEST-434B57B605D5DF34550E-E3641F06A0 | 55 | evidence_group |
| TEST-434B57B605D5DF34550E-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input scoped placement request, current policy versions and approved inventory; output eligible candidate with proof or policy denial. Filter residency/trust/capability before ranking, then revalidate at owner publication; release a reservation if evidence expires before installation. Fixture latency improves in forbidden region, but no data or key is staged there and no unrestricted default is supplied. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate residency, media, key-custody and capacity before proposing a recipient, including staging and backup copies.; existing IDs REQ-434B57B605D5DF34550E-813FFB0E44, REQ-434B57B605D5DF34550E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Use existing cluster topology scope, permitted security/host capability inputs and resource evidence to qualify candidates. Do not import concrete storage tiers, rebalancing decision authority from distributed, or cloud/vendor discovery as a policy bypass. Preserve old placement when exact residency/key custody or copy authorization is absent.; existing IDs TEST-434B57B605D5DF34550E-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Qualified current policy and custody may nominate an eligible target before copy. Matching capacity in a disallowed zone or a changed policy generation cannot authorize even temporary staging; release any unadopted target grant while preserving source and independent holds. Re-evaluate current residency and target proof instead of quietly trying a forbidden fallback. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: R133-CM13: Give a synthetic residency policy allowing one region while only out-of-region nodes satisfy requested replica capacity. Independent policy/capacity table yields no feasible plan; no affinity or resource preference overrides the required region. With an eligible node added, preserve candidate ordering/reasons separately from applied membership authorization.; existing IDs TEST-434B57B605D5DF34550E-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-434B57B605D5DF34550E-813FFB0E44, REQ-434B57B605D5DF34550E-6D2BA34116 and existing verification identifiers TEST-434B57B605D5DF34550E-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Tenant policy, qualified capabilities and capacity to eligible target plan or blocked.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [topology.contract.md](topology.contract.md) · [rebalancing.contract.md](rebalancing.contract.md).

### Normative behaviour and paired acceptance

**REQ-434B57B605D5DF34550E-R154-01.** Placement MUST exclude prohibited locations regardless of capacity or cost.

**TEST-434B57B605D5DF34550E-R154-01 (NotRun; verifies REQ-434B57B605D5DF34550E-R154-01).** NotRun — Zone B has spare 90 units but tenant policy allows A only; A exhausted, plan blocked.

**REQ-434B57B605D5DF34550E-R154-02.** Placement MUST keep eligibility separate from authority to publish movement.

**TEST-434B57B605D5DF34550E-R154-02 (NotRun; verifies REQ-434B57B605D5DF34550E-R154-02).** NotRun — Candidate C satisfies policy and space, but no committed move proposal; C accepts no writes.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [health.contract.md](health.contract.md) · [membership.contract.md](membership.contract.md) · [topology.contract.md](topology.contract.md).

**REQ-434B57B605D5DF34550E-R165-01.** MUST treat healthy/discovered nodes as candidates only and pin exact membership and current placement constraints before advising a scoped destination. A recommendation cannot admit routing ownership or deploy a replica.

**TEST-434B57B605D5DF34550E-R165-01 (NotRun; verifies REQ-434B57B605D5DF34550E-R165-01).** NotRun: Health reports an available node not admitted by membership; withhold qualified placement recommendation. Same valid target from a prior generation also remains advisory and cannot authorize change.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Placement proposal consumes exact required residency/capability constraints, topology generation and candidate node evidence. Exclude unknown constraints, keep infeasibility explicit, and stabilize choice via policy-approved deterministic tie breaker, not ambient iteration order. Activation depends on independent transition evidence.

Readiness: targeted design refinement only. Exact placement constraint schema, tie-break policy and region qualification owner review remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-434B57B605D5DF34550E-R193-01.** Placement MUST return infeasible/unknown rather than degrade a mandatory placement requirement to preference.

**TEST-434B57B605D5DF34550E-R193-01 (NotRun; verifies REQ-434B57B605D5DF34550E-R193-01).** Expression requests two eligible nodes in allowed region and only one qualified candidate exists; a seemingly healthier outside node is excluded. No active placement or move is published.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact placement constraint schema, tie-break policy and region qualification owner review remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute eligible nodes from exact scope, policy epoch, region/domain/class/key constraints, capability and current health marker; deterministic sorted candidate selection with distinct-domain fixture rule, complete count first.

Scoped only to PLACE-FIX0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [334-r049-replication-recovery-evidence.md](../../../docs/implementation/334-r049-replication-recovery-evidence.md).

**REQ-434B57B605D5DF34550E-R195-01.** Placement reference MUST not relax required replica or fault-domain policy under infeasibility.

**TEST-434B57B605D5DF34550E-R195-01 (NotRun; verifies REQ-434B57B605D5DF34550E-R195-01).** PF0-01 A,C eligible distinct; C unknown -> infeasible.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/placement.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): PLACE-FIX0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-434B57B605D5DF34550E-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/placement.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-434B57B605D5DF34550E-R196-01 (NotRun; verifies REQ-434B57B605D5DF34550E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/placement.contract.md membership and scope PLACE-FIX0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-434B57B605D5DF34550E-R234-01.** Complete ordered unique candidate scan, independent exact policy/group/object/region/class/key/role/capability/authorization/health checks and deterministic distinct-domain first occurrence rule. Compute full eligible count before emitting nth candidate; insufficient count refuses weaker policy. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-434B57B605D5DF34550E-R234-01 (NotRun in design; verifies REQ-434B57B605D5DF34550E-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.
