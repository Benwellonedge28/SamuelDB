---
document_id: "SDB-DOC-B8FDDEAA91408EA68F9D"
title: "Rust contract: crates/samueldb-model/src/graph/edge.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/graph/edge.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/graph/edge.contract.md"
implementation_path: "crates/samueldb-model/src/graph/edge.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B8FDDEAA91408EA68F9D-9E73E878F3","REQ-B8FDDEAA91408EA68F9D-53D0C7ED15","REQ-B8FDDEAA91408EA68F9D-R153-01","REQ-B8FDDEAA91408EA68F9D-R153-02","REQ-B8FDDEAA91408EA68F9D-R193-01","REQ-B8FDDEAA91408EA68F9D-R195-01","REQ-B8FDDEAA91408EA68F9D-R196-01","REQ-B8FDDEAA91408EA68F9D-R234-01"]
test_ids: ["TEST-B8FDDEAA91408EA68F9D-2B1D6194EB","TEST-B8FDDEAA91408EA68F9D-DD428E1A35","TEST-B8FDDEAA91408EA68F9D-22A07474D5","TEST-B8FDDEAA91408EA68F9D-R153-01","TEST-B8FDDEAA91408EA68F9D-R153-02","TEST-B8FDDEAA91408EA68F9D-R193-01","TEST-B8FDDEAA91408EA68F9D-R195-01","TEST-B8FDDEAA91408EA68F9D-R196-01","TEST-B8FDDEAA91408EA68F9D-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P035","P099"]
prior_document_sha256: "0cae1f31287062093b1111390d33ca9ae5780cd58477cb59db98b4e2503d5cfa"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "741ff60f94091d764240018677772591e5331e22a8031783e06743edf4952063"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B8FDDEAA91408EA68F9D-9E73E878F3","REQ-B8FDDEAA91408EA68F9D-53D0C7ED15"],"dependency":["TEST-B8FDDEAA91408EA68F9D-22A07474D5"],"verification":["TEST-B8FDDEAA91408EA68F9D-22A07474D5"]}}
paired_requirement_tests: [{"requirement":"REQ-B8FDDEAA91408EA68F9D-R153-01","test":"TEST-B8FDDEAA91408EA68F9D-R153-01","status":"NotRun"},{"requirement":"REQ-B8FDDEAA91408EA68F9D-R153-02","test":"TEST-B8FDDEAA91408EA68F9D-R153-02","status":"NotRun"},{"requirement":"REQ-B8FDDEAA91408EA68F9D-R193-01","test":"TEST-B8FDDEAA91408EA68F9D-R193-01","status":"NotRun"},{"requirement":"REQ-B8FDDEAA91408EA68F9D-R195-01","test":"TEST-B8FDDEAA91408EA68F9D-R195-01","status":"NotRun"},{"requirement":"REQ-B8FDDEAA91408EA68F9D-R196-01","test":"TEST-B8FDDEAA91408EA68F9D-R196-01","status":"NotRun"},{"requirement":"REQ-B8FDDEAA91408EA68F9D-R234-01","test":"TEST-B8FDDEAA91408EA68F9D-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Graph constraint enforcement in shared transaction authority"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-GRAPH1-path-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/graph/edge.rs

**Revision 042 P035:** [Candidate refinement](../../../../docs/implementation/219-p035-relationship-integrity.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/graph/edge.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped endpoint IDs, relation descriptor and edge payload → staged typed edge plus endpoint dependencies.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Require both endpoints and policy under one authorized snapshot and validate endpoint mutations at the shared commit boundary.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject hidden/missing endpoints or unqualified cascade without disclosing inaccessible endpoint identity.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Concurrent endpoint delete and edge creation cannot commit a dangling edge, including a crash between validation and publication.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped graph, spatial incidence and temporal identity (R081)

Carry stable EdgeID, ordered endpoint identities and kind independently of projected field equality. A→B and B→A are different directed relationships; two A→B edges with distinct IDs remain occurrences even when their properties match. Validate endpoint mutations in the shared commit decision, not by a preflight check detached from the version being committed; a stale staged edge may not escape concurrent scoped endpoint invalidation.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-022](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-022), [M15-006](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-006).

Bind the recorded-version edge to both qualified directed endpoint roles under the same authorized graph view before returning any one-hop match. A legal self-loop contributes one edge, two parallel edges contribute two, and a denied endpoint contributes neither a placeholder nor a count. In the first local property-graph profile no implicit undirected traversal.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M09-074](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-074).

Submit endpoint-version validation dependencies and typed provisional edge effect under the shared scoped cut. An endpoint replacement after staging a document update and edge insertion must be resolved at their common decision; neither partial publication nor postcommit graph repair can substitute for atomicity.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateDirectedEdge takes scoped stable EdgeID, source/target kinds and immutable endpoint references at one cut. Retain declared left-to-right role even for identical endpoint ID and require only the profile's endpoint proofs before yielding typed edge. Fixture a legal self-loop is one edge and same endpoints with two EdgeIDs remain two; reversing roles or cross-graph ID substitution refuses.

## Paired interface R089 · N12

[Integration rule N12](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n12) · [Counterpart](../../../../crates/samueldb-model/src/graph/traversal.contract.md).

N12 → crates/samueldb-model/src/graph/traversal.contract.md. QualifyDirectedTriple(scopedEdge,leftVersion,rightVersion,graphBinding) checks endpoint identities/roles, same authorized cut and explicit edge visibility; yields a candidate with immutable EdgeID, not coverage or permission to inspect hidden triples. Fixture legal self-loop yields one edge candidate and two parallel IDs remain distinct even with equal endpoints.

## Implementation acceptance R096-MODEL-06

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Within directed single-edge SDL-G1 fixture edges e01,e02 connect the same authorized vertices A→B, and e03 is one valid B→B self-loop. Exact traversal emits three rows (including equal projected copies where applicable), not two or four, in pinned EdgeID order. Reversed/foreign source endpoint cannot fill an expected edge; release staged triple buffer and no write or derived edge when proof fails.

## End-to-end schedule R098-N05-2

[Implementation schedule N05](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n05) · [Step 1](../../../../crates/samueldb-model/src/graph/node.contract.md#end-to-end-schedule-r098-n05-1) · [Step 3](../../../../crates/samueldb-model/src/graph/traversal.contract.md#end-to-end-schedule-r098-n05-3). Documentary acceptance only; not executed.

N05 role 2/3 · Given only complete same-cut endpoint witnesses, yield eligible directed edge witnesses e01,e02 from A→B and e03 B→B once. Preserve multiplicity by edge ID, not projection or endpoint names. Invalid reversed role or missing endpoint proof drops candidate triple and cannot be filled by a same-named currently visible node.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N05 list exact expected e01,e02 A→B and one e03 B→B under same graph scope; compare independently enumerated edge multiplicity/direction to candidates. Replace endpoint B with a same-name unauthorized or reversed endpoint and require no candidate triple or authority to bind a replacement. Collapsing parallel edges or doubling a self-loop blocks candidate qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume scoped logical graph and immutable descriptor, declared direction/kinds and verified endpoint identity/version evidence from the same cut. Check both endpoint roles before yielding logical typed edge witness or qualified mutation proposal, preserving stable EdgeID multiplicity. Missing endpoint evidence or cross-graph substitution blocks output before traversal/provider use; no unordered graph semantics inferred from same-name endpoints.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

One admitted self-loop remains one logical edge, whereas parallel EdgeIDs remain separate even with identical endpoints. Missing same-cut endpoint/direction proof refuses typed triple before projection, not multiplicity reduction or implicit reversal. Drop staged witness awaiting authorized endpoints; retry at the same lawful cut with complete proof or a fresh explicit read, never fill a missing endpoint from a later or different graph.

## Master clause reconciliation R118 M09-025

[Pinned master clause M09-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L389-L389) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-025). Reviewed-partial; design only, runtime NotRun.

Disambiguate graph endpoint constraint from query visibility: a qualified edge mutation must prove endpoint identities, allowed kinds/roles and applicable state-dependent constraint under the same transaction basis. Checking a read-visible earlier snapshot cannot guarantee existence at commit; if an endpoint changes before serialization, recheck or refuse the edge proposal without publishing dangling intermediate state. SDL-G1 directed read remains independently qualified, not edge mutation authority.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-G1 directed edge profile: stable EdgeID, exact declared endpoint roles and same-cut proofs gate typed projection. Unknown, denied or wrong-direction evidence is not an undirected shortcut, empty match proof or two copies of a self-loop. Exit with qualified direction, parallel identity and endpoint visibility controls under [120 sdl g1 property graph profile](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) and [121 sdl g1 identity and policy](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model may use shared type/schema/catalog/core/error evidence for scoped graph identity, direction/role and same-cut endpoints. Logical edge admission returns typed candidate/constraint evidence through caller; provider reads, topology edits and commit remain their own owners. Missing endpoint or profile basis refuses edge without query/storage/transaction back-edge or selecting a same-named endpoint.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-EDGE-MULTI: at one scoped graph cut, e10 and e12 are A→B and e11 is B→B, so independent permitted edge identity list is [e10,e11,e12]; equal projections do not merge parallel edges or double a loop. Denied/cross-cut endpoint cannot enter a typed triple. Preserve scoped direction/endpoint proof and separate coverage observation before claiming matching traversal.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-017 · DirectedEdgeValue](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-017)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L81: Failure decisions R114 | Review section |
| Serialization | L91: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R125 | Review section |
| Observability | L69: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B8FDDEAA91408EA68F9D-9E73E878F3 | 14 | requirement_group |
| REQ-B8FDDEAA91408EA68F9D-53D0C7ED15 | 19 | requirement_group |
| TEST-B8FDDEAA91408EA68F9D-2B1D6194EB | 24 | evidence_group |
| TEST-B8FDDEAA91408EA68F9D-DD428E1A35 | 69 | evidence_group |
| TEST-B8FDDEAA91408EA68F9D-22A07474D5 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L46–51, Implementation handoff R087; L50: ValidateDirectedEdge takes scoped stable EdgeID, source/target kinds and immutable endpoint references at one cut. Retain declared left-to-right role even for identical endpoint ID and require only the profile's endpoint proofs before yielding typed edge. Fixture a legal self-loop is one edge and same endpoints with two EdgeIDs remain two; reversing roles or cross-graph ID substitution refuses. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Require both endpoints and policy under one authorized snapshot and validate endpoint mutations at the shared commit boundary.; existing IDs REQ-B8FDDEAA91408EA68F9D-9E73E878F3, REQ-B8FDDEAA91408EA68F9D-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R128; L104: Model may use shared type/schema/catalog/core/error evidence for scoped graph identity, direction/role and same-cut endpoints. Logical edge admission returns typed candidate/constraint evidence through caller; provider reads, topology edits and commit remain their own owners. Missing endpoint or profile basis refuses edge without query/storage/transaction back-edge or selecting a same-named endpoint.; existing IDs TEST-B8FDDEAA91408EA68F9D-22A07474D5 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R114; L86: One admitted self-loop remains one logical edge, whereas parallel EdgeIDs remain separate even with identical endpoints. Missing same-cut endpoint/direction proof refuses typed triple before projection, not multiplicity reduction or implicit reversal. Drop staged witness awaiting authorized endpoints; retry at the same lawful cut with complete proof or a fresh explicit read, never fill a missing endpoint from a later or different graph. | Review applicability and completeness |
| Acceptance evidence | L106–111, Implementation evidence packet R134; L110: V134-EDGE-MULTI: at one scoped graph cut, e10 and e12 are A→B and e11 is B→B, so independent permitted edge identity list is [e10,e11,e12]; equal projections do not merge parallel edges or double a loop. Denied/cross-cut endpoint cannot enter a typed triple. Preserve scoped direction/endpoint proof and separate coverage observation before claiming matching traversal.; existing IDs TEST-B8FDDEAA91408EA68F9D-22A07474D5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B8FDDEAA91408EA68F9D-9E73E878F3, REQ-B8FDDEAA91408EA68F9D-53D0C7ED15 and existing verification identifiers TEST-B8FDDEAA91408EA68F9D-22A07474D5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Directed EdgeID, endpoint IDs and relation descriptor → logical edge/dependencies. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [120-sdl-g1-property-graph-profile.md](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [traversal.contract.md](traversal.contract.md).

### Normative behaviour and paired acceptance

**REQ-B8FDDEAA91408EA68F9D-R153-01.** MUST validate both endpoints at same authorized cut

**TEST-B8FDDEAA91408EA68F9D-R153-01 (NotRun; verifies REQ-B8FDDEAA91408EA68F9D-R153-01).** At c4 A exists and B only from c5; proposed A→B refuses without exposing B details. (NotRun).

**REQ-B8FDDEAA91408EA68F9D-R153-02.** MUST preserve direction and endpoint dependency at commit

**TEST-B8FDDEAA91408EA68F9D-R153-02 (NotRun; verifies REQ-B8FDDEAA91408EA68F9D-R153-02).** Stage edge e5 A→B, commit concurrent deletion of B; transaction owner must reject dangling edge, never rewrite as B→A. (NotRun).

### Applicability and remaining decisions

Later SDL-G1 read; writes separately qualified. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish directed edgeid, endpoint ids and relation descriptor under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Capture exact source/target identities, orientation and endpoint version dependencies when staging. Commit-side revalidation must reject a deleted/changed endpoint under same authority, not reassign by label. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [219-p035-relationship-integrity.md](../../../../docs/implementation/219-p035-relationship-integrity.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-B8FDDEAA91408EA68F9D-R193-01.** Capture exact source/target identities, orientation and endpoint version dependencies when staging; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-B8FDDEAA91408EA68F9D-R193-01 (NotRun; verifies REQ-B8FDDEAA91408EA68F9D-R193-01).** Stage A→B while B is deleted and recreated with a new ID; old edge cannot commit against the replacement.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Graph constraint enforcement in shared transaction authority.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Require exact single graph descriptor and scoped edge ID; validate directed endpoint identities, both existing nodes and declared kinds before adjacency use. Parallel edges stay distinct. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [node.contract.md](node.contract.md) · [path.contract.md](path.contract.md) · [traversal.contract.md](traversal.contract.md) · [mod.contract.md](mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-B8FDDEAA91408EA68F9D-R195-01.** This graph/edge role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-B8FDDEAA91408EA68F9D-R195-01 (NotRun; verifies REQ-B8FDDEAA91408EA68F9D-R195-01).** e3 and e5 both B→D remain two distinct edges; edge to unknown Z fails before traversal, reverse source/target not silently remapped. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/graph/edge.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-GRAPH1-path-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B8FDDEAA91408EA68F9D-R196-01.** Preserve exact approved role crates/samueldb-model/src/graph/edge.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B8FDDEAA91408EA68F9D-R196-01 (NotRun; verifies REQ-B8FDDEAA91408EA68F9D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/graph/edge.contract.md membership and scope MODEL-GRAPH1-path-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-B8FDDEAA91408EA68F9D-R234-01.** Exact graph scope and unique directed edge IDs, complete endpoint existence and kind validation; parallel edges remain distinct. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-B8FDDEAA91408EA68F9D-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Diamond with two parallel B→D edges retains both; dangling endpoint refuses. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
