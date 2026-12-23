---
document_id: "SDB-DOC-C6BEBC6F36C3A9133454"
title: "Rust contract: crates/samueldb-cluster/src/node.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/node.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/node.contract.md"
implementation_path: "crates/samueldb-cluster/src/node.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C6BEBC6F36C3A9133454-813FFB0E44","REQ-C6BEBC6F36C3A9133454-6D2BA34116","REQ-C6BEBC6F36C3A9133454-R154-01","REQ-C6BEBC6F36C3A9133454-R154-02","REQ-C6BEBC6F36C3A9133454-R193-01","REQ-C6BEBC6F36C3A9133454-R195-01","REQ-C6BEBC6F36C3A9133454-R196-01"]
test_ids: ["TEST-C6BEBC6F36C3A9133454-A2E94225D0","TEST-C6BEBC6F36C3A9133454-FEAEA5B23F","TEST-C6BEBC6F36C3A9133454-83E15902D6","TEST-C6BEBC6F36C3A9133454-R154-01","TEST-C6BEBC6F36C3A9133454-R154-02","TEST-C6BEBC6F36C3A9133454-R193-01","TEST-C6BEBC6F36C3A9133454-R195-01","TEST-C6BEBC6F36C3A9133454-R196-01"]
referenced_requirement_ids: ["F29","F30","F32"]
prior_document_sha256: "5c91ae9a2f0045c97167edb16065faaee30ae8a76d5954acd68129e86fd77bf6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e03508350b5903bdddac9c41dc702deb1ab6560cdcb49628986efd8fa114d7c9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C6BEBC6F36C3A9133454-813FFB0E44","REQ-C6BEBC6F36C3A9133454-6D2BA34116"],"dependency":["TEST-C6BEBC6F36C3A9133454-83E15902D6"],"verification":["TEST-C6BEBC6F36C3A9133454-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-C6BEBC6F36C3A9133454-R154-01","test":"TEST-C6BEBC6F36C3A9133454-R154-01","status":"NotRun"},{"requirement":"REQ-C6BEBC6F36C3A9133454-R154-02","test":"TEST-C6BEBC6F36C3A9133454-R154-02","status":"NotRun"},{"requirement":"REQ-C6BEBC6F36C3A9133454-R193-01","test":"TEST-C6BEBC6F36C3A9133454-R193-01","status":"NotRun"},{"requirement":"REQ-C6BEBC6F36C3A9133454-R195-01","test":"TEST-C6BEBC6F36C3A9133454-R195-01","status":"NotRun"},{"requirement":"REQ-C6BEBC6F36C3A9133454-R196-01","test":"TEST-C6BEBC6F36C3A9133454-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Durable node registration/incarnation generation and role authorization mechanism remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["JOINT-COUNT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/node.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/node.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated peer and registry descriptor → group-scoped node handle with verified incarnation and role.

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve group and trust scope, match incarnation and granted role, then return a handle that grants neither membership nor durable votes.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleIncarnation or ScopeDenied returns no usable handle or unrelated registry detail.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reconnect node N via an earlier incarnation after replacement and assert stale rejection without reactivating the former peer.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Reconfiguration identity and vote qualification (R078)

Bind observations after restart to new authenticated process generation without resetting durable group incarnation, term or vote. Same endpoint/address fails to rebind earlier matching or quorum responses.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindPeer takes verified channel identity, exact GroupID, expected incarnation and role membership proof. Match all of them before handing the peer reference to a membership or replication owner. A reused hostname and address with a different incarnation cannot inherit voting or repair evidence. Return a scoped reference only; close provisional connection resources on mismatch without mutating current membership.

## Paired interface R092 · R09

[Integration rule R09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r09) · [Counterpart](../../../crates/samueldb-cluster/src/discovery.contract.md).

R09 consumer of cluster/src/discovery: match inert observation to independent authorized membership and registered current incarnation before returning a scoped node reference. Evidence of current node identity does not grant role or voter authority without its separate proof. Wrong same-address replacement yields refusal and temporary lease release without topology mutation.

## Implementation acceptance R097-STORAGE-04

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NODE-ADDRESS-REUSE: restart a node at same endpoint and advertised logical ID with new incarnation; deliver delayed message from old incarnation after qualified registration. Drop old message and return old queue credit without granting or releasing the new connection. Qualified matching handshake and membership are required before role-bound work can proceed, even when old records on disk are accessible.

## End-to-end schedule R101-T05-1

[Implementation schedule T05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t05) · [Step 2](../../../crates/samueldb-cluster/src/rebalancing.contract.md#end-to-end-schedule-r101-t05-2) · [Step 3](../../../crates/samueldb-distributed/src/partition.contract.md#end-to-end-schedule-r101-t05-3). Documentary acceptance only; not executed.

T05 · Step 1 of 3. Authenticate eligible node B incarnation 2 for a qualified optional move; verify role without giving it a vote. Pause when the handle expires and replace B with incarnation 3 before stage continuation. The replacement does not inherit the check merely by sharing endpoint.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R101-T05 compare the authenticated scope for B incarnation 2 against incarnation 3 on the same endpoint. Capture actual scoped borrow acquisition and membership/vote changes from independent observations. Refusal of stale identity leaves all grant counts and durable membership unchanged; a valid node handle is not proof that it can vote or serve another group.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require the authenticated membership owner's stable node, exact incarnation and scoped group proof before borrowing a node handle. Pass only that scoped borrow to the authorized cluster consumer, retaining separate vote and serving qualification. An old incarnation at the same endpoint cannot acquire another grant, mutate membership, or be reinterpreted as the replacement.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A matching authenticated incarnation and exact group may receive a bounded handle, not a vote. A reused endpoint with new incarnation or other group refuses without exposing registry membership or reusing prior grants. Close only the candidate attempt's resources; reacquire with an independently matching current identity.

## Master clause reconciliation R117 M19-002

[Pinned master clause M19-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L971-L971) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-002). Reviewed-partial; design only, runtime NotRun.

Bind peer identity to current verified group and incarnation before creating a usable scoped reference. An endpoint that was reused or a peer from another group cannot inherit its previous or similarly named slot. Successful authentication establishes identity, not membership, authority to lead or a durable vote.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Gate the later group-scoped handle on exact authenticated current incarnation. A deliberately replaced node at the same endpoint must receive no trusted role, membership or durable vote authority. Keep that peer outside the activated route until the independent registry and committed role witness match; an empty error alone is inadequate evidence.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted protocol/security/core/platform/resource/error evidence to resolve scoped authenticated incarnations. Do not import replication or distributed orchestration to decide membership from a live endpoint; consume current committed evidence through the allowed owner boundary. Stale incarnation or group mismatch returns no trusted operational handle.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Use B incarnation 2 and an independently authenticated incarnation 3 on the same endpoint; advance the committed roster before an old scoped borrow attempts admission. Expected new borrow and vote counts for the old incarnation stay zero, and unrelated active leases are unaffected. Retain membership generation/identity witnesses and before/after scoped borrow ledger.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C6BEBC6F36C3A9133454-813FFB0E44 | 12 | requirement_group |
| REQ-C6BEBC6F36C3A9133454-6D2BA34116 | 17 | requirement_group |
| TEST-C6BEBC6F36C3A9133454-A2E94225D0 | 22 | evidence_group |
| TEST-C6BEBC6F36C3A9133454-FEAEA5B23F | 55 | evidence_group |
| TEST-C6BEBC6F36C3A9133454-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: BindPeer takes verified channel identity, exact GroupID, expected incarnation and role membership proof. Match all of them before handing the peer reference to a membership or replication owner. A reused hostname and address with a different incarnation cannot inherit voting or repair evidence. Return a scoped reference only; close provisional connection resources on mismatch without mutating current membership. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve group and trust scope, match incarnation and granted role, then return a handle that grants neither membership nor durable votes.; existing IDs REQ-C6BEBC6F36C3A9133454-813FFB0E44, REQ-C6BEBC6F36C3A9133454-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use permitted protocol/security/core/platform/resource/error evidence to resolve scoped authenticated incarnations. Do not import replication or distributed orchestration to decide membership from a live endpoint; consume current committed evidence through the allowed owner boundary. Stale incarnation or group mismatch returns no trusted operational handle.; existing IDs TEST-C6BEBC6F36C3A9133454-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A matching authenticated incarnation and exact group may receive a bounded handle, not a vote. A reused endpoint with new incarnation or other group refuses without exposing registry membership or reusing prior grants. Close only the candidate attempt's resources; reacquire with an independently matching current identity. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Use B incarnation 2 and an independently authenticated incarnation 3 on the same endpoint; advance the committed roster before an old scoped borrow attempts admission. Expected new borrow and vote counts for the old incarnation stay zero, and unrelated active leases are unaffected. Retain membership generation/identity witnesses and before/after scoped borrow ledger.; existing IDs TEST-C6BEBC6F36C3A9133454-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C6BEBC6F36C3A9133454-813FFB0E44, REQ-C6BEBC6F36C3A9133454-6D2BA34116 and existing verification identifiers TEST-C6BEBC6F36C3A9133454-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authenticated registry descriptor and peer incarnation to scoped node handle.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [discovery.contract.md](discovery.contract.md) · [membership.contract.md](membership.contract.md).

### Normative behaviour and paired acceptance

**REQ-C6BEBC6F36C3A9133454-R154-01.** Node handle MUST validate current incarnation and group binding.

**TEST-C6BEBC6F36C3A9133454-R154-01 (NotRun; verifies REQ-C6BEBC6F36C3A9133454-R154-01).** NotRun — N at incarnation 9/group G replaced by 10; replay authenticated old message and reject.

**REQ-C6BEBC6F36C3A9133454-R154-02.** Peer authentication MUST NOT elevate admitted observer to voter.

**TEST-C6BEBC6F36C3A9133454-R154-02 (NotRun; verifies REQ-C6BEBC6F36C3A9133454-R154-02).** NotRun — Approved read observer O authenticates and submits election vote; refused without role authority.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Node descriptor contains identity/incarnation, declared role/capabilities and transport evidence separate from local readiness. Replacing incarnation invalidates earlier node-bound handles, including same endpoint and same display ID. Never inherit old match or vote caches into replacement.

Readiness: targeted design refinement only. Durable node registration/incarnation generation and role authorization mechanism remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-C6BEBC6F36C3A9133454-R193-01.** A new incarnation MUST acquire current role evidence and fresh session binding before any node-bound authority use.

**TEST-C6BEBC6F36C3A9133454-R193-01 (NotRun; verifies REQ-C6BEBC6F36C3A9133454-R193-01).** Replace node X/3 with X/4 at same address; inject qualified-for-X/3 readiness receipt. X/4 remains unqualified until its own evidence; no cached vote or log match imported.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Durable node registration/incarnation generation and role authorization mechanism remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Define full fixture NodeKey identity and compare immutable incarnation, not display/address alias. Current group/epoch binding required in membership comparison.

Scoped only to JOINT-COUNT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md).

**REQ-C6BEBC6F36C3A9133454-R195-01.** Node fixture identity MUST remain distinct when endpoint reused across incarnations.

**TEST-C6BEBC6F36C3A9133454-R195-01 (NotRun; verifies REQ-C6BEBC6F36C3A9133454-R195-01).** JC-03 N/inc1 and N/inc2 same endpoint label classify Different, never same member.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/node.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): JOINT-COUNT0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C6BEBC6F36C3A9133454-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/node.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C6BEBC6F36C3A9133454-R196-01 (NotRun; verifies REQ-C6BEBC6F36C3A9133454-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/node.contract.md membership and scope JOINT-COUNT0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-C6BEBC6F36C3A9133454-R234-01.** Exact group/epoch/term and immutable node/incarnation plus opaque endpoint peer comparison; changed key same endpoint is replacement only. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-C6BEBC6F36C3A9133454-R234-01 (NotRun in design; verifies REQ-C6BEBC6F36C3A9133454-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.
