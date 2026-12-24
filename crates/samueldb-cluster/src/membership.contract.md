---
document_id: "SDB-DOC-0074317F4C8844887228"
title: "Rust contract: crates/samueldb-cluster/src/membership.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/membership.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/membership.contract.md"
implementation_path: "crates/samueldb-cluster/src/membership.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0074317F4C8844887228-9E73E878F3","REQ-0074317F4C8844887228-53D0C7ED15","REQ-0074317F4C8844887228-R154-01","REQ-0074317F4C8844887228-R154-02","REQ-0074317F4C8844887228-R193-01","REQ-0074317F4C8844887228-R195-01","REQ-0074317F4C8844887228-R196-01","REQ-0074317F4C8844887228-R196-02"]
test_ids: ["TEST-0074317F4C8844887228-2B1D6194EB","TEST-0074317F4C8844887228-34388968DE","TEST-0074317F4C8844887228-D4C24235AF","TEST-0074317F4C8844887228-R154-01","TEST-0074317F4C8844887228-R154-02","TEST-0074317F4C8844887228-R193-01","TEST-0074317F4C8844887228-R195-01","TEST-0074317F4C8844887228-R196-01","TEST-0074317F4C8844887228-R196-02"]
referenced_requirement_ids: ["F29","F30","F32","P027"]
prior_document_sha256: "6f7a045b81a5eb72817c8c9cb1676ba8688337a3498e1adeb67d16a60a670f3a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "05d3b6bc559acc12bff1ca2f03cbd0d78f72177c883e56f22784fbe589e91b7e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0074317F4C8844887228-9E73E878F3","REQ-0074317F4C8844887228-53D0C7ED15"],"dependency":["TEST-0074317F4C8844887228-D4C24235AF"],"verification":["TEST-0074317F4C8844887228-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-0074317F4C8844887228-R154-01","test":"TEST-0074317F4C8844887228-R154-01","status":"NotRun"},{"requirement":"REQ-0074317F4C8844887228-R154-02","test":"TEST-0074317F4C8844887228-R154-02","status":"NotRun"},{"requirement":"REQ-0074317F4C8844887228-R193-01","test":"TEST-0074317F4C8844887228-R193-01","status":"NotRun"},{"requirement":"REQ-0074317F4C8844887228-R195-01","test":"TEST-0074317F4C8844887228-R195-01","status":"NotRun"},{"requirement":"REQ-0074317F4C8844887228-R196-01","test":"TEST-0074317F4C8844887228-R196-01","status":"NotRun"},{"requirement":"REQ-0074317F4C8844887228-R196-02","test":"TEST-0074317F4C8844887228-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact persisted configuration/transition certificate representation and consensus authority interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["JOINT-COUNT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/membership.rs

**Revision 045 P027:** [Candidate refinement](../../../docs/implementation/274-p027-multi-region-elections.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/membership.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Committed membership epoch, authorized candidate and verified catch-up proof → new joint or final configuration proposal.

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Accept one transition at a time, bind learner promotion to catch-up, and require old and new majorities throughout the joint phase.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientQuorum or ReconfigurationInProgress keeps committed configuration unchanged.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove either majority in a joint transition and verify final membership cannot advance even when the surviving side votes unanimously.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Reconfiguration identity and vote qualification (R078)

Bind membership change identity to expected configuration and ordered candidate set. Replay after uncertain joint publication resolves original transition, not append another; refuse a different overlapping plan until original disposition and eligibility are known.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input current committed configuration and qualified named transition evidence; output exact admitted next membership and epoch only after governing application. Freeze which configurations witness each proof, and do not reuse an ACK set for a different transition. Resources of a removed member remain tied to explicit fence/retention owners. Fixture a caught-up learner with valid log digest remains nonvoting until the required configuration decision.

## Paired interface R089 · T10

[Integration rule T10](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t10) · [Counterpart](../../../crates/samueldb-distributed/src/rebalance.contract.md).

T10 producer for samueldb-distributed/src/rebalance: provide exact committed authority predecessor and frozen enrollment cover for affected generations. Enumerate transactions still enrolled but not prepared before writer cut, not just participant-local Prepare logs. A stale network discovery cannot alter the committed enrollment fence. Fixture old-range Begin exists but B lacks prepare proof; ownership is not yet clear to move.

## Paired interface R093 · P02

[Integration rule P02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p02) · [Counterpart](../../../crates/samueldb-cluster/src/lib.contract.md).

P02 provider counterpart to cluster/src/lib: verify committed configuration and applicable transition proof, then attach exact epoch, member incarnation and qualified role to the result exposed by façade. Retain prior required fences until ownership transition resolves; discard private proposals on stale generation. Fixture valid committed learner-to-voter change becomes visible only after the governing decision and application proof; a delayed acknowledgement for preceding membership cannot promote the new incarnation.

## Implementation acceptance R094-ROOT-15

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-15. Use current configuration E and valid complete joint evidence; while residual old membership work remains enrolled but not prepared, pause at cutover. Exact predecessor membership still governs movement until terminal/apply closure. Substitute only prior configuration majority for joint proof: no route publish. Positive full proof and enrollment drain qualify one generation transition, with old evidence retained only as applicable to already authorized readers.

## End-to-end schedule R099-T05-1

[Implementation schedule T05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t05) · [Step 2](../../../crates/samueldb-distributed/src/rebalance.contract.md#end-to-end-schedule-r099-t05-2) · [Step 3](../../../crates/samueldb-distributed/src/shard.contract.md#end-to-end-schedule-r099-t05-3). Documentary acceptance only; not executed.

T05 · Step 1 of 3. Record committed predecessor topology E and authorized coordinator enrollment K using old target span, before a delayed participant prepare. Freeze enrolled cut under qualified decision authority; include K even though the old participant has no local Prepare yet. A discovery observation or copied follower data at E+1 is not committed drain proof.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T05 verify enrolled participant coordinates against the exact previously committed group/configuration. Reach the boundary before one enrolled participant has recorded local Prepare and show a drain scanner's silence is not closure. The independent committed map digest and write-admission witness must remain at predecessor until the coordinator and holds provide complete proof.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build from the consensus-owned committed roster and exact authenticated incarnation, not advertised endpoints. Freeze enrolled old participants using the transaction authority before proposing a new version, and return only committed membership to routing/placement. Incomplete authoritative membership or enrollment closure cannot publish routes or grant a vote.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An applicable committed successor with closed former enrollment may become the membership source. A reachable replacement or candidate config without committed closure and exact current authority cannot change voting or open new writes; old protections survive. Retry requires fresh original group evidence and no unresolved enrollment substituted by a process-health result.

## Master clause reconciliation R117 M19-003

[Pinned master clause M19-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L972-L972) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-003). Reviewed-partial; design only, runtime NotRun.

Derive effective roster only from committed scoped membership, never discovered reachability. Qualification of a successor must retain predecessor enrollment before old prepares are observed locally; otherwise complete closure is unproved. Delay any new-role handoff until current consensus-backed transition and required drain/fence evidence agree.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later committed membership release needs exact authenticated incarnation, committed change and enrolled old work closure evidence. Discovery/transport status or full copies cannot qualify new votes or writers. If the old closure proof is missing, preserve old-authority protection and refuse cutover until matching independent quorum/config and drain controls pass.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the allowed core/platform/protocol/security/resource/error seams and committed membership proof supplied through the existing boundary. Cluster cannot direct-import distributed or replication to decide a new epoch from transport state, which would invert construction. Discovery and stage membership are not authority; unverifiable old enrollment blocks cutover.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-CM10: Present a replacement node at the same network address as an existing member without the required incarnation/configuration transition. Its announcement cannot change membership or voting rights. Contrast with admitted authoritative transition and retain pre/post membership records, decision proof and owner checks; connectivity itself remains non-authoritative.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0074317F4C8844887228-9E73E878F3 | 14 | requirement_group |
| REQ-0074317F4C8844887228-53D0C7ED15 | 19 | requirement_group |
| TEST-0074317F4C8844887228-2B1D6194EB | 24 | evidence_group |
| TEST-0074317F4C8844887228-34388968DE | 63 | evidence_group |
| TEST-0074317F4C8844887228-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R086; L38: Input current committed configuration and qualified named transition evidence; output exact admitted next membership and epoch only after governing application. Freeze which configurations witness each proof, and do not reuse an ACK set for a different transition. Resources of a removed member remain tied to explicit fence/retention owners. Fixture a caught-up learner with valid log digest remains nonvoting until the required configuration decision. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Accept one transition at a time, bind learner promotion to catch-up, and require old and new majorities throughout the joint phase.; existing IDs REQ-0074317F4C8844887228-9E73E878F3, REQ-0074317F4C8844887228-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R127; L98: Use the allowed core/platform/protocol/security/resource/error seams and committed membership proof supplied through the existing boundary. Cluster cannot direct-import distributed or replication to decide a new epoch from transport state, which would invert construction. Discovery and stage membership are not authority; unverifiable old enrollment blocks cutover.; existing IDs TEST-0074317F4C8844887228-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R115; L80: An applicable committed successor with closed former enrollment may become the membership source. A reachable replacement or candidate config without committed closure and exact current authority cannot change voting or open new writes; old protections survive. Retry requires fresh original group evidence and no unresolved enrollment substituted by a process-health result. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R133; L104: R133-CM10: Present a replacement node at the same network address as an existing member without the required incarnation/configuration transition. Its announcement cannot change membership or voting rights. Contrast with admitted authoritative transition and retain pre/post membership records, decision proof and owner checks; connectivity itself remains non-authoritative.; existing IDs TEST-0074317F4C8844887228-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0074317F4C8844887228-9E73E878F3, REQ-0074317F4C8844887228-53D0C7ED15 and existing verification identifiers TEST-0074317F4C8844887228-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Committed epoch, authorized candidate and catch-up proof to joint/final membership proposal.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [node.contract.md](node.contract.md) · [topology.contract.md](topology.contract.md).

### Normative behaviour and paired acceptance

**REQ-0074317F4C8844887228-R154-01.** Joint transition MUST satisfy both applicable majorities, not just combined vote count.

**TEST-0074317F4C8844887228-R154-01 (NotRun; verifies REQ-0074317F4C8844887228-R154-01).** NotRun — Old {A,B,C} and new {B,C,D}; votes A,B only satisfy old, no final transition.

**REQ-0074317F4C8844887228-R154-02.** New configuration MUST bind verified catch-up and authorized epoch.

**TEST-0074317F4C8844887228-R154-02 (NotRun; verifies REQ-0074317F4C8844887228-R154-02).** NotRun — Candidate D caught up through 99 but required frontier 100; final proposal remains blocked.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

During joint transition retain immutable old and new voter sets and committed configuration identity. Deduplicate votes inside each set (same voter may legitimately count once in each); outside-set observers don't count. Distinguish staged proposal from committed joint and final state; loss of either required majority blocks transition.

Readiness: targeted design refinement only. Exact persisted configuration/transition certificate representation and consensus authority interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-0074317F4C8844887228-R193-01.** Joint eligibility MUST be based on two independent strict majorities of exact scoped authenticated membership sets, not a majority of their union.

**TEST-0074317F4C8844887228-R193-01 (NotRun; verifies REQ-0074317F4C8844887228-R193-01).** Old A,B,C; new C,D,E. Votes A,B,D yield union majority 3/5 but new 1/3: no joint advance. A,C,D satisfies old/new 2/3 only if all bound to current transition.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact persisted configuration/transition certificate representation and consensus authority interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate exact sorted old/new sets and vote evidence; two strict separate majority counts; outsider and stale generation never count; duplicate IDs invalid.

Scoped only to JOINT-COUNT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md).

**REQ-0074317F4C8844887228-R195-01.** Joint count MUST independently count eligible exact keys in each configured set and avoid union-majority substitution.

**TEST-0074317F4C8844887228-R195-01 (NotRun; verifies REQ-0074317F4C8844887228-R195-01).** JC-01–02: A,B,D union >=3 does not pass; A,C,D passes arithmetic only; stale C incarnation does not count.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/membership.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): JOINT-COUNT0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0074317F4C8844887228-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/membership.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0074317F4C8844887228-R196-01 (NotRun; verifies REQ-0074317F4C8844887228-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/membership.contract.md membership and scope JOINT-COUNT0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. joint-count0-reference -> tests/integration/frontier_and_membership.rs (relative ../../../tests/integration/frontier_and_membership.rs).

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [frontier_and_membership.contract.md](../../../tests/integration/frontier_and_membership.contract.md).

**REQ-0074317F4C8844887228-R196-02.** crates/samueldb-cluster/src/membership.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-0074317F4C8844887228-R196-02 (NotRun; verifies REQ-0074317F4C8844887228-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/frontier_and_membership.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-0074317F4C8844887228-R234-01.** Exact ordered unique old/new and evidence NodeKey sets, complete validation and separate current-group/epoch/term affirmative counts, strict majority comparison without multiplication overflow. Outsider and stale incarnation ignored. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-0074317F4C8844887228-R234-01 (NotRun in design; verifies REQ-0074317F4C8844887228-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.


## Revision 237 — Selected local implementation evidence

Attach existing registered frontier_and_membership.rs as private unit child, same exact joint-count0-reference ordinary graph. Independently compare complete topology and strict current voter counts; no takeover. Local actual selected tests and strict Clippy pass.
