---
document_id: "SDB-DOC-1FFFD8D7EEBE6C6BF402"
title: "Rust contract: crates/samueldb-model/src/graph/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/graph/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/graph/mod.contract.md"
implementation_path: "crates/samueldb-model/src/graph/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1FFFD8D7EEBE6C6BF402-813FFB0E44","REQ-1FFFD8D7EEBE6C6BF402-6D2BA34116","REQ-1FFFD8D7EEBE6C6BF402-R153-01","REQ-1FFFD8D7EEBE6C6BF402-R153-02","REQ-1FFFD8D7EEBE6C6BF402-R193-01","REQ-1FFFD8D7EEBE6C6BF402-R195-01","REQ-1FFFD8D7EEBE6C6BF402-R196-01","REQ-1FFFD8D7EEBE6C6BF402-R234-01"]
test_ids: ["TEST-1FFFD8D7EEBE6C6BF402-A2E94225D0","TEST-1FFFD8D7EEBE6C6BF402-9FC8F8A341","TEST-1FFFD8D7EEBE6C6BF402-462CB555EF","TEST-1FFFD8D7EEBE6C6BF402-R153-01","TEST-1FFFD8D7EEBE6C6BF402-R153-02","TEST-1FFFD8D7EEBE6C6BF402-R193-01","TEST-1FFFD8D7EEBE6C6BF402-R195-01","TEST-1FFFD8D7EEBE6C6BF402-R196-01","TEST-1FFFD8D7EEBE6C6BF402-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "f29bb06fdee5a65bb082b5fc41853eb6a14533f0641fb1479c21b3b5479353e3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bc80667aca48d10b0c1c3931ead68c40991f8cb5b55a06709a795038bef5424a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1FFFD8D7EEBE6C6BF402-813FFB0E44","REQ-1FFFD8D7EEBE6C6BF402-6D2BA34116"],"dependency":["TEST-1FFFD8D7EEBE6C6BF402-462CB555EF"],"verification":["TEST-1FFFD8D7EEBE6C6BF402-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-1FFFD8D7EEBE6C6BF402-R153-01","test":"TEST-1FFFD8D7EEBE6C6BF402-R153-01","status":"NotRun"},{"requirement":"REQ-1FFFD8D7EEBE6C6BF402-R153-02","test":"TEST-1FFFD8D7EEBE6C6BF402-R153-02","status":"NotRun"},{"requirement":"REQ-1FFFD8D7EEBE6C6BF402-R193-01","test":"TEST-1FFFD8D7EEBE6C6BF402-R193-01","status":"NotRun"},{"requirement":"REQ-1FFFD8D7EEBE6C6BF402-R195-01","test":"TEST-1FFFD8D7EEBE6C6BF402-R195-01","status":"NotRun"},{"requirement":"REQ-1FFFD8D7EEBE6C6BF402-R196-01","test":"TEST-1FFFD8D7EEBE6C6BF402-R196-01","status":"NotRun"},{"requirement":"REQ-1FFFD8D7EEBE6C6BF402-R234-01","test":"TEST-1FFFD8D7EEBE6C6BF402-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified graph feature graph and public export list"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-GRAPH1-path-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/graph/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/graph/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (edge, node, path, traversal), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Make edge bag, path witnesses and identity reachability distinct public output classes; converting any of them into another requires an explicit qualified operation. A pair of parallel authorized edges may give two edge matches and one reachable target, never an automatic two-node count or a provenance route derived solely from closure.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M09-071](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-071).

Graph adoption checks node and edge identities, roles and complete cover at the same qualified cut. Repeated restore of one self-loop and two parallel edges yields the same three edge IDs, not regenerated IDs. Missing endpoint chunk refuses before activation, never installing placeholders.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenGraphModelRead takes named graph profile and authorized logical graph identity, dispatches only admitted read plan kinds to scoped evidence owners. A one-edge binding cannot open a traversal/write provider or implicitly switch graph model. Fixture SDL-G1 can admit a single directed edge but rejects shortest path unless separately qualified; a graph alias is not a filesystem or network locator.

## Paired interface R092 · N12

[Integration rule N12](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n12) · [Counterpart](../../../../crates/samueldb-types/src/reference.contract.md).

N12 ← crates/samueldb-types/src/reference.contract.md. AdmitGraphLinkUse checks reference witness against actual graph/profile, scoped authorization and target snapshot before dispatching only the admitted read path. Fixture a directional SDL-G1 endpoint can be used in authorized single-edge matching; a foreign-role link or unauthorized target cannot become Missing or imply permission for graph mutation or recursive search.

## Implementation acceptance R097-MODEL-06

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

In authorized SDL-G1 admit a single directed alias-typed read that matches one legal self-loop once, with qualified current rights. Offer a syntactically similar request specifying two edges or implicit undirected traversal: refuse G1 profile before graph enumeration. Check exactly one row in positive oracle, no mutation in either branch, and release read-work reservations when done.

## End-to-end schedule R102-N03-3

[Implementation schedule N03](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n03) · [Step 1](../../../../crates/samueldb-model/src/model_id.contract.md#end-to-end-schedule-r102-n03-1) · [Step 2](../../../../crates/samueldb-model/src/lib.contract.md#end-to-end-schedule-r102-n03-2). Documentary acceptance only; not executed.

N03 role 3/3 · Under that bound route, one legal authorized directed self-loop with one stable EdgeID yields one projected match, not two incidences. A second MATCH or undirected alias is unsupported in SDL-G1, and cut change/scope denial before release withholds pending output. No graph mutation or shortest-path guarantee is inferred from successful single-edge scan.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-N03 log G/I/C, authorized one-edge profile and exact single-loop EdgeID, then verify one projected match by independent edge enumeration, not two incidences. A second MATCH or undirected alias must refuse before provider enumeration; scope changes before release discard pending response. Mutated graph, unsupported shortest claim or proof borrowed across graph cut blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build one explicit qualified graph façade at the declared profile boundary. Resolve exact graph identity and role before exporting an eligible one-edge read or separately qualified graph action to caller; topology, storage and query scheduling stay with owners. Unsupported additional traversal or mutation cannot piggyback on a valid SDL-G1 profile; absent scope/cut proof makes even a single-edge result unavailable.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Qualified SDL-G1 single-edge projection opens only the declared directed read; a second MATCH, mutation or unsupported traversal refuses before provider enumeration. Missing or denied graph binding is not a verified empty graph. Release admission/context on refusal; retry only an independently qualified route on the exact authorized graph, not a weaker traversal or relation fallback.

## Master clause reconciliation R119 M09-023

[Pinned master clause M09-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L387-L387) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-023). Reviewed-partial; design only, runtime NotRun.

The master names directed and undirected relationships without making both inherent to SDL-G1. Preserve one directed EdgeID and role order at the admitted one-edge boundary; do not fake an undirected interpretation by unioning outgoing and incoming edges, which would count a self-loop twice and change multiplicity. A separate undirected profile needs explicit identity/orientation and dedupe obligations before qualification.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later SDL-G1 directed one-edge read façade: admitted graph identity, scope and exact operation role are required before enumeration. Fail unsupported repeated/undirected/recursive forms or invalid scope without silently opening a broader graph provider. Exit after exact single-edge routing, same-cut role and negative provider-call controls under [120 sdl g1 property graph profile](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md); no shortest-path readiness.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Scoped graph façade may consume validated graph identity and field/operation descriptor through declared model dependencies. It hands logical directed read bindings to the eligible execution caller, not pulls language frontend, graph runtime/query or storage into import. No separately qualified graph role means no lookup/traversal, and a supported single-edge read cannot activate mutation or recursive execution.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-GRAPH-PROFILE: authorized SDL-G1 one-edge with A→B succeeds under a qualified provider, but a reversed/undirected syntax class under that profile must refuse before enumeration. Compare independently declared admitted grammar/operation class and callback trace; retain graph identity and scope proof, no route fallback into recursive graph or mutation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R126 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1FFFD8D7EEBE6C6BF402-813FFB0E44 | 12 | requirement_group |
| REQ-1FFFD8D7EEBE6C6BF402-6D2BA34116 | 17 | requirement_group |
| TEST-1FFFD8D7EEBE6C6BF402-A2E94225D0 | 22 | evidence_group |
| TEST-1FFFD8D7EEBE6C6BF402-9FC8F8A341 | 61 | evidence_group |
| TEST-1FFFD8D7EEBE6C6BF402-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: OpenGraphModelRead takes named graph profile and authorized logical graph identity, dispatches only admitted read plan kinds to scoped evidence owners. A one-edge binding cannot open a traversal/write provider or implicitly switch graph model. Fixture SDL-G1 can admit a single directed edge but rejects shortest path unless separately qualified; a graph alias is not a filesystem or network locator. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (edge, node, path, traversal), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-1FFFD8D7EEBE6C6BF402-813FFB0E44, REQ-1FFFD8D7EEBE6C6BF402-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Scoped graph façade may consume validated graph identity and field/operation descriptor through declared model dependencies. It hands logical directed read bindings to the eligible execution caller, not pulls language frontend, graph runtime/query or storage into import. No separately qualified graph role means no lookup/traversal, and a supported single-edge read cannot activate mutation or recursive execution.; existing IDs TEST-1FFFD8D7EEBE6C6BF402-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: Qualified SDL-G1 single-edge projection opens only the declared directed read; a second MATCH, mutation or unsupported traversal refuses before provider enumeration. Missing or denied graph binding is not a verified empty graph. Release admission/context on refusal; retry only an independently qualified route on the exact authorized graph, not a weaker traversal or relation fallback. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: V134-GRAPH-PROFILE: authorized SDL-G1 one-edge with A→B succeeds under a qualified provider, but a reversed/undirected syntax class under that profile must refuse before enumeration. Compare independently declared admitted grammar/operation class and callback trace; retain graph identity and scope proof, no route fallback into recursive graph or mutation.; existing IDs TEST-1FFFD8D7EEBE6C6BF402-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1FFFD8D7EEBE6C6BF402-813FFB0E44, REQ-1FFFD8D7EEBE6C6BF402-6D2BA34116 and existing verification identifiers TEST-1FFFD8D7EEBE6C6BF402-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped graph operation façade with separately qualified graph routes. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [120-sdl-g1-property-graph-profile.md](../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [model_id.contract.md](../model_id.contract.md).

### Normative behaviour and paired acceptance

**REQ-1FFFD8D7EEBE6C6BF402-R153-01.** MUST refuse unsupported operation rather than widening SDL-G1

**TEST-1FFFD8D7EEBE6C6BF402-R153-01 (NotRun; verifies REQ-1FFFD8D7EEBE6C6BF402-R153-01).** Qualified one-edge A→B request succeeds; recursive A→B→C refused before enumeration. (NotRun).

**REQ-1FFFD8D7EEBE6C6BF402-R153-02.** MUST keep graph identity and scope at routing boundary

**TEST-1FFFD8D7EEBE6C6BF402-R153-02 (NotRun; verifies REQ-1FFFD8D7EEBE6C6BF402-R153-02).** Graph G1 and G2 contain same node labels; G1-only authority cannot route G2 endpoint reads or mutations. (NotRun).

### Applicability and remaining decisions

Later SDL-G1 one-edge. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped graph operation façade with separately qualified graph routes under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose node, edge, path and traversal descriptors independently; traversal receives authorized graph views rather than opening providers. Do not activate graph query merely by exporting model types. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-1FFFD8D7EEBE6C6BF402-R193-01.** Expose node, edge, path and traversal descriptors independently; traversal receives authorized graph views rather than opening providers; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-1FFFD8D7EEBE6C6BF402-R193-01 (NotRun; verifies REQ-1FFFD8D7EEBE6C6BF402-R193-01).** Minimal graph model build exposes descriptors only, then attempt use of unavailable traversal provider; no read acquisition occurs.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified graph feature graph and public export list.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose only pure graph node/edge descriptors, path validation and bounded simple path helper under selected fixture scope; no graph provider/edge mutation/recursive query or undirected traversal. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [node.contract.md](node.contract.md) · [edge.contract.md](edge.contract.md) · [path.contract.md](path.contract.md) · [traversal.contract.md](traversal.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-1FFFD8D7EEBE6C6BF402-R195-01.** This graph/mod role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-1FFFD8D7EEBE6C6BF402-R195-01 (NotRun; verifies REQ-1FFFD8D7EEBE6C6BF402-R195-01).** Positive A→D directed helper yields canonical fixture paths, but attempt graph mutation/provider lookup is unavailable and opens no source. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/graph/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-GRAPH1-path-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1FFFD8D7EEBE6C6BF402-R196-01.** Preserve exact approved role crates/samueldb-model/src/graph/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1FFFD8D7EEBE6C6BF402-R196-01 (NotRun; verifies REQ-1FFFD8D7EEBE6C6BF402-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/graph/mod.contract.md membership and scope MODEL-GRAPH1-path-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-1FFFD8D7EEBE6C6BF402-R234-01.** Exact complete synthetic directed fixture scope; validate typed node and edge descriptors before path use, no graph provider or authorization. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-1FFFD8D7EEBE6C6BF402-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** External selected Model fixture diamond graph and directed zero-hop path; no provider dispatch. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.


## Revision 237 — shared exact fixture owner admission

Expose the already-existing immutable complete graph shape validator for selected Query graph fixtures, including empty input; no new validation semantics or graph execution authority.

The selected Query cell may call this same owner gate under original checked grant; refusal or absent fixture evidence is not a qualified result. Actual release qualification remains independent (NotRun).
