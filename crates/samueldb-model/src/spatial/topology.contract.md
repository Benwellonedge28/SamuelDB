---
document_id: "SDB-DOC-BE5857AB4B07ABE5DC83"
title: "Rust contract: crates/samueldb-model/src/spatial/topology.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/spatial/topology.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/spatial/topology.contract.md"
implementation_path: "crates/samueldb-model/src/spatial/topology.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BE5857AB4B07ABE5DC83-C6867AC191","REQ-BE5857AB4B07ABE5DC83-7DB322AFFE","REQ-BE5857AB4B07ABE5DC83-R153-01","REQ-BE5857AB4B07ABE5DC83-R153-02","REQ-BE5857AB4B07ABE5DC83-R193-01","REQ-BE5857AB4B07ABE5DC83-R196-01","REQ-BE5857AB4B07ABE5DC83-R197-01","REQ-BE5857AB4B07ABE5DC83-R235-01"]
test_ids: ["TEST-BE5857AB4B07ABE5DC83-1190F25CA0","TEST-BE5857AB4B07ABE5DC83-E56B962EE5","TEST-BE5857AB4B07ABE5DC83-28E4535CA7","TEST-BE5857AB4B07ABE5DC83-R153-01","TEST-BE5857AB4B07ABE5DC83-R153-02","TEST-BE5857AB4B07ABE5DC83-R193-01","TEST-BE5857AB4B07ABE5DC83-R196-01","TEST-BE5857AB4B07ABE5DC83-R197-01","TEST-BE5857AB4B07ABE5DC83-R235-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","F78","P038"]
prior_document_sha256: "b624b03e7c1d052c01065932d7fa22d47a41e3bb85b9bdaf6717f740f1381e19"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7201753a99f1ec14096d52ab3bbf978711a174daacb14cdadf71a1b3c0c98a30"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BE5857AB4B07ABE5DC83-C6867AC191","REQ-BE5857AB4B07ABE5DC83-7DB322AFFE"],"dependency":["TEST-BE5857AB4B07ABE5DC83-28E4535CA7"],"verification":["TEST-BE5857AB4B07ABE5DC83-28E4535CA7"]}}
paired_requirement_tests: [{"requirement":"REQ-BE5857AB4B07ABE5DC83-R153-01","test":"TEST-BE5857AB4B07ABE5DC83-R153-01","status":"NotRun"},{"requirement":"REQ-BE5857AB4B07ABE5DC83-R153-02","test":"TEST-BE5857AB4B07ABE5DC83-R153-02","status":"NotRun"},{"requirement":"REQ-BE5857AB4B07ABE5DC83-R193-01","test":"TEST-BE5857AB4B07ABE5DC83-R193-01","status":"NotRun"},{"requirement":"REQ-BE5857AB4B07ABE5DC83-R196-01","test":"TEST-BE5857AB4B07ABE5DC83-R196-01","status":"NotRun"},{"requirement":"REQ-BE5857AB4B07ABE5DC83-R197-01","test":"TEST-BE5857AB4B07ABE5DC83-R197-01","status":"NotRun"},{"requirement":"REQ-BE5857AB4B07ABE5DC83-R235-01","test":"TEST-BE5857AB4B07ABE5DC83-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified topology predicates and same-space refinement evidence"}
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
approved_design_scopes: ["MODEL-SP-NODE1-split-proposal-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/spatial/topology.rs

**Revision 043 P038:** [Candidate refinement](../../../../docs/implementation/238-p038-exact-planar-topology.md). Existing authority remains controlling.

**Revision 017 ownership:** see [cross-crate authority decisions](../../../../docs/implementation/83-cross-crate-authority-boundaries.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/spatial/topology.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed geometry and registered CRS, boundary context and checked resource grant → pure exact incidence, adjacency and validity results.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Return geometry and boundary facts without catalog lookup, row mutation or index side effects. The topology mutation adapter supplies authorized scope and affected records; the query layer uses the same predicates to refine candidates. Reject unsupported CRS/predicate pairs.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported CRS/topology or an inaccessible counterpart refuses without disclosing its identity or partially rewriting adjacency.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Editing a shared authorized edge updates both faces and exact-refined query results together or publishes neither on interruption.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact planar predicates and noding (R078)

SP-NODE1 adjacency needs shared scoped endpoint NodeIDs; geometric crossings do not fabricate nodes. Reject un-noded interior crossings or overlapping segments unless an explicit qualified edit resolves them. Crossing 2×2 diagonals need a split and common node at (1,1).

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateTopologyEvidence takes exact qualified region identity and observed ordered boundary/adjacency evidence from one snapshot. Reject unsupported geometry degeneracies and unqualified topological claims before publishing a derived relation; ordinary SP1 AABB intersection does not establish broader topology. Fixture corner-only closed-box intersection may pass SP1 but gives no inferred shared segment adjacency.

## Paired interface R092 · N02

[Integration rule N02](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n02) · [Counterpart](../../../../crates/samueldb-model/src/spatial_topology.contract.md).

N02 → crates/samueldb-model/src/spatial_topology.contract.md. VerifySplitIncidence takes one qualified directed edge, its scoped incident faces, an exact split point and registered planar context. Check interior incidence and normalized context, then return orientation-specific adjacency evidence, not a mutation. Fixture A=(0,0), C=(4,0), B=(2,0) qualifies interior; B=C is not an interior split, and a same coordinate in an unrelated CRS does not qualify.

## Implementation acceptance R095-MODEL-19

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under separately qualified exact segment/noding evidence, segments (0,0)→(6,3) and (2,−1)→(2,3) meet at (2,1); build typed proposed incidence, not direct mutation. Replacing second segment by (2,2)→(2,3) is disjoint; missing affected edge/face scope cannot stand in for disjointness. A failed proposal releases candidate records with zero published topology edits.

## End-to-end schedule R101-N08-3

[Implementation schedule N08](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n08) · [Step 1](../../../../crates/samueldb-types/src/reference.contract.md#end-to-end-schedule-r101-n08-1) · [Step 2](../../../../crates/samueldb-model/src/spatial/mod.contract.md#end-to-end-schedule-r101-n08-2). Documentary acceptance only; not executed.

N08 role 3/3 · Under qualified topology validate exact midpoint incidence and all affected identities/generations, then propose coherent A→M→C (reverse incidence C→M→A) to owner authority. Fault at adjacency generation recheck: no published new edge/face references and private proposal discarded. Exact orientation result is only evidence, never final commit authority.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For separately qualified R101-N08 capture exact incidence and owner generations for original edge A=(0,0)→C=(4,2), verify independently M=(2,1) and expected forward/reverse traversals A→M→C / C→M→A. Race competing face generation before publication; observe both original incidence directions intact and no partial staged edges visible. Geometry midpoint alone cannot qualify a topology mutation or a scoped receipt.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Require same-cut authorized geometry and explicitly registered incidence semantics, exact scoped node/edge identities and checked dependent versions. Validate orientation/boundary relationships before deriving a qualified topology witness; only mutation proposal and dependencies travel to owner, not direct state. Geometry intersection alone or missing face coverage blocks topology claims without assuming adjacency or doing repair.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A proven endpoint/corner touch is a geometric observation, not necessarily qualified adjacency or shared segment incidence. Missing exact topology/face proof or unsupported degenerate shape blocks witness and staged relation; drop temporary candidates without changing existing topology. Retry against verified complete scoped generations and declared topology profile, not reclassifying the geometric boolean as connectivity.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Prove each directed incidence separately under the authorized same-CRS topology context. An exact geometric touch is insufficient to infer shared segment or face adjacency and a canonical point has no node identity authority. When an interior segment split is qualified, verify ordered replacement chain in each affected direction and complete incident set before yielding a topology proposal. Unavailable neighboring proof refuses rather than publishing only one face.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later F78 exact planar topology: explicit compatible CRS/geometry, directed incidence and complete affected-set generations gate topology witness or owner proposal. SP1 geometric touch is not proof of topology; stale/missing face authority refuses without approximate repair or edit. Exit with same-cut exact incidence/refinement and transaction interruption controls under [43 geospatial topology and spatial joins](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Model owns logical incidence/predicate evidence under registered types and same scoped catalog descriptor; graph/geometry checks consume injected owner observations, not direct model→index/storage/transaction edges. Hand authorized logical topology proposal to caller for authoritative CAS. Missing adjacent face generation, topology proof or permission refuses rather than patching only visible incidence or certifying a geometric touch as qualifying topology.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-PLANAR-INCIDENCE: in separately qualified exact segment topology, directed edges (0,0)→(8,4) and (6,0)→(6,5) meet at (6,3), with independent parameters 3/4 and 3/5. Record exact coordinate and owner topology eligibility; a second edge beginning at (6,4) proves disjoint, but absent incident history is unavailable proof, not disjoint. SP1-only scope does not admit noding or new topology.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R112 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L81: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R106 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L8: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BE5857AB4B07ABE5DC83-C6867AC191 | 16 | requirement_group |
| REQ-BE5857AB4B07ABE5DC83-7DB322AFFE | 21 | requirement_group |
| TEST-BE5857AB4B07ABE5DC83-1190F25CA0 | 26 | evidence_group |
| TEST-BE5857AB4B07ABE5DC83-E56B962EE5 | 59 | evidence_group |
| TEST-BE5857AB4B07ABE5DC83-28E4535CA7 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: ValidateTopologyEvidence takes exact qualified region identity and observed ordered boundary/adjacency evidence from one snapshot. Reject unsupported geometry degeneracies and unqualified topological claims before publishing a derived relation; ordinary SP1 AABB intersection does not establish broader topology. Fixture corner-only closed-box intersection may pass SP1 but gives no inferred shared segment adjacency. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Return geometry and boundary facts without catalog lookup, row mutation or index side effects. The topology mutation adapter supplies authorized scope and affected records; the query layer uses the same predicates to refine candidates. Reject unsupported CRS/predicate pairs.; existing IDs REQ-BE5857AB4B07ABE5DC83-C6867AC191, REQ-BE5857AB4B07ABE5DC83-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Model owns logical incidence/predicate evidence under registered types and same scoped catalog descriptor; graph/geometry checks consume injected owner observations, not direct model→index/storage/transaction edges. Hand authorized logical topology proposal to caller for authoritative CAS. Missing adjacent face generation, topology proof or permission refuses rather than patching only visible incidence or certifying a geometric touch as qualifying topology.; existing IDs TEST-BE5857AB4B07ABE5DC83-28E4535CA7 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: A proven endpoint/corner touch is a geometric observation, not necessarily qualified adjacency or shared segment incidence. Missing exact topology/face proof or unsupported degenerate shape blocks witness and staged relation; drop temporary candidates without changing existing topology. Retry against verified complete scoped generations and declared topology profile, not reclassifying the geometric boolean as connectivity. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R132; L100: V132-PLANAR-INCIDENCE: in separately qualified exact segment topology, directed edges (0,0)→(8,4) and (6,0)→(6,5) meet at (6,3), with independent parameters 3/4 and 3/5. Record exact coordinate and owner topology eligibility; a second edge beginning at (6,4) proves disjoint, but absent incident history is unavailable proof, not disjoint. SP1-only scope does not admit noding or new topology.; existing IDs TEST-BE5857AB4B07ABE5DC83-28E4535CA7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BE5857AB4B07ABE5DC83-C6867AC191, REQ-BE5857AB4B07ABE5DC83-7DB322AFFE and existing verification identifiers TEST-BE5857AB4B07ABE5DC83-28E4535CA7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact geometry/CRS and boundary context → pure incidence/adjacency witness. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [43-geospatial-topology-and-spatial-joins.md](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [238-p038-exact-planar-topology.md](../../../../docs/implementation/238-p038-exact-planar-topology.md) · [83-cross-crate-authority-boundaries.md](../../../../docs/implementation/83-cross-crate-authority-boundaries.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [spatial_topology.contract.md](../spatial_topology.contract.md).

### Normative behaviour and paired acceptance

**REQ-BE5857AB4B07ABE5DC83-R153-01.** MUST distinguish geometric contact from registered topology relationship

**TEST-BE5857AB4B07ABE5DC83-R153-01 (NotRun; verifies REQ-BE5857AB4B07ABE5DC83-R153-01).** Edges intersect at (1,1) but lack shared registered topology node; touch alone cannot assert network adjacency. (NotRun).

**REQ-BE5857AB4B07ABE5DC83-R153-02.** MUST verify exact orientation/context and reject invalid or unqualified predicates

**TEST-BE5857AB4B07ABE5DC83-R153-02 (NotRun; verifies REQ-BE5857AB4B07ABE5DC83-R153-02).** Directed edge A→B against B→A under mismatched CRS cannot create incidence witness by comparing identical coordinate bytes. (NotRun).

### Applicability and remaining decisions

Later F78 exact planar topology. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish exact geometry/crs and boundary context under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Preserve ordered incidence and exact same-space topology witness semantics; candidate bounding intersection alone is not authoritative topology. Validate using qualified geometry before producing witness. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [238-p038-exact-planar-topology.md](../../../../docs/implementation/238-p038-exact-planar-topology.md) · [83-cross-crate-authority-boundaries.md](../../../../docs/implementation/83-cross-crate-authority-boundaries.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md).

**REQ-BE5857AB4B07ABE5DC83-R193-01.** Preserve ordered incidence and exact same-space topology witness semantics; candidate bounding intersection alone is not authoritative topology; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-BE5857AB4B07ABE5DC83-R193-01 (NotRun; verifies REQ-BE5857AB4B07ABE5DC83-R193-01).** Two bounding rectangles overlap while unsupported shape refinement is absent; no verified topology fact emitted.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified topology predicates and same-space refinement evidence.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own pure exact split incidence and supplied face orientation validation for axis-aligned same-context Integer segment; produce only immutable logical witness, not mutation, catalog query or new identity. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [238-p038-exact-planar-topology.md](../../../../docs/implementation/238-p038-exact-planar-topology.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [spatial_topology.contract.md](../spatial_topology.contract.md) · [43-geospatial-topology-and-spatial-joins.md](../../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

**REQ-BE5857AB4B07ABE5DC83-R196-01.** The spatial/topology role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-BE5857AB4B07ABE5DC83-R196-01 (NotRun; verifies REQ-BE5857AB4B07ABE5DC83-R196-01).** A(0,0)→C(4,0), B(2,0) qualifies strict interior; endpoints, off-axis point and mismatched version reject. Forward/reverse supplied face occurrences distinct and validated. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/spatial/topology.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-SP-NODE1-split-proposal-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BE5857AB4B07ABE5DC83-R197-01.** Preserve exact approved role crates/samueldb-model/src/spatial/topology.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BE5857AB4B07ABE5DC83-R197-01 (NotRun; verifies REQ-BE5857AB4B07ABE5DC83-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/spatial/topology.contract.md membership and scope MODEL-SP-NODE1-split-proposal-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-BE5857AB4B07ABE5DC83-R235-01.** Exact same-context axis-aligned strict interior split, complete supplied closed face basis and unique shared-edge occurrence, fresh nonalias fixture IDs; inert witness. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-BE5857AB4B07ABE5DC83-R235-01 (NotRun in documentary register; separate local evidence).** Actual A0→C4 B2, endpoint/stale face refusal. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
