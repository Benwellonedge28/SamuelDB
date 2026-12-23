---
document_id: "SDB-DOC-3660960CB8A7E004E64A"
title: "Rust contract: crates/samueldb-model/src/graph/path.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/graph/path.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/graph/path.contract.md"
implementation_path: "crates/samueldb-model/src/graph/path.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3660960CB8A7E004E64A-813FFB0E44","REQ-3660960CB8A7E004E64A-6D2BA34116","REQ-3660960CB8A7E004E64A-R153-01","REQ-3660960CB8A7E004E64A-R153-02","REQ-3660960CB8A7E004E64A-R165-01","REQ-3660960CB8A7E004E64A-R193-01","REQ-3660960CB8A7E004E64A-R195-01","REQ-3660960CB8A7E004E64A-R196-01","REQ-3660960CB8A7E004E64A-R234-01"]
test_ids: ["TEST-3660960CB8A7E004E64A-A2E94225D0","TEST-3660960CB8A7E004E64A-FAA3E4B4D5","TEST-3660960CB8A7E004E64A-D7459C4D65","TEST-3660960CB8A7E004E64A-R153-01","TEST-3660960CB8A7E004E64A-R153-02","TEST-3660960CB8A7E004E64A-R165-01","TEST-3660960CB8A7E004E64A-R193-01","TEST-3660960CB8A7E004E64A-R195-01","TEST-3660960CB8A7E004E64A-R196-01","TEST-3660960CB8A7E004E64A-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "e6f70173de95c6f4f88479d0b8128f88304476c53f64d01ef22b5fa27bf1c792"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "259b1746f3f834b81b4cccc94a569946de8e276c789926465a7994d8134d0ac8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3660960CB8A7E004E64A-813FFB0E44","REQ-3660960CB8A7E004E64A-6D2BA34116"],"dependency":["TEST-3660960CB8A7E004E64A-D7459C4D65"],"verification":["TEST-3660960CB8A7E004E64A-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-3660960CB8A7E004E64A-R153-01","test":"TEST-3660960CB8A7E004E64A-R153-01","status":"NotRun"},{"requirement":"REQ-3660960CB8A7E004E64A-R153-02","test":"TEST-3660960CB8A7E004E64A-R153-02","status":"NotRun"},{"requirement":"REQ-3660960CB8A7E004E64A-R165-01","test":"TEST-3660960CB8A7E004E64A-R165-01","status":"NotRun"},{"requirement":"REQ-3660960CB8A7E004E64A-R193-01","test":"TEST-3660960CB8A7E004E64A-R193-01","status":"NotRun"},{"requirement":"REQ-3660960CB8A7E004E64A-R195-01","test":"TEST-3660960CB8A7E004E64A-R195-01","status":"NotRun"},{"requirement":"REQ-3660960CB8A7E004E64A-R196-01","test":"TEST-3660960CB8A7E004E64A-R196-01","status":"NotRun"},{"requirement":"REQ-3660960CB8A7E004E64A-R234-01","test":"TEST-3660960CB8A7E004E64A-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Graph path kind, topology evidence and visibility rules"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-GRAPH1-path-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/graph/path.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/graph/path.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned authorized graph view, ordered edge identities and route policy → validated graph route witness.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check edge incidence, direction and continuity within the pinned view and apply the declared simple-path or shortest-path obligations.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse inconsistent topology or missing coverage and never advertise a witness from an unauthorized scope.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** An edge ending at B cannot precede an edge beginning at C in one directed path when B and C differ.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact recursive graph reachability (R074)

A recursive reachability identity is not a path witness. Multiple routes and parallel edges can yield one reachable identity; do not synthesize a path, hop properties, path count or stable provenance route from it. Simple-path and one-hop bag profiles retain their existing multiplicity.

## Scoped graph, spatial incidence and temporal identity (R081)

Path means graph route, not a filesystem path; require ordered edge identities, adjacent endpoint continuity, pinned view and profile-specific path witness. In the qualified simple-path profile A→B→A is not a nonzero simple path; a distinct parallel A→B EdgeID does distinguish witnesses even though nodes match. An identity from recursive closure does not supply missing edge witnesses.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-027](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-027).

An admitted exact bounded simple path contains ordered vertex and edge identity sequences plus its pinned-cut evidence; test a diamond yielding two witnesses and an added return-to-seed edge that is inadmissible in a nonzero simple path. Scope/coverage refusal must not turn the witness set into a successful partial answer or qualify shortest paths.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateRouteWitness takes ordered endpoint/edge IDs, declared orientation, snapshot and profile. Verify nonempty route linkage hop-by-hop, resolve all required authorized endpoint versions and preserve route occurrence order; a bitmap of visited IDs or a reachability boolean is insufficient. Fixture A→B via one of two parallel edges can yield two different route witnesses, while the same endpoint list with a reversed edge fails.

## Paired interface R091 · G06

[Integration rule G06](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g06) · [Counterpart](../../../../crates/samueldb-model/src/graph/node.contract.md).

G06 ← crates/samueldb-model/src/graph/node.contract.md. VerifyPathChain(orderedEdgeEvidence,endpointWitnesses,routeProfile,cut) checks each hop joins exact prior/next endpoint under same scope, version and declared direction; reachability/shortest proof remains separate. Fixture A→B→C passes continuity for those identities, but B from a different cut or a reversed second hop invalidates chain rather than being repaired from labels.

## Implementation acceptance R095-MODEL-29

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

For qualified directed graph, A→B via EdgeID 9 and B→D via EdgeID 12 at one cut yields witness [9,12] with three ordered endpoint identities. Replacing second endpoint by B from another recorded snapshot or using reverse B←D invalidates route continuity; release private path buffer and never return reachability/shortest completion from that invalid chain.

## End-to-end schedule R101-N02-3

[Implementation schedule N02](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n02) · [Step 1](../../../../crates/samueldb-types/src/temporal_context.contract.md#end-to-end-schedule-r101-n02-1) · [Step 2](../../../../crates/samueldb-model/src/temporal_relationship.contract.md#end-to-end-schedule-r101-n02-2). Documentary acceptance only; not executed.

N02 role 3/3 · Only if separately qualified temporal path consumption is available, validate this single-hop directed witness under exact recorded cut R12 and interval including valid tick 7. Tick 8 is excluded; replacing endpoint by same logical ID at later recorded cut cannot patch the proof. Cancel after verifying left witness and release pending route and retained proof pins; no success as temporal reachability or shortest path without their own evidence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N02 independently intersect edge [2,11), left [4,9), right [5,10) and query [0,8) at recorded R12 to obtain [5,8). If temporal-path consumption is separately qualified, observed single-hop witness binds R12 endpoint versions and includes tick 7, not tick 8. Replace later-cut right endpoint or cancel after left proof; any retained success, fabricated gap or shortest designation without its own qualification blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take authorized same-cut ordered edge and endpoint/version evidence with exact route/profile from graph owners and the caller's scoped proof. Validate incidence, role/direction and policy-bound continuity before emitting immutable route witness. Missing eligible edge coverage prevents qualified reachability/shortest claims; the witness does not silently acquire recursive engine, historical topology or graph write authority.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A validated directed ordered chain proves the specified witness, not shortest path; wrong-direction edge, other-cut endpoint or absent frontier evidence cannot be relabeled no path. Refuse unsupported completeness/shortest claim without returning a partial chain and release private path work after owned resources close. Retry with qualified evidence at the proper cut or separately admitted route profile, not reversed edges or approximate reachability.

## Master clause reconciliation R119 M09-027

[Pinned master clause M09-027](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L391-L391) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-027). Reviewed-partial; design only, runtime NotRun.

Distinguish path witness from simple reachability and declared shortest guarantees. A witness contains ordered edge/endpoint identities at one qualified graph cut; equal endpoint sequence does not collapse two routes using distinct parallel edges. When only an existence path is admitted, do not claim no shorter route without complete qualified frontier evidence; resource-aborted traversal cannot assert absence or select a winner from partial candidate order.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit PATH1 multi-hop candidate: reliable route needs exact scoped directed/declared hop continuity and the named termination/ordering evidence, separate from SDL-G1 single-edge reads. Missing required endpoints or completion must refuse rather than issue a shorter witness or NoPath. Exit with exact approved-route comparator, repeated endpoint/denial and bound controls under [218 p034 exact multi hop paths](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model consumes scoped exact eligible edge/endpoint roles and immutable graph descriptors, with approved order/completeness proof from the caller. It verifies a logical witness, not graph engine scheduling or shortest proof from its own parallel authority. No model→query/graph runtime dependency; absent same-cut continuity or budgeted required frontier evidence refuses an exact path or no-path claim.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-PATH-DIRECTED: separately qualified PATH1 evidence for A→B edge E5 and B→D edge E7 yields ordered [E5,E7] at one pinned graph cut with exact endpoint versions. Independent witness checks orientation and continuity; replacing second edge by D→B or a same-label node from another cut refuses. Record immutable IDs/order and zero released route on failure, without inferring shortest proof beyond actually qualified witness.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-019 · GraphPathWitness](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-019)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | L93: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3660960CB8A7E004E64A-813FFB0E44 | 12 | requirement_group |
| REQ-3660960CB8A7E004E64A-6D2BA34116 | 17 | requirement_group |
| TEST-3660960CB8A7E004E64A-A2E94225D0 | 22 | evidence_group |
| TEST-3660960CB8A7E004E64A-FAA3E4B4D5 | 65 | evidence_group |
| TEST-3660960CB8A7E004E64A-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R087; L46: ValidateRouteWitness takes ordered endpoint/edge IDs, declared orientation, snapshot and profile. Verify nonempty route linkage hop-by-hop, resolve all required authorized endpoint versions and preserve route occurrence order; a bitmap of visited IDs or a reachability boolean is insufficient. Fixture A→B via one of two parallel edges can yield two different route witnesses, while the same endpoint list with a reversed edge fails. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check edge incidence, direction and continuity within the pinned view and apply the declared simple-path or shortest-path obligations.; existing IDs REQ-3660960CB8A7E004E64A-813FFB0E44, REQ-3660960CB8A7E004E64A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R129; L100: Model consumes scoped exact eligible edge/endpoint roles and immutable graph descriptors, with approved order/completeness proof from the caller. It verifies a logical witness, not graph engine scheduling or shortest proof from its own parallel authority. No model→query/graph runtime dependency; absent same-cut continuity or budgeted required frontier evidence refuses an exact path or no-path claim.; existing IDs TEST-3660960CB8A7E004E64A-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: A validated directed ordered chain proves the specified witness, not shortest path; wrong-direction edge, other-cut endpoint or absent frontier evidence cannot be relabeled no path. Refuse unsupported completeness/shortest claim without returning a partial chain and release private path work after owned resources close. Retry with qualified evidence at the proper cut or separately admitted route profile, not reversed edges or approximate reachability. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R133; L106: V133-PATH-DIRECTED: separately qualified PATH1 evidence for A→B edge E5 and B→D edge E7 yields ordered [E5,E7] at one pinned graph cut with exact endpoint versions. Independent witness checks orientation and continuity; replacing second edge by D→B or a same-label node from another cut refuses. Record immutable IDs/order and zero released route on failure, without inferring shortest proof beyond actually qualified witness.; existing IDs TEST-3660960CB8A7E004E64A-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3660960CB8A7E004E64A-813FFB0E44, REQ-3660960CB8A7E004E64A-6D2BA34116 and existing verification identifiers TEST-3660960CB8A7E004E64A-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Ordered graph edges and authorized graph cut → route witness. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [node.contract.md](node.contract.md).

### Normative behaviour and paired acceptance

**REQ-3660960CB8A7E004E64A-R153-01.** MUST validate continuity and direction across every hop

**TEST-3660960CB8A7E004E64A-R153-01 (NotRun; verifies REQ-3660960CB8A7E004E64A-R153-01).** e1 A→B,e2 C→D fail route; valid e3 B→D yields A→B→D under admitted PATH1. (NotRun).

**REQ-3660960CB8A7E004E64A-R153-02.** MUST apply declared route restrictions and refuse unavailable proof

**TEST-3660960CB8A7E004E64A-R153-02 (NotRun; verifies REQ-3660960CB8A7E004E64A-R153-02).** Simple path A→B→A revisits A; refuse simple route even when each edge valid, no inference of shortest path. (NotRun).

### Applicability and remaining decisions

Later PATH1, independent SDL-G1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish ordered graph edges and authorized graph cut under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [120-sdl-g1-property-graph-profile.md](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [122-sdl-g1-reference-execution-and-interop.md](../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [329-r049-schema-and-interchange-contract.md](../../../../docs/implementation/329-r049-schema-and-interchange-contract.md).

**REQ-3660960CB8A7E004E64A-R165-01.** Path MUST validate exact selected profile's path identity and deterministic tie witness rather than return by discovery order; if the selected profile does not define required ties, refuse that ordered result shape.

**TEST-3660960CB8A7E004E64A-R165-01 (NotRun; verifies REQ-3660960CB8A7E004E64A-R165-01).** NotRun: Two equal-length routes through distinct allowed nodes arrive in reversed provider iteration order; both either select the same profile winner or refuse missing tie semantics.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Validate consecutive edge incidence in declared orientation before claiming a path; a repeated node is permissible only under admitted walk semantics. Never reinterpret disconnected edges as a path via coordinate similarity. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-3660960CB8A7E004E64A-R193-01.** Validate consecutive edge incidence in declared orientation before claiming a path; a repeated node is permissible only under admitted walk semantics; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-3660960CB8A7E004E64A-R193-01 (NotRun; verifies REQ-3660960CB8A7E004E64A-R193-01).** Directed edges A→B and C→D refuse as a path; B→A only closes a walk when its explicit profile allows repetition.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Graph path kind, topology evidence and visibility rules.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate supplied explicit path sequence by checking each edge exists and source equals previous endpoint, reject repeated node beyond zero-hop case. Construct exact path identity sequence without reading any provider. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [node.contract.md](node.contract.md) · [edge.contract.md](edge.contract.md) · [traversal.contract.md](traversal.contract.md) · [mod.contract.md](mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-3660960CB8A7E004E64A-R195-01.** This graph/path role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-3660960CB8A7E004E64A-R195-01 (NotRun; verifies REQ-3660960CB8A7E004E64A-R195-01).** A,e1,B,e3,D qualifies; A,e1,B,e4,D fails incidence because e4 starts C. A,e6,A fails nonzero simple path. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/graph/path.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-GRAPH1-path-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3660960CB8A7E004E64A-R196-01.** Preserve exact approved role crates/samueldb-model/src/graph/path.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3660960CB8A7E004E64A-R196-01 (NotRun; verifies REQ-3660960CB8A7E004E64A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/graph/path.contract.md membership and scope MODEL-GRAPH1-path-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-3660960CB8A7E004E64A-R234-01.** Validate explicit exact edge sequence and incidence with charged path-local node membership; refuse repeated nodes, preserve exact node and edge sequence. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-3660960CB8A7E004E64A-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual A e1 B e3 D qualifies, incompatible edge incidence and self-cycle refuse. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
