---
document_id: "SDB-DOC-3A5789D16D27C1D8DE34"
title: "Rust contract: crates/samueldb-query/src/language/graph/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/graph/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/graph/mod.contract.md"
implementation_path: "crates/samueldb-query/src/language/graph/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3A5789D16D27C1D8DE34-813FFB0E44","REQ-3A5789D16D27C1D8DE34-6D2BA34116","REQ-3A5789D16D27C1D8DE34-R153-01","REQ-3A5789D16D27C1D8DE34-R153-02","REQ-3A5789D16D27C1D8DE34-R193-01","REQ-3A5789D16D27C1D8DE34-R196-01","REQ-3A5789D16D27C1D8DE34-R197-01"]
test_ids: ["TEST-3A5789D16D27C1D8DE34-A2E94225D0","TEST-3A5789D16D27C1D8DE34-275DA258E8","TEST-3A5789D16D27C1D8DE34-D309996E76","TEST-3A5789D16D27C1D8DE34-R153-01","TEST-3A5789D16D27C1D8DE34-R153-02","TEST-3A5789D16D27C1D8DE34-R193-01","TEST-3A5789D16D27C1D8DE34-R196-01","TEST-3A5789D16D27C1D8DE34-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "35cb47b656adfd457a11e0598b55dfafc7194498d3ff8d596318cb369836d553"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e44f64b247722b72cb6d907631d32af783a3464aabe5f474115c02d239b4f7d8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3A5789D16D27C1D8DE34-813FFB0E44","REQ-3A5789D16D27C1D8DE34-6D2BA34116"],"dependency":["TEST-3A5789D16D27C1D8DE34-D309996E76"],"verification":["TEST-3A5789D16D27C1D8DE34-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-3A5789D16D27C1D8DE34-R153-01","test":"TEST-3A5789D16D27C1D8DE34-R153-01","status":"NotRun"},{"requirement":"REQ-3A5789D16D27C1D8DE34-R153-02","test":"TEST-3A5789D16D27C1D8DE34-R153-02","status":"NotRun"},{"requirement":"REQ-3A5789D16D27C1D8DE34-R193-01","test":"TEST-3A5789D16D27C1D8DE34-R193-01","status":"NotRun"},{"requirement":"REQ-3A5789D16D27C1D8DE34-R196-01","test":"TEST-3A5789D16D27C1D8DE34-R196-01","status":"NotRun"},{"requirement":"REQ-3A5789D16D27C1D8DE34-R197-01","test":"TEST-3A5789D16D27C1D8DE34-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"G1 graph request binder and exact facade graph"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-G1-edge-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/language/graph/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/graph/mod.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact recursive graph reachability (R074)

REC-REACH1 is optional exact UNION DISTINCT reachability over a fixed admitted graph, seed, direction, typed endpoint identity comparator and cut. Require explicit finite work/resource grants and optional semantic depth bound. Reject OPTIONAL, UNION ALL, path projection and unchecked per-hop functions for this profile. Does not change SDL-G1 or exact simple-path queries.

## Profile-specific parsing and typed binding (R082)

Admit only the named graph direction, edge semantics and depth profile; delegate node/edge identity and visibility to authoritative owner and bind every step at one cut. Do not route an unsupported variable-length expression through a one-hop plan. Fixture: a visible source and destination connected only by denied intermediate evidence do not produce a path or expose which edge is denied.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundGraphSurface and approved graph profile; output one-hop, bounded path or reachability plan only for selected shape. Match output kind and preserve endpoint/edge authorization requirements through binding. Fixture: one-hop with parallel edges may return two occurrences; it may not be optimized by substituting one reachable node.

## Paired interface R093 · Q25

[Integration rule Q25](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q25) · [Counterpart](../../../../../crates/samueldb-query/src/execution/graph_match.contract.md).

Q25 producer of one-hop graph plan for opted-in graph match. Bind direction, exact stable alias/property roles and endpoint scope independently of projection shape. Fixture: omitted endpoint projection is fine under qualified read but never omits endpoint authorization check; recursive-only case refuses one-hop lowering.

## Implementation acceptance R097-QUERY-16

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D16 direction and output multiplicity. Qualified SDL-G1 binds A→B with two approved parallel edge identities, giving two exact ordered occurrences even if projections equal. Replace request with unsupported reversal/undirected syntax outside selected profile; no one-hop read or automatic closure. Preserve pattern direction, occurrence shape and zero graph dispatch on refusal.

## End-to-end schedule R100-Q02-2

[Implementation schedule Q02](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q02) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#end-to-end-schedule-r100-q02-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/graph_match.contract.md#end-to-end-schedule-r100-q02-3). Documentary acceptance only; not executed.

Q02 role 2. Qualify output occurrence and directed endpoints through typed authorized graph binder; missing endpoint projection does not bypass its authorization. Fixture two parallel edges with same visible projection and an independently denied edge. Control mismatched edge kind or denied field-use rule refuses before scan rather than falling back to a different traversal.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Record qualified one-hop direction, three distinct alias roles, endpoint-use permission and output occurrence semantics before provider scan. Independent role oracle preserves two authorized parallel edges despite equal projection and demands endpoint authorization even when endpoint unprojected. Unsupported reversal/closure lowered to one-hop or hidden endpoint bypass blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Select only explicitly qualified native graph operation shape, binding scoped graph role aliases, exact property types and cut against model/catalog authorization evidence. Pass bound one-hop or separately admitted traversal plan to query executor without independent graph provider or cursor. Unsupported topology or endpoint visibility context refuses remaining binding; no downgrade to unqualified closure or direct graph store access.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Qualified directed one-edge plan may bind two approved parallel occurrences without de-duplicating projections. Unsupported direction/pattern role, denied endpoint use or mismatched source view blocks dispatch; release binding state without projecting hidden endpoint as Null. Retry only under independently authorized profile and complete bound roles at original cut or explicit new read; no substitute closure/other direction or provider probe to discover denied topology.

## Master clause reconciliation R121 M09-024

[Pinned master clause M09-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L388-L388) · [Reconciliation register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m09-024). Reviewed-partial; design only, runtime NotRun.

Bind each property reference to a stable declared field identity and a named node/edge alias role in the captured authorized graph descriptor. Property roles on equal-looking endpoint projections remain distinct; a nullable present value and missing property must preserve qualified predicate truth. Neither alias resolution nor property omission grants permission to expose the other endpoint or look up an independent graph.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later independently qualified SDL-G1 local graph role admission, not the first G1-V relational/KV API. Require stable scoped roles, directed endpoint authorization/cut evidence and duplicate-edge projection parity; recursion/multi-hop separately scoped. While gated Unsupported without reverse/undirected guessing, graph traversal or display collapse.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive explicitly admitted graph request through owned or neutral frontend seam, use permitted model/catalog/type/security evidence for roles and scope, and hand private typed plan to execution. No direct graph store/vendor frontend edge or parallel traversal authority. Unsupported topology, direction or hidden endpoint role refuses rather than lowering to different graph shape or exposing existence.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under admitted SDL-G1 bind one directed (customer:Person)-[e:OWNS]->(account:Account) pattern projecting only account.id. Compare two visible parallel edges yielding equal projection to the independently enumerated two-edge identity multiset; withdraw authorization for the unprojected edge role in a control. Require denied binding rather than silent uniqueness or omitted-role permission. Retain role/descriptor binding and authorized enumeration separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R123 | Review section |
| Observability | L59: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3A5789D16D27C1D8DE34-813FFB0E44 | 12 | requirement_group |
| REQ-3A5789D16D27C1D8DE34-6D2BA34116 | 17 | requirement_group |
| TEST-3A5789D16D27C1D8DE34-A2E94225D0 | 22 | evidence_group |
| TEST-3A5789D16D27C1D8DE34-275DA258E8 | 59 | evidence_group |
| TEST-3A5789D16D27C1D8DE34-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: Input BoundGraphSurface and approved graph profile; output one-hop, bounded path or reachability plan only for selected shape. Match output kind and preserve endpoint/edge authorization requirements through binding. Fixture: one-hop with parallel edges may return two occurrences; it may not be optimized by substituting one reachable node. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-3A5789D16D27C1D8DE34-813FFB0E44, REQ-3A5789D16D27C1D8DE34-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R129; L94: Receive explicitly admitted graph request through owned or neutral frontend seam, use permitted model/catalog/type/security evidence for roles and scope, and hand private typed plan to execution. No direct graph store/vendor frontend edge or parallel traversal authority. Unsupported topology, direction or hidden endpoint role refuses rather than lowering to different graph shape or exposing existence.; existing IDs TEST-3A5789D16D27C1D8DE34-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: Qualified directed one-edge plan may bind two approved parallel occurrences without de-duplicating projections. Unsupported direction/pattern role, denied endpoint use or mismatched source view blocks dispatch; release binding state without projecting hidden endpoint as Null. Retry only under independently authorized profile and complete bound roles at original cut or explicit new read; no substitute closure/other direction or provider probe to discover denied topology. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R133; L100: Under admitted SDL-G1 bind one directed (customer:Person)-[e:OWNS]->(account:Account) pattern projecting only account.id. Compare two visible parallel edges yielding equal projection to the independently enumerated two-edge identity multiset; withdraw authorization for the unprojected edge role in a control. Require denied binding rather than silent uniqueness or omitted-role permission. Retain role/descriptor binding and authorized enumeration separately.; existing IDs TEST-3A5789D16D27C1D8DE34-D309996E76 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3A5789D16D27C1D8DE34-813FFB0E44, REQ-3A5789D16D27C1D8DE34-6D2BA34116 and existing verification identifiers TEST-3A5789D16D27C1D8DE34-D309996E76 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected graph surface and authorized immutable endpoint/edge roles → typed graph plan.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [mod.contract.md](../mod.contract.md) · [graph_match.contract.md](../../execution/graph_match.contract.md) · [recursive.contract.md](../../execution/recursive.contract.md).

### Normative behaviour and paired acceptance

**REQ-3A5789D16D27C1D8DE34-R153-01.** MUST preserve one-hop bag output vs reachability set output under selected profile

**TEST-3A5789D16D27C1D8DE34-R153-01 (NotRun; verifies REQ-3A5789D16D27C1D8DE34-R153-01).** NotRun: Bind one-hop plan over two parallel authorized edge IDs; assert no substitution of reachability returning one endpoint.

**REQ-3A5789D16D27C1D8DE34-R153-02.** MUST refuse denied endpoint or unsupported direction without provider probe

**TEST-3A5789D16D27C1D8DE34-R153-02 (NotRun; verifies REQ-3A5789D16D27C1D8DE34-R153-02).** NotRun: Request ungranted endpoint using unsupported direction; assert refusal before adjacency contact and no synthesized Null endpoint.

### Applicability and remaining decisions

Graph binding and not graph store/foreign frontend dependency or traversal owner.

**Open before D4:** Typed role/policy and distinct graph profile fixtures remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep graph adapter on typed bound one-edge query seam; parser aliases are not node IDs, and no provider acquisition is triggered by import. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [F17.md](../../../../../docs/implementation/features/F17.md) · [F59.md](../../../../../docs/implementation/features/F59.md) · [F62.md](../../../../../docs/implementation/features/F62.md) · [F66.md](../../../../../docs/implementation/features/F66.md).

**REQ-3A5789D16D27C1D8DE34-R193-01.** Keep graph adapter on typed bound one-edge query seam; parser aliases are not node IDs, and no provider acquisition is triggered by import; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-3A5789D16D27C1D8DE34-R193-01 (NotRun; verifies REQ-3A5789D16D27C1D8DE34-R193-01).** Unbound role name matching stored node name cannot bypass graph binder via facade.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** G1 graph request binder and exact facade graph.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-G1-edge-fixture: Consume approved neutral graph shape or equivalently typed fixture input; compare source graph label to supplied descriptor and resolve inert aliases to distinct node/edge roles and exact declared direct scalar fields before building one typed fixture plan. No parser or provider ownership.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [122-sdl-g1-reference-execution-and-interop.md](../../../../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [graph_match.contract.md](../../execution/graph_match.contract.md) · [121-sdl-g1-identity-and-policy.md](../../../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**REQ-3A5789D16D27C1D8DE34-R196-01.** This language/graph/mod role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-3A5789D16D27C1D8DE34-R196-01 (NotRun; verifies REQ-3A5789D16D27C1D8DE34-R196-01).** Two Person labels with distinct a,b aliases bind to different roles; duplicate role or unsupported second edge refuses before executor. Matching bound neutral example yields same typed plan as direct fixture input. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/language/graph/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-G1-edge-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3A5789D16D27C1D8DE34-R197-01.** Preserve exact approved role crates/samueldb-query/src/language/graph/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3A5789D16D27C1D8DE34-R197-01 (NotRun; verifies REQ-3A5789D16D27C1D8DE34-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/language/graph/mod.contract.md membership and scope QUERY-G1-edge-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Bind inert exact graph/kind names, distinct aliases and preauthorized direct typed fields; lexical limit remains associated with explicitly supplied bounded fixture count. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-3A5789D16D27C1D8DE34-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-3A5789D16D27C1D8DE34-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
