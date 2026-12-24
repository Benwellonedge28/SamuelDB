---
document_id: "SDB-DOC-F11FE604C3287FED478B"
title: "Rust contract: crates/samueldb-cluster/src/health.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/health.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/health.contract.md"
implementation_path: "crates/samueldb-cluster/src/health.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F11FE604C3287FED478B-813FFB0E44","REQ-F11FE604C3287FED478B-6D2BA34116","REQ-F11FE604C3287FED478B-R154-01","REQ-F11FE604C3287FED478B-R154-02","REQ-F11FE604C3287FED478B-R193-01","REQ-F11FE604C3287FED478B-R195-01","REQ-F11FE604C3287FED478B-R196-01"]
test_ids: ["TEST-F11FE604C3287FED478B-A2E94225D0","TEST-F11FE604C3287FED478B-E3641F06A0","TEST-F11FE604C3287FED478B-765BC025D7","TEST-F11FE604C3287FED478B-R154-01","TEST-F11FE604C3287FED478B-R154-02","TEST-F11FE604C3287FED478B-R193-01","TEST-F11FE604C3287FED478B-R195-01","TEST-F11FE604C3287FED478B-R196-01"]
referenced_requirement_ids: ["F12","F29","F30","F32"]
prior_document_sha256: "19a75ef8572f98be6cb7e4bafdb23a1cb6fab99fa8046874c5c451d08c5da74c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bf97b17393488cbf586d52b00891c6f66dee0f95a36b1dfa236785bc5ebd0c81"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F11FE604C3287FED478B-813FFB0E44","REQ-F11FE604C3287FED478B-6D2BA34116"],"dependency":["TEST-F11FE604C3287FED478B-765BC025D7"],"verification":["TEST-F11FE604C3287FED478B-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-F11FE604C3287FED478B-R154-01","test":"TEST-F11FE604C3287FED478B-R154-01","status":"NotRun"},{"requirement":"REQ-F11FE604C3287FED478B-R154-02","test":"TEST-F11FE604C3287FED478B-R154-02","status":"NotRun"},{"requirement":"REQ-F11FE604C3287FED478B-R193-01","test":"TEST-F11FE604C3287FED478B-R193-01","status":"NotRun"},{"requirement":"REQ-F11FE604C3287FED478B-R195-01","test":"TEST-F11FE604C3287FED478B-R195-01","status":"NotRun"},{"requirement":"REQ-F11FE604C3287FED478B-R196-01","test":"TEST-F11FE604C3287FED478B-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Qualified clock/observation integrity and placement consumption interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["PLACE-FIX0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/health.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/health.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated service, recovery frontier and dependencies → redacted health/readiness reason

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Differentiate process liveness from profile readiness; use actual recovery/authorization result

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
NotReady when any required evidence absent; no test-success spoof

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Recorded recovered frontier and usable policy only unlock readiness
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Reconfiguration identity and vote qualification (R078)

Separate process reachable, election participant eligible and coherently applied read-ready. Reachable learners or stale peers cannot satisfy current resolver quorum. No aggregate health flag substitutes for configuration proof.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input freshness-tagged liveness probes plus separate authoritative role/apply facts; output independent liveness and role/readiness observations. Record timeout as missing or stale evidence, not as authority to remove a member or assume failure. Release probe resources before retry. A responsive but partitioned former leader may be alive while ineligible for strong reads and commits.

## Paired interface R090 · F12

[Integration rule F12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f12) · [Counterpart](../../../crates/samueldb-replication/src/lag.contract.md).

F12 consumer of replication/src/lag: distinguish transport liveness or healthy disk from proof of applied readiness for the selected scope and profile. A replication status at n with incomplete proof yields known lag/missing evidence where authorized, not zero or quorum success. Report observed freshness and expected authority separately, and never enable writes from a diagnostic summary.

## Implementation acceptance R097-STORAGE-02

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate HEALTH-CAUSE-SEPARATION: order observations as old successful liveness, effective role fence, then delayed health result from old role. UI/runtime health may report the peer alive under bounded freshness policy but final named eligibility remains fenced; a terminal check in that sequence cannot reset membership or grant leader writes. Dispose only probe credits, not role leases. Positive control supplies current-role/epoch and applied evidence before marking applicable service readiness.

## End-to-end schedule R101-T07-3

[Implementation schedule T07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t07) · [Step 1](../../../crates/samueldb-distributed/src/consensus.contract.md#end-to-end-schedule-r101-t07-1) · [Step 2](../../../crates/samueldb-replication/src/replica.contract.md#end-to-end-schedule-r101-t07-2). Documentary acceptance only; not executed.

T07 · Step 3 of 3. Process liveness can be true at reboot but does not imply group write readiness while recovery or valid leadership proof is missing. Positive only reflects matching committed membership, recovered prefix and independent qualified authority; negative exposes redacted NotReady and stays closed to writes without granting election rights.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T07 distinguish process-up observation from independently verified recovery prefix and qualified current role. Reboot before valid authority is re-established and exercise actual write admission alongside redacted health representation; alive may remain true but Ready and accepts-writes cannot. Missing liveness observations alone are not proof of safe failover.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Collect bounded process observations first, but require independently verified recovery prefix and current role proof from storage and membership before marking serving readiness. Pass health and ready dispositions separately to routing/admission owners. A reboot without fresh evidence may be alive yet cannot admit writes or induce failover merely because observations are missing.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A live process with independently confirmed current profile, recovered frontier and required authority may report eligibility; mere process-up after restart is only liveness. With stale or unresolved recovery/authorization, keep writes closed and disclose only safe status. Rerun the applicable readiness check with fresh owned evidence, not a new election or fabricated vote.

## Master clause reconciliation R118 M19-009

[Pinned master clause M19-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L978-L978) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-009). Reviewed-partial; design only, runtime NotRun.

Report observed process health, lag or suspected isolation separately from admitted current write readiness. A running peer lacking recovered exact prefix, scope or consensus authority cannot reopen writes. A timeout can prompt a scoped qualified owner decision, but does not manufacture election evidence, terminal abort or redispatch.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

A qualified later cluster deployment gates write readiness on actual current membership, applicable local recovery and justified authority, not liveness. Restart-before-authority and correct steady-state control must observe actual admission separately from redacted reports. If either is missing keep write readiness closed, without affecting independent embedded readiness.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Read role and readiness evidence from current qualified owner seams; cluster may consume provided typed facts but must not direct-import replica or distributed internals to manufacture health-based leadership. Observability of liveness does not authorize ordinary requests. Missing scoped readiness evidence keeps write access closed, even if process health still reports alive.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-CM11: Give the health view promptly responding peers but independently withhold durable quorum evidence. Health can describe observed connectivity but cannot offer write or readiness guarantees from it. Save both observation streams and verify health labels do not invoke membership or transaction decision code.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-F11FE604C3287FED478B-813FFB0E44 | 12 | requirement_group |
| REQ-F11FE604C3287FED478B-6D2BA34116 | 17 | requirement_group |
| TEST-F11FE604C3287FED478B-A2E94225D0 | 22 | evidence_group |
| TEST-F11FE604C3287FED478B-E3641F06A0 | 55 | evidence_group |
| TEST-F11FE604C3287FED478B-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input freshness-tagged liveness probes plus separate authoritative role/apply facts; output independent liveness and role/readiness observations. Record timeout as missing or stale evidence, not as authority to remove a member or assume failure. Release probe resources before retry. A responsive but partitioned former leader may be alive while ineligible for strong reads and commits. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Differentiate process liveness from profile readiness; use actual recovery/authorization result; existing IDs REQ-F11FE604C3287FED478B-813FFB0E44, REQ-F11FE604C3287FED478B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Read role and readiness evidence from current qualified owner seams; cluster may consume provided typed facts but must not direct-import replica or distributed internals to manufacture health-based leadership. Observability of liveness does not authorize ordinary requests. Missing scoped readiness evidence keeps write access closed, even if process health still reports alive.; existing IDs TEST-F11FE604C3287FED478B-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A live process with independently confirmed current profile, recovered frontier and required authority may report eligibility; mere process-up after restart is only liveness. With stale or unresolved recovery/authorization, keep writes closed and disclose only safe status. Rerun the applicable readiness check with fresh owned evidence, not a new election or fabricated vote. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: R133-CM11: Give the health view promptly responding peers but independently withhold durable quorum evidence. Health can describe observed connectivity but cannot offer write or readiness guarantees from it. Save both observation streams and verify health labels do not invoke membership or transaction decision code.; existing IDs TEST-F11FE604C3287FED478B-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F11FE604C3287FED478B-813FFB0E44, REQ-F11FE604C3287FED478B-6D2BA34116 and existing verification identifiers TEST-F11FE604C3287FED478B-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified service recovery and dependency evidence to scoped redacted health/readiness reason.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [membership.contract.md](membership.contract.md) · [node.contract.md](node.contract.md).

### Normative behaviour and paired acceptance

**REQ-F11FE604C3287FED478B-R154-01.** Readiness MUST require verified recovery frontier and usable policy.

**TEST-F11FE604C3287FED478B-R154-01 (NotRun; verifies REQ-F11FE604C3287FED478B-R154-01).** NotRun — Service responds to health ping at durable 18 but applied 16 with required frontier 18; not ready.

**REQ-F11FE604C3287FED478B-R154-02.** Health response MUST NOT disclose protected peer topology to unauthorized viewer.

**TEST-F11FE604C3287FED478B-R154-02 (NotRun; verifies REQ-F11FE604C3287FED478B-R154-02).** NotRun — Diagnostic request with no group scope receives redacted status without node addresses.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep per-incarnation health evidence distinct from topology eligibility; degrade observation to unknown after expiry, never commit membership removal or reassign writer from heartbeat timeout. Health view may advise placement but must retain observation scope and qualified clock semantics.

Readiness: targeted design refinement only. Qualified clock/observation integrity and placement consumption interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-F11FE604C3287FED478B-R193-01.** Health owner MUST leave membership/term/writer state unchanged when observational liveness is absent.

**TEST-F11FE604C3287FED478B-R193-01 (NotRun; verifies REQ-F11FE604C3287FED478B-R193-01).** Node replies at time t; observation expires while consensus unavailable, another node appears healthy. Health report unknown for old node; no member eviction, vote or new writer granted.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Qualified clock/observation integrity and placement consumption interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use supplied comparable incarnation/epoch and observation tick/expiry against explicit now, return Healthy/Unhealthy/Unknown as advisory state.

Scoped only to PLACE-FIX0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [334-r049-replication-recovery-evidence.md](../../../docs/implementation/334-r049-replication-recovery-evidence.md).

**REQ-F11FE604C3287FED478B-R195-01.** Health model MUST not infer topology/authority change from expired observation.

**TEST-F11FE604C3287FED478B-R195-01 (NotRun; verifies REQ-F11FE604C3287FED478B-R195-01).** PF0-02 expired observation -> Unknown, membership untouched.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/health.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): PLACE-FIX0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F11FE604C3287FED478B-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/health.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F11FE604C3287FED478B-R196-01 (NotRun; verifies REQ-F11FE604C3287FED478B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/health.contract.md membership and scope PLACE-FIX0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-F11FE604C3287FED478B-R234-01.** Explicit current incarnation/config and monotonic now through observation expiry, Unknown on stale, future or expired evidence; no eviction. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-F11FE604C3287FED478B-R234-01 (NotRun in design; verifies REQ-F11FE604C3287FED478B-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.
