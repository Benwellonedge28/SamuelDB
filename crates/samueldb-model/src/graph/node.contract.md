---
document_id: "SDB-DOC-1B7DDFE7DC8AD6ADFA39"
title: "Rust contract: crates/samueldb-model/src/graph/node.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/graph/node.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/graph/node.contract.md"
implementation_path: "crates/samueldb-model/src/graph/node.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1B7DDFE7DC8AD6ADFA39-813FFB0E44","REQ-1B7DDFE7DC8AD6ADFA39-6D2BA34116","REQ-1B7DDFE7DC8AD6ADFA39-R153-01","REQ-1B7DDFE7DC8AD6ADFA39-R153-02","REQ-1B7DDFE7DC8AD6ADFA39-R193-01","REQ-1B7DDFE7DC8AD6ADFA39-R195-01","REQ-1B7DDFE7DC8AD6ADFA39-R196-01","REQ-1B7DDFE7DC8AD6ADFA39-R234-01"]
test_ids: ["TEST-1B7DDFE7DC8AD6ADFA39-A2E94225D0","TEST-1B7DDFE7DC8AD6ADFA39-1559B87472","TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF","TEST-1B7DDFE7DC8AD6ADFA39-R153-01","TEST-1B7DDFE7DC8AD6ADFA39-R153-02","TEST-1B7DDFE7DC8AD6ADFA39-R193-01","TEST-1B7DDFE7DC8AD6ADFA39-R195-01","TEST-1B7DDFE7DC8AD6ADFA39-R196-01","TEST-1B7DDFE7DC8AD6ADFA39-R234-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "4b658c668398e018ada7e330f265c9a42f787949d2e501cf398420d35848951c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "986566abb0216dcdf3dd239c244d0a09a19b532dc438c9bdbd3639ff850a0a24"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1B7DDFE7DC8AD6ADFA39-813FFB0E44","REQ-1B7DDFE7DC8AD6ADFA39-6D2BA34116"],"dependency":["TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF"],"verification":["TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-1B7DDFE7DC8AD6ADFA39-R153-01","test":"TEST-1B7DDFE7DC8AD6ADFA39-R153-01","status":"NotRun"},{"requirement":"REQ-1B7DDFE7DC8AD6ADFA39-R153-02","test":"TEST-1B7DDFE7DC8AD6ADFA39-R153-02","status":"NotRun"},{"requirement":"REQ-1B7DDFE7DC8AD6ADFA39-R193-01","test":"TEST-1B7DDFE7DC8AD6ADFA39-R193-01","status":"NotRun"},{"requirement":"REQ-1B7DDFE7DC8AD6ADFA39-R195-01","test":"TEST-1B7DDFE7DC8AD6ADFA39-R195-01","status":"NotRun"},{"requirement":"REQ-1B7DDFE7DC8AD6ADFA39-R196-01","test":"TEST-1B7DDFE7DC8AD6ADFA39-R196-01","status":"NotRun"},{"requirement":"REQ-1B7DDFE7DC8AD6ADFA39-R234-01","test":"TEST-1B7DDFE7DC8AD6ADFA39-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Graph node descriptor/catalog and authorized mutation profile"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-GRAPH1-path-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/graph/node.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/graph/node.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped logical node identity, typed fields and pinned cut → authorized immutable graph node version.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate the descriptor and preserve the node ID over allowed property updates; relationship integrity is enforced under shared transaction authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Treat missing protected facts with the applicable nondisclosure rule; fail integrity when a required version is absent from a verified authoritative extent.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Nodes with identical properties retain different IDs; hiding one never redirects its incident edges to the other.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped graph, spatial incidence and temporal identity (R081)

This module owns logical scoped graph node identity and exact visible node versions, not snapshot/log transfer or promotion authority. Two nodes with equal properties are different identities; replacing a property changes version evidence without silently retargeting edges. A physically absent required endpoint is an integrity issue distinct from a node deliberately excluded by policy, but neither can become a synthetic visible node.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-021](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-021), [M09-024](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-024).

Use a stable scoped NodeID and versioned property map. Rebinding a property to a replacement field ID must not reinterpret earlier graph versions; distinguish undeclared, declared-but-missing and present Null for the qualified graph predicate. Two visible nodes with equal fields remain separately traversable.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindEndpointNode takes visible graph/snapshot, scoped node identity and role/kind descriptor; verify exact identity and endpoint scope, then project only authorized named properties with their declared presence state. Fixture same node ID bytes in a different graph cannot satisfy an edge endpoint, and a hidden property cannot be reported as an authorized missing value.

## Paired interface R091 · G06

[Integration rule G06](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g06) · [Counterpart](../../../../crates/samueldb-model/src/graph/path.contract.md).

G06 → crates/samueldb-model/src/graph/path.contract.md. ResolveRouteEndpoint(graphBinding,nodeID,requestedKind,cut) returns identity/visibility witness under one authorized graph cut before path uses it. Keep raw name/projection independent from identity. Fixture a same-byte node from another graph or wrong kind cannot complete the route even if all projected properties are equal.

## Implementation acceptance R096-MODEL-05

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

For qualified authorized graph projection, optional field note has explicit Null on node n1 and is absent on n2. Projection keeps both states distinct and does not use payload equality for identity. A third node with same raw ID in another graph cannot satisfy this endpoint binding; assert no cross-graph property read and no retained endpoint pin on refusal.

## End-to-end schedule R098-N05-1

[Implementation schedule N05](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n05) · [Step 2](../../../../crates/samueldb-model/src/graph/edge.contract.md#end-to-end-schedule-r098-n05-2) · [Step 3](../../../../crates/samueldb-model/src/graph/traversal.contract.md#end-to-end-schedule-r098-n05-3). Documentary acceptance only; not executed.

N05 role 1/3 · Pin authorized node witnesses A and B in graph G at cut 12. A and B may display the same name but immutable IDs differ; authorized absence of a property is distinct from denied visibility. Attempt to replace B with same raw ID in another graph/cut before edge binding and withhold endpoint evidence without cross-scope probing.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N05 retain observed scoped witnesses for A and B in graph G/cut12, with distinct immutable node identities despite equal display label. Supply B's raw identifier under another graph or cut; independent membership oracle expects no witness. Capture no cross-graph property fetch and no issued endpoint reference on refusal; identical projection bytes cannot qualify endpoint substitution.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require pinned graph scope, stable node identity, version/kind and authorized property footprint before constructing endpoint evidence. Resolve active node and projection at that same cut; return typed property states without conferring edge authority. Missing version, unauthorized existence or wrong graph blocks endpoint handoff, not a verified empty state or a fallback to another node with same display label.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An authorized absent property on a valid endpoint may yield Missing per graph profile; hidden endpoint/property, wrong graph or expired version cannot be relabeled known missing. Reject before cross-scope lookup and discard pending endpoint projection. Retry only with current authorized bindings and pinned qualified view; no association by display name, raw identity from another graph or later endpoint version fallback.

## Master clause reconciliation R120 M09-021

[Pinned master clause M09-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L385-L385) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-021). Reviewed-partial; design only, runtime NotRun.

Bind a node's stable scoped identity and kind at a pinned graph cut before projecting properties; presentation labels or equal property sets cannot establish node equality or endpoint continuity. If a node was deleted then replaced with same display name, old endpoint evidence does not authorize rewiring to replacement. Under permitted historical read use exact earlier identity/visibility, or refuse unavailable history rather than substituting newest properties.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-G1 endpoint qualification: authorize graph identity/kind and same-cut immutable node before returning typed properties; Missing is an admitted property state, not a denial or fallback to same-name node. Exit with scoped endpoint property states and cross-graph/denied node controls under [121 sdl g1 identity and policy](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md); this does not qualify arbitrary graph traversal or mutation.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Under allowed model dependencies verify scoped node identity/kind, pinned graph cut and eligible properties; caller supplies authoritative read evidence. Do not add model→storage/index or policy bypass to find a replacement node; producing a typed endpoint reference grants no edge or path result. Denied scope or missing same-cut proof withholds node witness rather than converting to verified Missing.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-NODE-KIND: approved endpoint A has model kind Customer and permitted field nickname absent, while node with same display A in foreign graph is not its identity. Oracle distinguishes authorized Missing from wrong-scope denial and validates endpoint role before reading fields. Preserve only admitted projection, exact cut/code and observed no foreign-node lookup.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-016 · GraphNodeValue](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-016)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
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
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L105: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1B7DDFE7DC8AD6ADFA39-813FFB0E44 | 12 | requirement_group |
| REQ-1B7DDFE7DC8AD6ADFA39-6D2BA34116 | 17 | requirement_group |
| TEST-1B7DDFE7DC8AD6ADFA39-A2E94225D0 | 22 | evidence_group |
| TEST-1B7DDFE7DC8AD6ADFA39-1559B87472 | 61 | evidence_group |
| TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: BindEndpointNode takes visible graph/snapshot, scoped node identity and role/kind descriptor; verify exact identity and endpoint scope, then project only authorized named properties with their declared presence state. Fixture same node ID bytes in a different graph cannot satisfy an edge endpoint, and a hidden property cannot be reported as an authorized missing value. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate the descriptor and preserve the node ID over allowed property updates; relationship integrity is enforced under shared transaction authority.; existing IDs REQ-1B7DDFE7DC8AD6ADFA39-813FFB0E44, REQ-1B7DDFE7DC8AD6ADFA39-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Under allowed model dependencies verify scoped node identity/kind, pinned graph cut and eligible properties; caller supplies authoritative read evidence. Do not add model→storage/index or policy bypass to find a replacement node; producing a typed endpoint reference grants no edge or path result. Denied scope or missing same-cut proof withholds node witness rather than converting to verified Missing.; existing IDs TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: An authorized absent property on a valid endpoint may yield Missing per graph profile; hidden endpoint/property, wrong graph or expired version cannot be relabeled known missing. Reject before cross-scope lookup and discard pending endpoint projection. Retry only with current authorized bindings and pinned qualified view; no association by display name, raw identity from another graph or later endpoint version fallback. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R134; L102: V134-NODE-KIND: approved endpoint A has model kind Customer and permitted field nickname absent, while node with same display A in foreign graph is not its identity. Oracle distinguishes authorized Missing from wrong-scope denial and validates endpoint role before reading fields. Preserve only admitted projection, exact cut/code and observed no foreign-node lookup.; existing IDs TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1B7DDFE7DC8AD6ADFA39-813FFB0E44, REQ-1B7DDFE7DC8AD6ADFA39-6D2BA34116 and existing verification identifiers TEST-1B7DDFE7DC8AD6ADFA39-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

NodeID, graph descriptor and typed property version → immutable node view. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [path.contract.md](path.contract.md).

### Normative behaviour and paired acceptance

**REQ-1B7DDFE7DC8AD6ADFA39-R153-01.** MUST retain NodeID despite same-valued properties or updates

**TEST-1B7DDFE7DC8AD6ADFA39-R153-01 (NotRun; verifies REQ-1B7DDFE7DC8AD6ADFA39-R153-01).** N1,N2 both name Ana; update N1's label and prove N2 remains N2; never substitute by label. (NotRun).

**REQ-1B7DDFE7DC8AD6ADFA39-R153-02.** MUST distinguish authorized Missing from unavailable or hidden node

**TEST-1B7DDFE7DC8AD6ADFA39-R153-02 (NotRun; verifies REQ-1B7DDFE7DC8AD6ADFA39-R153-02).** N1 lacks optional p and N2 hidden; p on N1 yields admitted Missing, N2 refuses nondisclosingly. (NotRun).

### Applicability and remaining decisions

Later SDL-G1 endpoint. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish nodeid, graph descriptor and typed property version under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind identity to exact node version and descriptor; property equality is not identity equality. Reject stale property edit against another node with the same labels. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-1B7DDFE7DC8AD6ADFA39-R193-01.** Bind identity to exact node version and descriptor; property equality is not identity equality; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-1B7DDFE7DC8AD6ADFA39-R193-01 (NotRun; verifies REQ-1B7DDFE7DC8AD6ADFA39-R193-01).** Two same-label nodes with identical fields remain distinct; update one and verify the other identity/version unchanged.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Graph node descriptor/catalog and authorized mutation profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate supplied exact graph-scoped typed node identity, kind, complete scalar property descriptor and unique ID in fixture. Never treat label/property equality as identity; no issued node ID or mutation. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [edge.contract.md](edge.contract.md) · [path.contract.md](path.contract.md) · [traversal.contract.md](traversal.contract.md) · [mod.contract.md](mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-1B7DDFE7DC8AD6ADFA39-R195-01.** This graph/node role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-1B7DDFE7DC8AD6ADFA39-R195-01 (NotRun; verifies REQ-1B7DDFE7DC8AD6ADFA39-R195-01).** Two nodes with identical Person label and properties but different IDs both survive validation; duplicated exact node identity rejects. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/graph/node.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-GRAPH1-path-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1B7DDFE7DC8AD6ADFA39-R196-01.** Preserve exact approved role crates/samueldb-model/src/graph/node.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1B7DDFE7DC8AD6ADFA39-R196-01 (NotRun; verifies REQ-1B7DDFE7DC8AD6ADFA39-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/graph/node.contract.md membership and scope MODEL-GRAPH1-path-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R234 isolated pure Model source candidate

**REQ-1B7DDFE7DC8AD6ADFA39-R234-01.** Ordered complete typed scalar properties, exact kind and full scoped node identity, distinct equal properties and duplicate identity refusal. Resource custody stays original through existing Core reexports; no direct Numeric/Resource, live provider, public data release or new default feature. Candidate root/manifest changes are isolated verification evidence, not active source handoff. Earlier scope exclusions remain unchanged.

**TEST-1B7DDFE7DC8AD6ADFA39-R234-01 (NotRun in documentary register; separate actual external host fixture evidence).** Actual fixture retains distinct nodes with same declared kind/empty property record; wrong scope/duplicate identity controls remain declared. External host supplies exact owner Resource and typed value constructors without adding Model dev/normal dependency. Private unit child attachment remains separately held where its owner fixture cannot be supplied within the selected unchanged graph.
