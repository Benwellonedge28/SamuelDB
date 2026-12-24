---
document_id: "SDB-DOC-A5493B16DBE9264DAFD0"
title: "Rust contract: crates/samueldb-cluster/src/topology.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/topology.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/topology.contract.md"
implementation_path: "crates/samueldb-cluster/src/topology.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A5493B16DBE9264DAFD0-813FFB0E44","REQ-A5493B16DBE9264DAFD0-6D2BA34116","REQ-A5493B16DBE9264DAFD0-R154-01","REQ-A5493B16DBE9264DAFD0-R154-02","REQ-A5493B16DBE9264DAFD0-R193-01","REQ-A5493B16DBE9264DAFD0-R195-01","REQ-A5493B16DBE9264DAFD0-R196-01"]
test_ids: ["TEST-A5493B16DBE9264DAFD0-A2E94225D0","TEST-A5493B16DBE9264DAFD0-1490C7B0CB","TEST-A5493B16DBE9264DAFD0-D4C24235AF","TEST-A5493B16DBE9264DAFD0-R154-01","TEST-A5493B16DBE9264DAFD0-R154-02","TEST-A5493B16DBE9264DAFD0-R193-01","TEST-A5493B16DBE9264DAFD0-R195-01","TEST-A5493B16DBE9264DAFD0-R196-01"]
referenced_requirement_ids: ["F29","F30","F32"]
prior_document_sha256: "eda159cd0851f84f8c01a2b14995ec4d0837a44dc62e9cd5f38458666f08effb"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8027eca32315ed8c5cdb07b71a45e5f8bf4687a4075f2ab22dc464fcf0921c6c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A5493B16DBE9264DAFD0-813FFB0E44","REQ-A5493B16DBE9264DAFD0-6D2BA34116"],"dependency":["TEST-A5493B16DBE9264DAFD0-D4C24235AF"],"verification":["TEST-A5493B16DBE9264DAFD0-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-A5493B16DBE9264DAFD0-R154-01","test":"TEST-A5493B16DBE9264DAFD0-R154-01","status":"NotRun"},{"requirement":"REQ-A5493B16DBE9264DAFD0-R154-02","test":"TEST-A5493B16DBE9264DAFD0-R154-02","status":"NotRun"},{"requirement":"REQ-A5493B16DBE9264DAFD0-R193-01","test":"TEST-A5493B16DBE9264DAFD0-R193-01","status":"NotRun"},{"requirement":"REQ-A5493B16DBE9264DAFD0-R195-01","test":"TEST-A5493B16DBE9264DAFD0-R195-01","status":"NotRun"},{"requirement":"REQ-A5493B16DBE9264DAFD0-R196-01","test":"TEST-A5493B16DBE9264DAFD0-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact committed topology representation and atomic view publication interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["JOINT-COUNT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/topology.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/topology.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Committed topology map and typed epoch-bound move request → admissible topology change proposal.

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check source ownership, disjoint coverage and destination eligibility without mutating the authoritative map or inventing a joint frontier.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleTopology or InvalidCoverage leaves all ranges and ownership unchanged.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Propose adjacent [a,m) and [m,z) as a merge, then introduce overlapping or missing coverage and assert typed refusal before proposal activation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact stale reads across topology changes (R071)

Topology view distinguishes live versus independently declared retained-history serving modes under current epoch, group/incarnation and coverage. A signed stale ticket, retained bytes, previous routing permission or a reachable host cannot create a history assignment. Publish mode and eligible endpoint generation atomically with map version.

## Per-source shard copy convergence (R077)

Verify and bind the complete per-source convergence vector, target roots, exact source fences and plan-bound range descriptors in the same map activation decision. Older/different generation copy evidence cannot authorize activation even if row counts agree.

## Exact ownership through movement and replication (R081)

Validate exact mapped cover, unique admitted write owner for each affected region and comparator-compatible boundaries before submitting a proposal. Detect overlap even when both intervals name the same participant; do not normalize away an inconsistent map. A valid proposal is not visible committed topology.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact committed topology and expected generation; output coherent read-only view or conditional change precondition. Check all related group/partition/placement references against that generation rather than stitching fresh but incompatible partial views. Drop uninstalled topology references on comparator mismatch. Recent routes from two different epochs cannot make a single valid replacement view.

## Paired interface R091 · M07

[Integration rule M07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m07) · [Counterpart](../../../crates/samueldb-distributed/src/shard.contract.md).

M07 producer for distributed/src/shard: pass committed exact map, scope, epoch and nonoverlapping owned range proof independently from proposals or labels. A staged split and expected owner can affect planning but cannot become a writer grant. Fixture an equal address in two epochs still provides two distinct scoped authority references.

## Implementation acceptance R096-ROOT-17

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C17. Fixture committed [0,4),[4,8) and exact cutover to intended scoped replacements preserving comparator. Substituting proposal [0,4),[5,8) leaves gap at 4. Reject before any role exposure even when existing data lacks key 4; private shape inspection does not advance epoch. Positive exact committed route proof grants only right owner at key 4.

## End-to-end schedule R100-T05-3

[Implementation schedule T05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t05) · [Step 1](../../../crates/samueldb-cluster/src/discovery.contract.md#end-to-end-schedule-r100-t05-1) · [Step 2](../../../crates/samueldb-cluster/src/placement.contract.md#end-to-end-schedule-r100-t05-2). Documentary acceptance only; not executed.

T05 · Step 3 of 3. During proposal validation change the placement-policy generation before adoption. No old proof can change the committed map, publish a route or justify a copy under the new policy. In the stable positive control return only a candidate for coverage-preserving move under exact committed predecessor; release failed proposal resources, and require separate consensus proof for any activation.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

In R100-T05 bind a candidate to its exact predecessor map and an independently recorded placement policy generation. Rotate policy before adoption and compare effective routes and epoch before/after; draft coverage and matching bytes are not quorum or current eligibility. Negative has no new map, resource reservation or route surviving fresh validation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require an exact committed predecessor and current placement policy generation before evaluating an authorized proposed map. Validate coverage and authority together, then hand the change to the committed topology publisher rather than directly changing routes. Policy rotation or unqualified predecessor stops adoption and leaves serving routes unchanged; coverage alone is not quorum.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A proposal with verified current predecessor and exact disjoint coverage can reach the existing committed-owner gate. A stale topology, overlapping ranges or switched residency policy stops before any authoritative route or map changes. Close only the abandoned proposal's private grants; a new proposal must acquire the current predecessor and policy, never promote the stale map by visual parity.

## Master clause reconciliation R119 M19-025

[Pinned master clause M19-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1000-L1000) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m19-025). Reviewed-partial; design only, runtime NotRun.

Partition-strategy extensibility is an inert proposal path against the same committed topology authority, not another owner. Require precise shared coverage semantics and current predecessor compatibility; extensions may propose but cannot create overlapping owners or commit a partition map. Coverage/proof mismatch leaves the existing map and unrelated holds unchanged.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later committed-topology release needs an actual map observation before and after a coverage and placement fence control. A range proposal with valid bytes but stale policy cannot acquire membership, publish routes or trigger copies. Refuse the transition and keep previous committed scope until both current owner and exact range coverage qualify.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The allowed cluster seams can publish scoped committed topology facts but must not invoke transaction/storage/distributed as direct dependencies to fabricate a current move. Role candidates and verified proposals are inert until their existing authoritative model commits. Missing source coverage or current generation leaves the old map intact.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-CM12: Supply a candidate newer topology and a stale receipt from a previously authorized cut. Verify the candidate alone grants no routing transition and stale receipt alone grants no continuation admission. Retain separately approved topology record, captured membership epoch and authoritative transfer proof on the positive control.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L43: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A5493B16DBE9264DAFD0-813FFB0E44 | 12 | requirement_group |
| REQ-A5493B16DBE9264DAFD0-6D2BA34116 | 17 | requirement_group |
| TEST-A5493B16DBE9264DAFD0-A2E94225D0 | 22 | evidence_group |
| TEST-A5493B16DBE9264DAFD0-1490C7B0CB | 63 | evidence_group |
| TEST-A5493B16DBE9264DAFD0-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input exact committed topology and expected generation; output coherent read-only view or conditional change precondition. Check all related group/partition/placement references against that generation rather than stitching fresh but incompatible partial views. Drop uninstalled topology references on comparator mismatch. Recent routes from two different epochs cannot make a single valid replacement view. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check source ownership, disjoint coverage and destination eligibility without mutating the authoritative map or inventing a joint frontier.; existing IDs REQ-A5493B16DBE9264DAFD0-813FFB0E44, REQ-A5493B16DBE9264DAFD0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R128; L98: The allowed cluster seams can publish scoped committed topology facts but must not invoke transaction/storage/distributed as direct dependencies to fabricate a current move. Role candidates and verified proposals are inert until their existing authoritative model commits. Missing source coverage or current generation leaves the old map intact.; existing IDs TEST-A5493B16DBE9264DAFD0-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R116; L80: A proposal with verified current predecessor and exact disjoint coverage can reach the existing committed-owner gate. A stale topology, overlapping ranges or switched residency policy stops before any authoritative route or map changes. Close only the abandoned proposal's private grants; a new proposal must acquire the current predecessor and policy, never promote the stale map by visual parity. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R133; L104: R133-CM12: Supply a candidate newer topology and a stale receipt from a previously authorized cut. Verify the candidate alone grants no routing transition and stale receipt alone grants no continuation admission. Retain separately approved topology record, captured membership epoch and authoritative transfer proof on the positive control.; existing IDs TEST-A5493B16DBE9264DAFD0-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A5493B16DBE9264DAFD0-813FFB0E44, REQ-A5493B16DBE9264DAFD0-6D2BA34116 and existing verification identifiers TEST-A5493B16DBE9264DAFD0-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Committed map, epoch and typed movement to admissible proposal.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [membership.contract.md](membership.contract.md) · [placement.contract.md](placement.contract.md).

### Normative behaviour and paired acceptance

**REQ-A5493B16DBE9264DAFD0-R154-01.** Topology proposal MUST reject gaps and overlaps in affected half-open ranges.

**TEST-A5493B16DBE9264DAFD0-R154-01 (NotRun; verifies REQ-A5493B16DBE9264DAFD0-R154-01).** NotRun — Replace [0,20) by [0,9) and [10,20); reject missing key 9 coverage.

**REQ-A5493B16DBE9264DAFD0-R154-02.** Topology MUST compare expected committed epoch before accepting new proposal.

**TEST-A5493B16DBE9264DAFD0-R154-02 (NotRun; verifies REQ-A5493B16DBE9264DAFD0-R154-02).** NotRun — Plan from epoch 13 remains queued while map goes to 14; reject stale proposal.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent one immutable generation-stamped committed topology view with explicit scope; partial refresh cannot mutate live map in place. Keep discovery/health hints separate, and compare generation plus source identity before exchanging published view.

Readiness: targeted design refinement only. Exact committed topology representation and atomic view publication interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-A5493B16DBE9264DAFD0-R193-01.** Topology publication MUST retain current committed map if a refresh contains mismatched generations or incomplete authoritative membership.

**TEST-A5493B16DBE9264DAFD0-R193-01 (NotRun; verifies REQ-A5493B16DBE9264DAFD0-R193-01).** Current E8 maps A/B; receive E9 for A and stale E8 for B. No mixed E9 map; requests use current authority or refuse without exposing uncommitted topology.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact committed topology representation and atomic view publication interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare complete ordered topology fixture views only when group and generation agree; missing completeness or mixed generations yields NotComparable. Check ordered unique stable IDs before match.

Scoped only to JOINT-COUNT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md).

**REQ-A5493B16DBE9264DAFD0-R195-01.** Topology model MUST not combine different generations into a comparable view.

**TEST-A5493B16DBE9264DAFD0-R195-01 (NotRun; verifies REQ-A5493B16DBE9264DAFD0-R195-01).** JC-04 same three keys from two epochs are NotComparable; incomplete current set not proof same topology.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/topology.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): JOINT-COUNT0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A5493B16DBE9264DAFD0-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/topology.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A5493B16DBE9264DAFD0-R196-01 (NotRun; verifies REQ-A5493B16DBE9264DAFD0-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/topology.contract.md membership and scope JOINT-COUNT0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-A5493B16DBE9264DAFD0-R234-01.** Complete exact group and epoch ordered unique NodeKey topology comparison; incomplete or different generation is NotComparable. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-A5493B16DBE9264DAFD0-R234-01 (NotRun in design; verifies REQ-A5493B16DBE9264DAFD0-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.
