---
document_id: "SDB-DOC-1596115FF134B2593757"
title: "Rust contract: crates/samueldb-distributed/src/rebalance.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/rebalance.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/rebalance.contract.md"
implementation_path: "crates/samueldb-distributed/src/rebalance.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1596115FF134B2593757-9E73E878F3","REQ-1596115FF134B2593757-53D0C7ED15","REQ-1596115FF134B2593757-R154-01","REQ-1596115FF134B2593757-R154-02","REQ-1596115FF134B2593757-R193-01","REQ-1596115FF134B2593757-R195-01","REQ-1596115FF134B2593757-R196-01","REQ-1596115FF134B2593757-R196-02"]
test_ids: ["TEST-1596115FF134B2593757-2B1D6194EB","TEST-1596115FF134B2593757-25FC8B2EAD","TEST-1596115FF134B2593757-D7459C4D65","TEST-1596115FF134B2593757-R154-01","TEST-1596115FF134B2593757-R154-02","TEST-1596115FF134B2593757-R193-01","TEST-1596115FF134B2593757-R195-01","TEST-1596115FF134B2593757-R196-01","TEST-1596115FF134B2593757-R196-02"]
referenced_requirement_ids: ["F77","P028"]
prior_document_sha256: "25b73e548b1bf2e2576cf703a70fddcb33998848761878b7092f9a4721ffd691"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8a7f175c2850f0a2ab8de54b31d6e59e6e963b8bef279690448d601c18b4491e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1596115FF134B2593757-9E73E878F3","REQ-1596115FF134B2593757-53D0C7ED15"],"dependency":["TEST-1596115FF134B2593757-D7459C4D65"],"verification":["TEST-1596115FF134B2593757-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-1596115FF134B2593757-R154-01","test":"TEST-1596115FF134B2593757-R154-01","status":"NotRun"},{"requirement":"REQ-1596115FF134B2593757-R154-02","test":"TEST-1596115FF134B2593757-R154-02","status":"NotRun"},{"requirement":"REQ-1596115FF134B2593757-R193-01","test":"TEST-1596115FF134B2593757-R193-01","status":"NotRun"},{"requirement":"REQ-1596115FF134B2593757-R195-01","test":"TEST-1596115FF134B2593757-R195-01","status":"NotRun"},{"requirement":"REQ-1596115FF134B2593757-R196-01","test":"TEST-1596115FF134B2593757-R196-01","status":"NotRun"},{"requirement":"REQ-1596115FF134B2593757-R196-02","test":"TEST-1596115FF134B2593757-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact staged install/fence commit carrier and enrollment index proof remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["DIST-CUT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/rebalance.rs

**Revision 045 P028:** [Candidate refinement](../../../docs/implementation/275-p028-shard-split-merge.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/rebalance.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F77](../../../docs/implementation/features/F77.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Observed peer/topology and approved group/placement proposal → staged qualified change

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Exact stale reads across topology changes (R071)

Ownership replacement must publish historical serving assignments explicitly, separate from new live owner. A complete copied historical prefix does not confer authority. During split/failover old routes remain fenced even if a new map authorizes the same machine to serve the same cut on a new handle.

## Per-source shard copy convergence (R077)

Track a sorted convergence vector per source group/incarnation: exact base cut, terminal fence, contiguous applied-through and coverage proof. Never collapse unrelated source indices to scalar max or equality. Cutover consumes only complete per-source proofs for this plan and exact target bounds.

## Exact ownership through movement and replication (R081)

Bind the private copy to predecessor map, source scope and exact range, then prove contiguous replay through the required fence. If target is caught up at n but a newly admitted source write at n+1 is in the fenced interval, n alone is not cutover proof. Retain source authority until committed replacement; failed staging is not promotion.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact source/destination placement decision, expected generations, authority fence and frozen membership dependencies; output a private candidate then an independently verified cutover result. Compare exact coverage and source closure, validate current placement and zero unresolved ownership gaps, then activate only through designated generation compare. Lost result resolves exact move; never release old history just because destination bytes exist. Fixture unresolved old prepare blocks writable cutover even when all data files copied.

## Paired interface R089 · T10

[Integration rule T10](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t10) · [Counterpart](../../../crates/samueldb-cluster/src/membership.contract.md).

T10 consumer of samueldb-cluster/src/membership: require named committed membership, exact enrollment drain, terminal/apply closure where applicable and qualified predecessor compare before writable cutover. Private destination copy and successful checksum keep candidate staged only. If old Begin remains unresolved, block route publication even on empty visible intervals and keep source epoch authority intact.

## Implementation acceptance R097-STORAGE-09

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate MANIFEST-VS-PLACEMENT: complete verified target bytes, then move policy generation while source still owns at least one unresolved participant prepare. Refuse writable cutover before terminating either dependency, and keep prior source and target evidence held for resolution. Positive control clears prepare under authoritative proof, revalidates target eligibility and checks exact source generation before transition; no reauthorization from possession of target checksum alone.

## End-to-end schedule R099-T05-2

[Implementation schedule T05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t05) · [Step 1](../../../crates/samueldb-cluster/src/membership.contract.md#end-to-end-schedule-r099-t05-1) · [Step 3](../../../crates/samueldb-distributed/src/shard.contract.md#end-to-end-schedule-r099-t05-3). Documentary acceptance only; not executed.

T05 · Step 2 of 3. Prepare private exact destination coverage using source ownership and approved membership context. Pause before compare while K remains unresolved. Matching destination bytes and valid key intervals do not allow cutover or source deletion while old-generation dependency remains. Positive separately proved K terminal/application closure and generation match enables eligible committed cutover once; old scoped pins may still protect backing.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

R099-T05 distinguish an authenticated typed prefix copy from a signed closure of enrolled work. Inject the unenacted old Prepare enrollment before target readiness and read destination staged byte count and committed topology independently. A full copy is allowed to remain private, but showing a published new route or losing needed predecessor history blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Begin with an authenticated typed source-prefix transfer and approved target stage. Before requesting topology publication, obtain the predecessor owner's closure of enrolled old work as separate evidence and preserve required history. An unresolved enrolled Prepare leaves the copy private; matching bytes alone cannot justify new routing or retirement of predecessor evidence.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

When copy coverage, placement and prepared-work closure match the live fence, propose the authorized transition. A finished copy with enrolled old work or lost fence remains private and must not change authority or discard predecessor protection. Revalidate against current cut and authority; if commit identity is unresolved, check the original decision rather than launching another move.

## Master clause reconciliation R117 M19-013

[Pinned master clause M19-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L982-L982) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-013). Reviewed-partial; design only, runtime NotRun.

Before adopting a candidate range move, require authenticated destination coverage, exact current placement and complete enrolled old work resolution. A byte-identical staged copy without drain/fence is still private. Refuse stale movement or destroyed custody while keeping the old committed route and its necessary protections.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Only later admitted coordinated partition movement needs this gate. Simulate complete catch-up with an enrolled old prepared transaction and prove routing does not move until exact current drain/fence proof. Stage copying or a superficially idle host is not closure. Keep any old authority and holds until proof binds to the same original group.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use existing cluster, replication and transaction interfaces to check destination coverage, current policy and enrolled predecessor closure. No direct backup/storage-native/WAL edge can substitute byte copy for authorization or rewrite who owns the range. Keep old authority and its holds while the qualified map transition is not confirmed.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DF08: Copy a source cut and pause after destination verification but before authorized generation cutover. A synthetic write remains scoped to the currently admitted owner; a copy success alone cannot serve client state. Then present a valid transfer fence and independently inspect authority on both endpoints, preserving pin custody until the owning protocol releases it.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L93: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1596115FF134B2593757-9E73E878F3 | 14 | requirement_group |
| REQ-1596115FF134B2593757-53D0C7ED15 | 19 | requirement_group |
| TEST-1596115FF134B2593757-2B1D6194EB | 24 | evidence_group |
| TEST-1596115FF134B2593757-25FC8B2EAD | 65 | evidence_group |
| TEST-1596115FF134B2593757-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input exact source/destination placement decision, expected generations, authority fence and frozen membership dependencies; output a private candidate then an independently verified cutover result. Compare exact coverage and source closure, validate current placement and zero unresolved ownership gaps, then activate only through designated generation compare. Lost result resolves exact move; never release old history just because destination bytes exist. Fixture unresolved old prepare blocks wr […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Authenticate and stage snapshot/log, keep old authority until verified frontier/fence and committed new epoch; existing IDs REQ-1596115FF134B2593757-9E73E878F3, REQ-1596115FF134B2593757-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Use existing cluster, replication and transaction interfaces to check destination coverage, current policy and enrolled predecessor closure. No direct backup/storage-native/WAL edge can substitute byte copy for authorization or rewrite who owns the range. Keep old authority and its holds while the qualified map transition is not confirmed.; existing IDs TEST-1596115FF134B2593757-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: When copy coverage, placement and prepared-work closure match the live fence, propose the authorized transition. A finished copy with enrolled old work or lost fence remains private and must not change authority or discard predecessor protection. Revalidate against current cut and authority; if commit identity is unresolved, check the original decision rather than launching another move. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: R133-DF08: Copy a source cut and pause after destination verification but before authorized generation cutover. A synthetic write remains scoped to the currently admitted owner; a copy success alone cannot serve client state. Then present a valid transfer fence and independently inspect authority on both endpoints, preserving pin custody until the owning protocol releases it.; existing IDs TEST-1596115FF134B2593757-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1596115FF134B2593757-9E73E878F3, REQ-1596115FF134B2593757-53D0C7ED15 and existing verification identifiers TEST-1596115FF134B2593757-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified topology and placement proposals to staged distributed migration.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [partition.contract.md](partition.contract.md) · [routing.contract.md](routing.contract.md).

### Normative behaviour and paired acceptance

**REQ-1596115FF134B2593757-R154-01.** Rebalance MUST preserve source authority until exact fence and target coverage are qualified.

**TEST-1596115FF134B2593757-R154-01 (NotRun; verifies REQ-1596115FF134B2593757-R154-01).** NotRun — Target copied data through 80 while source last required apply is 81; no route activation.

**REQ-1596115FF134B2593757-R154-02.** Rebalance MUST NOT promote candidate target after uncertain map publication.

**TEST-1596115FF134B2593757-R154-02 (NotRun; verifies REQ-1596115FF134B2593757-R154-02).** NotRun — Lose map-change response after staging; retain both protections pending original resolution.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Movement follows immutable plan/source cut→staged target→verified deltas→authoritative enrollment drain→source fence F and target through F→new committed routing epoch→qualified source retirement. Once any stage outcome unknown, do not leap to next by reading latest topology alone. Retain old source until references gone under authority.

Readiness: targeted design refinement only. Exact staged install/fence commit carrier and enrollment index proof remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-1596115FF134B2593757-R193-01.** Rebalance MUST block routing publication when any old-generation enrollment or source fence result remains unresolved.

**TEST-1596115FF134B2593757-R193-01 (NotRun; verifies REQ-1596115FF134B2593757-R193-01).** Stage target through 53, fence source nominally 53 but one durable Begin not yet prepared remains unresolved. No route publication even with matching target frontier.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact staged install/fence commit carrier and enrollment index proof remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Pure split/merge geometry and phase progression by exact plan/gen, source-specific final frontier evidence, drain/fence and committed-map markers; after publish reversal separate.

Scoped only to DIST-CUT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [42-elastic-sharding-and-distributed-query.md](../../../docs/implementation/42-elastic-sharding-and-distributed-query.md).

**REQ-1596115FF134B2593757-R195-01.** Move model MUST not replace missing source convergence with larger frontier of another source.

**TEST-1596115FF134B2593757-R195-01 (NotRun; verifies REQ-1596115FF134B2593757-R195-01).** DC0-02 B59 while required60 blocks; post-publication cancel no reversal.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/rebalance.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DIST-CUT0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1596115FF134B2593757-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/rebalance.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1596115FF134B2593757-R196-01 (NotRun; verifies REQ-1596115FF134B2593757-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/rebalance.contract.md membership and scope DIST-CUT0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. dist-cut0-reference -> tests/integration/distributed_faults.rs (relative ../../../tests/integration/distributed_faults.rs).

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [distributed_faults.contract.md](../../../tests/integration/distributed_faults.contract.md).

**REQ-1596115FF134B2593757-R196-02.** crates/samueldb-distributed/src/rebalance.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-1596115FF134B2593757-R196-02 (NotRun; verifies REQ-1596115FF134B2593757-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/distributed_faults.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-1596115FF134B2593757-R235-01.** Strict interior split, exact same-object adjacent merge, per-source frontier complete independent drain/fence/placement and committed map marker progression; original unknown held and published cannot reverse. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-1596115FF134B2593757-R235-01 (NotRun in design; verifies REQ-1596115FF134B2593757-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
