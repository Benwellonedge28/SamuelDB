---
document_id: "SDB-DOC-B898856D04C6518A3128"
title: "Rust contract: crates/samueldb-model/src/spatial_topology.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/spatial_topology.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/spatial_topology.contract.md"
implementation_path: "crates/samueldb-model/src/spatial_topology.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B898856D04C6518A3128-9E73E878F3","REQ-B898856D04C6518A3128-53D0C7ED15","REQ-B898856D04C6518A3128-R153-01","REQ-B898856D04C6518A3128-R153-02","REQ-B898856D04C6518A3128-R193-01","REQ-B898856D04C6518A3128-R196-01","REQ-B898856D04C6518A3128-R197-01","REQ-B898856D04C6518A3128-R235-01"]
test_ids: ["TEST-B898856D04C6518A3128-2B1D6194EB","TEST-B898856D04C6518A3128-34388968DE","TEST-B898856D04C6518A3128-AB7845C4C1","TEST-B898856D04C6518A3128-R153-01","TEST-B898856D04C6518A3128-R153-02","TEST-B898856D04C6518A3128-R193-01","TEST-B898856D04C6518A3128-R196-01","TEST-B898856D04C6518A3128-R197-01","TEST-B898856D04C6518A3128-R235-01"]
referenced_requirement_ids: ["F78","P099"]
prior_document_sha256: "9dd7c943ad7075af9452966673ed006ac98d359ea0da6dff4c209b0a4f2085e2"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8ed143eef7a6a9bea81f1c1b002b31b49684230c9948fb34c958718fffd6728f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B898856D04C6518A3128-9E73E878F3","REQ-B898856D04C6518A3128-53D0C7ED15"],"dependency":["TEST-B898856D04C6518A3128-AB7845C4C1"],"verification":["TEST-B898856D04C6518A3128-AB7845C4C1"]}}
paired_requirement_tests: [{"requirement":"REQ-B898856D04C6518A3128-R153-01","test":"TEST-B898856D04C6518A3128-R153-01","status":"NotRun"},{"requirement":"REQ-B898856D04C6518A3128-R153-02","test":"TEST-B898856D04C6518A3128-R153-02","status":"NotRun"},{"requirement":"REQ-B898856D04C6518A3128-R193-01","test":"TEST-B898856D04C6518A3128-R193-01","status":"NotRun"},{"requirement":"REQ-B898856D04C6518A3128-R196-01","test":"TEST-B898856D04C6518A3128-R196-01","status":"NotRun"},{"requirement":"REQ-B898856D04C6518A3128-R197-01","test":"TEST-B898856D04C6518A3128-R197-01","status":"NotRun"},{"requirement":"REQ-B898856D04C6518A3128-R235-01","test":"TEST-B898856D04C6518A3128-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Topology authority overlap reconciliation and exact witness profile"}
r196_review: {"disposition":"Positive narrow typed synthetic scope candidate; no live authority","remaining_gate":"Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded."}
approved_design_scopes: ["MODEL-SP-NODE1-split-proposal-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/spatial_topology.rs

**Revision 017 ownership:** see [cross-crate authority decisions](../../../docs/implementation/83-cross-crate-authority-boundaries.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/spatial_topology.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F78](../../../docs/implementation/features/F78.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized topology edit, pinned affected edge/face records, registered CRS and budget → typed topology mutation proposal with dependency checks.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Call the shared spatial/topology geometry predicates; do not duplicate incidence or boundary logic. Bind all affected references under the same scope and snapshot. Submit atomic edits through normal model operations to transaction; never mutate index or published topology directly.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidShape, IncompatibleCRS or Unsupported rather than reinterpretation

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Invalid extent, shape product overflow or wrong space refuses allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped graph, spatial incidence and temporal identity (R081)

A shared-edge edit has a closed dependency set containing both incident face references as well as affected edge and vertex records. Stage recomputed rings and adjacency under the same exact planar descriptor, then submit all edits atomically; inability to authorize or verify an incident face prohibits partial split. Failure must not reveal the identity/count of policy-hidden incident faces.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-013).

Treat spatial descriptor, exact comparator and topology as scope-bound references. Candidate index extent overlap cannot itself prove a relationship, including closed boundary contact under different CRS or axis descriptors. Qualified exact topology edit cannot partly publish an edge when one of its incident face dependencies was not proved.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StageTopologySplit takes exact graph/CRS context, target edge generation, scoped incident face/edge dependencies and a qualified split location. Validate interior incidence and pin directed traversal of all affected faces, replace references coherently in one proposed update, and let the transaction authority compare dependency epochs before publication. Fixture splitting oriented A→C at interior B traverses A→B→C along that face and C→B→A along its reverse incidence; a stale adjacent face or denied dependency rejects the whole proposal.

## Paired interface R092 · N02

[Integration rule N02](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n02) · [Counterpart](../../../crates/samueldb-model/src/spatial/topology.contract.md).

N02 ← crates/samueldb-model/src/spatial/topology.contract.md. ProposeIncidentEdgeSplit consumes the verified orientation evidence and exact affected generations, preserving both traversals before owner transaction recheck. Fixture A→C split at B stages A→B→C in forward face and C→B→A in reverse face. A changed incident generation before commit prevents the whole edit; same endpoint bytes do not validate stale incidence.

## Implementation acceptance R097-MODEL-14

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

For separately qualified proper interior split of edge L=(−2,0)→R=(2,0) at M=(0,0), expected two directed edges preserve forward L→M→R and reverse R→M→L in affected incidence. Change adjacent face generation before authority publication or remove access: stale/denied refusal leaves original edge and both faces intact, discards staged adjacency and returns no partial topology success.

## End-to-end schedule R099-N07-3

[Implementation schedule N07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n07) · [Step 1](../../../crates/samueldb-model/src/spatial/coordinate.contract.md#end-to-end-schedule-r099-n07-1) · [Step 2](../../../crates/samueldb-model/src/spatial/geometry.contract.md#end-to-end-schedule-r099-n07-2). Documentary acceptance only; not executed.

N07 role 3/3 · Consume verified P and pinned edge/face dependencies to stage split of each affected directed segment under topology qualification; publish all incidence changes through owner transaction only. Adjacency generation changes after exact geometry proof: reject complete topology proposal with original both segments intact and private noding records dropped. Exact crossing alone cannot bypass authority.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N07 record verified exact crossing (2,1), old directed segment IDs and authority generations for all affected incidence. Independent rational segment parameters are 1/3 and 1/2. Inject competing adjacency revision after geometric proof but before transaction publication: observe original two segments and incident scope unchanged, no partial new edge, all private proposal scratch released. Geometry-only pass cannot qualify topology writes.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

A qualified split/merge needs immutable exact topology evidence, scoped affected edge/face references and current dependency generations. Stage coherent directed incidence changes, then pass original scoped proposal and expected versions to transaction authority for atomic check/publication. If optional topology profile, authority or complete affected-set proof is missing, refuse whole edit before any independent index or public topology change.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A validated complete split proposal with unchanged affected edge/face generations may proceed to ordinary owner commit; a stale adjacent face or denied dependency aborts prepublication proposal as a whole. No nodes/edges or index effects become visible independently; discard private adjacency. If owner outcome is uncertain resolve original operation, and if definitely stale rebuild against fresh qualified geometry and authorized versions, never old-face CAS bypass.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat exact noding/splitting as private proposal under ordinary scoped transaction, binding original edges, incident faces and their expected generations. Recheck all affected adjacency versions at decision; stale support proof cannot commit even when geometry has not changed. On refusal leave original incidence intact, and optional derived indexes follow committed topology evidence rather than acting as the mutation authority.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified planar topology/noding: exact geometry evidence must be combined with authorized affected-edge/face generations and scoped atomic owner update. Missing incident proof or stale generation leaves all original incidence intact; no split from SP1 intersection alone. Exit with exact directed incidence and concurrent/cancel authority controls under [43 geospatial topology and spatial joins](../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use scoped type/geometry/schema/catalog/core evidence for exact affected incidence and provide an atomic logical proposal to transaction owner via caller. Model must not acquire writer fence by direct storage/transaction/security dependency or update a topology index as truth. If neighbor visibility, versions or complete incidence are unavailable, no topology proposal may become visible or relabel predicate evidence as success.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-SPLIT-FENCE: under separately qualified topology split A=(0,0)→C=(8,4) at B=(6,3), independent directed-path oracle expects A→B→C and reverse C→B→A, one atomic owner decision. Change affected face generation after private staging; observe original edges/faces untouched and private proposal reclaimed. Geometric point incidence alone cannot qualify an owner mutation or partial incidence update.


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
| Dependencies | L69: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B898856D04C6518A3128-9E73E878F3 | 14 | requirement_group |
| REQ-B898856D04C6518A3128-53D0C7ED15 | 19 | requirement_group |
| TEST-B898856D04C6518A3128-2B1D6194EB | 24 | evidence_group |
| TEST-B898856D04C6518A3128-34388968DE | 63 | evidence_group |
| TEST-B898856D04C6518A3128-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R088; L44: StageTopologySplit takes exact graph/CRS context, target edge generation, scoped incident face/edge dependencies and a qualified split location. Validate interior incidence and pin directed traversal of all affected faces, replace references coherently in one proposed update, and let the transaction authority compare dependency epochs before publication. Fixture splitting oriented A→C at interior B traverses A→B→C along that face and C→B→A along its reverse incidence; a stale adjacent face or de […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Call the shared spatial/topology geometry predicates; do not duplicate incidence or boundary logic. Bind all affected references under the same scope and snapshot. Submit atomic edits through normal model operations to transaction; never mutate index or published topology directly.; existing IDs REQ-B898856D04C6518A3128-9E73E878F3, REQ-B898856D04C6518A3128-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R127; L98: Use scoped type/geometry/schema/catalog/core evidence for exact affected incidence and provide an atomic logical proposal to transaction owner via caller. Model must not acquire writer fence by direct storage/transaction/security dependency or update a topology index as truth. If neighbor visibility, versions or complete incidence are unavailable, no topology proposal may become visible or relabel predicate evidence as success.; existing IDs TEST-B898856D04C6518A3128-AB7845C4C1 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R116; L80: A validated complete split proposal with unchanged affected edge/face generations may proceed to ordinary owner commit; a stale adjacent face or denied dependency aborts prepublication proposal as a whole. No nodes/edges or index effects become visible independently; discard private adjacency. If owner outcome is uncertain resolve original operation, and if definitely stale rebuild against fresh qualified geometry and authorized versions, never old-face CAS bypass. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R132; L104: V132-SPLIT-FENCE: under separately qualified topology split A=(0,0)→C=(8,4) at B=(6,3), independent directed-path oracle expects A→B→C and reverse C→B→A, one atomic owner decision. Change affected face generation after private staging; observe original edges/faces untouched and private proposal reclaimed. Geometric point incidence alone cannot qualify an owner mutation or partial incidence update.; existing IDs TEST-B898856D04C6518A3128-AB7845C4C1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B898856D04C6518A3128-9E73E878F3, REQ-B898856D04C6518A3128-53D0C7ED15 and existing verification identifiers TEST-B898856D04C6518A3128-AB7845C4C1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized edit and affected edge/face versions → atomic logical topology proposal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [43-geospatial-topology-and-spatial-joins.md](../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [83-cross-crate-authority-boundaries.md](../../../docs/implementation/83-cross-crate-authority-boundaries.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [423-r092-paired-admission-and-retirement-review.md](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [topology.contract.md](spatial/topology.contract.md).

### Normative behaviour and paired acceptance

**REQ-B898856D04C6518A3128-R153-01.** MUST include complete affected record set and exact geometry witness

**TEST-B898856D04C6518A3128-R153-01 (NotRun; verifies REQ-B898856D04C6518A3128-R153-01).** Split shared boundary E with faces F1,F2; edit listing only F1 cannot stage complete topology change. (NotRun).

**REQ-B898856D04C6518A3128-R153-02.** MUST require revalidation of affected record versions at authority boundary

**TEST-B898856D04C6518A3128-R153-02 (NotRun; verifies REQ-B898856D04C6518A3128-R153-02).** Qualified edit expects E@v3,F1@v1,F2@v2; F2 changes before owner decision, original edit refuses/restarts only under new authorization. (NotRun).

### Applicability and remaining decisions

Later planar topology/noding. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish authorized edit and affected edge/face versions under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Any topology result must identify original geometry IDs/versions and qualified predicate edition. An index candidate or cross-space hit cannot become an authoritative relation by dropping descriptors. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [83-cross-crate-authority-boundaries.md](../../../docs/implementation/83-cross-crate-authority-boundaries.md) · [49-audit-work-packages.md](../../../docs/implementation/49-audit-work-packages.md) · [F78.md](../../../docs/implementation/features/F78.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

**REQ-B898856D04C6518A3128-R193-01.** Any topology result must identify original geometry IDs/versions and qualified predicate edition; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-B898856D04C6518A3128-R193-01 (NotRun; verifies REQ-B898856D04C6518A3128-R193-01).** Re-use witness after one geometry revision changes: incompatible even if old and new bounding boxes match.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Topology authority overlap reconciliation and exact witness profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Consume the spatial/topology exact witness and complete supplied oriented incident face fixture, assemble private coherent split proposal with two explicitly supplied nonalias fixture edge IDs; forward and reverse traversal preserve exact shared edge identities/orientation. Recheck closed faces and original dependency generations, no effect or ID issuance. Positive synthetic fully supplied immutable fixture validation or proposal only. Exact typed descriptor and checked resource grant, no actual authorization, provider, source read, transaction, digest authentication, simulator, actuator or public effect. Validate all required fixture input and preserve exact owner typed scalar/context and stable identities; immutable source, fallible bounded output/scratch charged through existing Core-mediated original Resource custody; refusal on malformed, incompatible, omitted required evidence or work failure. Actual source/build/runtime NotRun.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [238-p038-exact-planar-topology.md](../../../docs/implementation/238-p038-exact-planar-topology.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [topology.contract.md](spatial/topology.contract.md) · [43-geospatial-topology-and-spatial-joins.md](../../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

**REQ-B898856D04C6518A3128-R196-01.** The spatial_topology role MUST implement its exact positive fixture contract while excluding live authority.

**TEST-B898856D04C6518A3128-R196-01 (NotRun; verifies REQ-B898856D04C6518A3128-R196-01).** F1 forward replacement A→B→C, F2 reverse C→B→A; stale face or repeated original edge refuses all private proposal, original face records unchanged. Actual verification NotRun.

**Design handoff disposition:** Positive narrow typed synthetic scope candidate; no live authority.

**Remaining gate:** Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/spatial_topology.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-SP-NODE1-split-proposal-pure. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B898856D04C6518A3128-R197-01.** Preserve exact approved role crates/samueldb-model/src/spatial_topology.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B898856D04C6518A3128-R197-01 (NotRun; verifies REQ-B898856D04C6518A3128-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/spatial_topology.contract.md membership and scope MODEL-SP-NODE1-split-proposal-pure with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-B898856D04C6518A3128-R235-01.** Consume validated fixture witness, recheck original ledger/face basis; prepaid coherent oriented replacements and closed candidate faces, immutable originals. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-B898856D04C6518A3128-R235-01 (NotRun in documentary register; separate local evidence).** Actual forward/reverse replacement same new IDs and unchanged source. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
