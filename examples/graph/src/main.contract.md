---
document_id: "SDB-DOC-66A23EB41EC8ABC3BD80"
title: "Rust contract: examples/graph/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "examples/graph/src/main.rs"
contract_level: 4
design_path: "examples/graph/src/main.contract.md"
implementation_path: "examples/graph/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-66A23EB41EC8ABC3BD80-813FFB0E44","REQ-66A23EB41EC8ABC3BD80-6D2BA34116","REQ-66A23EB41EC8ABC3BD80-R154-01","REQ-66A23EB41EC8ABC3BD80-R154-02","REQ-66A23EB41EC8ABC3BD80-R193-01","REQ-66A23EB41EC8ABC3BD80-R196-01","REQ-66A23EB41EC8ABC3BD80-R197-01"]
test_ids: ["TEST-66A23EB41EC8ABC3BD80-A2E94225D0","TEST-66A23EB41EC8ABC3BD80-E3641F06A0","TEST-66A23EB41EC8ABC3BD80-765BC025D7","TEST-66A23EB41EC8ABC3BD80-R154-01","TEST-66A23EB41EC8ABC3BD80-R154-02","TEST-66A23EB41EC8ABC3BD80-R193-01","TEST-66A23EB41EC8ABC3BD80-R196-01","TEST-66A23EB41EC8ABC3BD80-R197-01"]
referenced_requirement_ids: ["F39","F73"]
prior_document_sha256: "2d4438d68e3089e4874ca4ee901ae92dd5f4aed2f7d8c5d3670aab5d602c1280"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fb42ff4dddd0680a4eefa9cf619feb914ec683c7a552bc12c6404c9e3960d696"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-66A23EB41EC8ABC3BD80-813FFB0E44","REQ-66A23EB41EC8ABC3BD80-6D2BA34116"],"dependency":["TEST-66A23EB41EC8ABC3BD80-765BC025D7"],"verification":["TEST-66A23EB41EC8ABC3BD80-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-66A23EB41EC8ABC3BD80-R154-01","test":"TEST-66A23EB41EC8ABC3BD80-R154-01","status":"NotRun"},{"requirement":"REQ-66A23EB41EC8ABC3BD80-R154-02","test":"TEST-66A23EB41EC8ABC3BD80-R154-02","status":"NotRun"},{"requirement":"REQ-66A23EB41EC8ABC3BD80-R193-01","test":"TEST-66A23EB41EC8ABC3BD80-R193-01","status":"NotRun"},{"requirement":"REQ-66A23EB41EC8ABC3BD80-R196-01","test":"TEST-66A23EB41EC8ABC3BD80-R196-01","status":"NotRun"},{"requirement":"REQ-66A23EB41EC8ABC3BD80-R197-01","test":"TEST-66A23EB41EC8ABC3BD80-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified graph reachability profile, including explicit start-node inclusion and endpoint visibility rules."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"Actual graph storage/query, endpoint authorization, and reachable-set mode remain held."}
approved_design_scopes: ["EXAMPLE-GRAPH-PURE: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/graph/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/graph/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F39](../../../docs/implementation/features/F39.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped synthetic graph traversal and cycle example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Deduplicate reachable projection, honor historical and current endpoint rules and hide denied topology.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Under an admitted exact reachability profile let A→B, A→C, B→D, C→D and D→A. Show D once at depth 2; hide C and require B's admitted route to still prove D while hidden C and path counts remain absent.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Add A→B and B→C with an optional exact closure profile and explicit maximum logical depth 1. Result includes root A and B, not C. Separately request unbounded closure with depth work exhausted at 1; refuse or incomplete by contract, never successful A/B merely because the explicit depth-1 query has that same set.

## Paired interface R090 · E10

[Integration rule E10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#e10) · [Counterpart](../../../tests/integration/document_graph_authority.contract.md).

E10 presentation half paired with document_graph_authority: print canonical visible node/depth pairs only, labelling closure rather than path counts. Present a successful explicitly limited depth-1 control A/B/C and contrast full closure blocked by missing required coverage, which must not display those buffered nodes as a complete full answer. No implicit graph activation in G1-V.

## Implementation acceptance R097-TESTS-04

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D04 positive: graph A→B, B→A, B→C; separately admitted exact closure from A returns distinct A0,B1,C2, not one row per cycle. Negative remove required authorized adjacency proof for B while retaining previously seen C value; no ordinary complete closure. Stop exhausted or cancelled work after owned traversal drains; distinguish explicit requested depth limit from budget interruption.

## End-to-end schedule R099-V04-1

[Implementation schedule V04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v04) · [Step 2](../../../tests/integration/document_graph_authority.contract.md#end-to-end-schedule-r099-v04-2) · [Step 3](../../../tests/integration/model_interoperability.contract.md#end-to-end-schedule-r099-v04-3). Documentary acceptance only; not executed.

V04 setup: provide synthetic exact closure fixture A→B→C and independent reachable-node depths A0,B1,C2. Distinguish authorized explicit limit 1 (A/B) from full request. State no graph qualification inferred from successful embedding and no graph path-count semantics implied by unique-node result.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V04-1 pin exact graph-profile target and independent adjacency A→B→C, expected depths 0,1,2 at a fixed cut. Explicit depth-1 control has A/B only; incomplete proof for a full request cannot print A/B as successful complete closure. Missing required adjacency-verifier or terminal response observation is Incomplete, not ordinary absence of deeper nodes.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require qualified graph bindings and actual closure supervision from samueldb-model/src/graph/traversal.rs alongside admitted execution through samueldb-query/src/execution/recursive.rs where used by the profile. Supply independent adjacency/root/cut and expected depth oracle before execution, then report explicit limited versus full qualified completeness. Documentation consumer cannot claim graph from embedded qualification; unavailable adjacency/closure support blocks this example rather than hiding truncated output.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R099-V04-1: an authorized explicit depth-1 answer A0/B1 is expected distinct from refusal of full closure with missing B adjacency. Reached presentation of that prefix as full is Fail; absent bound/coverage witness is Incomplete, while unqualified graph profile displays Unsupported. Preserve independent adjacency and depth cutoff fixture, close traversal pin, rerun same exact admitted query rather than lowering requested depth.

## Master clause reconciliation R120 M46-007

[Pinned master clause M46-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2909-L2909) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m46-007). Reviewed-partial; design only, runtime NotRun.

For candidate Neo4j comparison preflight identical directed edge fixture and declared query meaning: exact minimum-depth reachable-node set from A, not all paths or traversal order. Independently compare typed node/depth tuples with repeated edges and cycle, under same authorization/consistency and data preparation scope. Missing exact completed traversal in either engine blocks direct ranking, even when early stopped prefixes look equal; no external performance claim from fixture.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later named exact closure/path profile, not default embedded support. Query owner must prove authorized cutoff, stable identity and complete required adjacency under chosen mode. Missing full search proof refuses ordinary full answer and may retain explicit depth-limited control only as its own scoped evidence. Revalidate traversal semantics, comparator and scope before publishing observed example; no readiness inferred from reference pairs.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use admitted graph public capability powered by samueldb-model/src/graph/traversal.rs and approved recursive execution through samueldb-query/src/execution/recursive.rs where qualified. Independent adjacency oracle may compute expectations but must not serve as replacement output or access hidden graph endpoints. Missing current pin/adjacency proof yields explicit Unsupported or incomplete qualified result according to mode, not cached-list success.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP04 graph worksheet: A→B→D and A→C→D with B/C at depth 1 and D at 2. Independent node closure yields D once; a separately admitted simple path case counts two exact path identities and must be reported distinctly. Withhold required B adjacency coverage and expect no complete full closure, retaining qualified bounded/exhaustion contrast and permitted pin cleanup. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-66A23EB41EC8ABC3BD80-813FFB0E44 | 12 | requirement_group |
| REQ-66A23EB41EC8ABC3BD80-6D2BA34116 | 17 | requirement_group |
| TEST-66A23EB41EC8ABC3BD80-A2E94225D0 | 22 | evidence_group |
| TEST-66A23EB41EC8ABC3BD80-E3641F06A0 | 55 | evidence_group |
| TEST-66A23EB41EC8ABC3BD80-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/core.md](../../../docs/implementation/crates/core.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Add A→B and B→C with an optional exact closure profile and explicit maximum logical depth 1. Result includes root A and B, not C. Separately request unbounded closure with depth work exhausted at 1; refuse or incomplete by contract, never successful A/B merely because the explicit depth-1 query has that same set. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-66A23EB41EC8ABC3BD80-813FFB0E44, REQ-66A23EB41EC8ABC3BD80-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Use admitted graph public capability powered by samueldb-model/src/graph/traversal.rs and approved recursive execution through samueldb-query/src/execution/recursive.rs where qualified. Independent adjacency oracle may compute expectations but must not serve as replacement output or access hidden graph endpoints. Missing current pin/adjacency proof yields explicit Unsupported or incomplete qualified result according to mode, not cached-list success.; existing IDs TEST-66A23EB41EC8ABC3BD80-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: R099-V04-1: an authorized explicit depth-1 answer A0/B1 is expected distinct from refusal of full closure with missing B adjacency. Reached presentation of that prefix as full is Fail; absent bound/coverage witness is Incomplete, while unqualified graph profile displays Unsupported. Preserve independent adjacency and depth cutoff fixture, close traversal pin, rerun same exact admitted query rather than lowering requested depth. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: VP04 graph worksheet: A→B→D and A→C→D with B/C at depth 1 and D at 2. Independent node closure yields D once; a separately admitted simple path case counts two exact path identities and must be reported distinctly. Withhold required B adjacency coverage and expect no complete full closure, retaining qualified bounded/exhaustion contrast and permitted pin cleanup. NotRun.; existing IDs TEST-66A23EB41EC8ABC3BD80-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-66A23EB41EC8ABC3BD80-813FFB0E44, REQ-66A23EB41EC8ABC3BD80-6D2BA34116 and existing verification identifiers TEST-66A23EB41EC8ABC3BD80-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic permitted graph and exact selected depth/closure query → labelled node/depth results.

Controlling and related design paths: [document_graph_authority.contract.md](../../../tests/integration/document_graph_authority.contract.md) · [recursive.contract.md](../../../crates/samueldb-query/src/execution/recursive.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-66A23EB41EC8ABC3BD80-R154-01.** MUST distinguish explicit depth bound from exhausted full closure budget

**TEST-66A23EB41EC8ABC3BD80-R154-01 (NotRun; verifies REQ-66A23EB41EC8ABC3BD80-R154-01).** NotRun: On A→B→C, depth one returns A and B under declared profile; unbounded closure with budget exhausted at one cannot report same nodes as complete.

**REQ-66A23EB41EC8ABC3BD80-R154-02.** MUST display only canonical authorized graph results and no inferred topology activation

**TEST-66A23EB41EC8ABC3BD80-R154-02 (NotRun; verifies REQ-66A23EB41EC8ABC3BD80-R154-02).** NotRun: Add a denied edge/endpoint to synthetic view; verify no hidden node or Null alias and no graph capability granted just because G1-V works.

### Applicability and remaining decisions

Public synthetic graph, not storage mutation, live topology or implicit graph activation.

**Open before D4:** Exact graph oracle and explicit selected profile evidence remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

All reachability evidence belongs to one read cut, endpoint authorization and explicit path mode; the sample cannot define topology rules. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F39.md](../../../docs/implementation/features/F39.md) · [F73.md](../../../docs/implementation/features/F73.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [document_graph_authority.contract.md](../../../tests/integration/document_graph_authority.contract.md) · [428-r097-complete-acceptance-inventory.md](../../../docs/implementation/428-r097-complete-acceptance-inventory.md).

**REQ-66A23EB41EC8ABC3BD80-R193-01.** A reported reachability set MUST deduplicate endpoints without exposing an unauthorized node or edge.

**TEST-66A23EB41EC8ABC3BD80-R193-01 (NotRun; verifies REQ-66A23EB41EC8ABC3BD80-R193-01).** Synthetic cycle A→B→A and B→C; allowed A/B, denied C. In the qualified endpoint-set mode compare set against independent adjacency traversal restricted to authorized endpoints: A at depth 0 and B at depth 1 in the declared minimum-depth endpoint-set mode. Assert no C label/count/path leakage. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified graph reachability profile, including explicit start-node inclusion and endpoint visibility rules..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Use approved public Model synthetic graph path façade with fully supplied immutable exact directed graph and admitted resource grant, no live catalog or graph store. Provide fixture diamond and parallel edges using Model-owned opaque typed identities; compare literal paths before rendering only synthetic result. No general reachability-set semantics or graph policy claim in this branch. New explicit isolated synthetic example package samueldb-example-graph, existing binary graph at src/main.rs only. Native x86_64-unknown-linux-gnu edition2021 resolver2, default-off example selector model-graph1-path-pure; exact normal edges model/model-graph1-path-pure, resource/g1-v, error/g1-v; existing approved Model selected library closure only, all other owner edges inherit existing g1-v defaults-off, no dev/build/external/new targets or product reverse reachability. No real provider initialization, only public exact selected fixture façade. Build actual selected graph and exact inputs separately after approval.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-model/src/lib.contract.md) · [traversal.contract.md](../../../crates/samueldb-model/src/graph/traversal.contract.md).

**REQ-66A23EB41EC8ABC3BD80-R196-01.** Complete graph path demonstration MUST preserve distinct path edge occurrences under exact accepted depth and no fallback to reachability approximation.

**TEST-66A23EB41EC8ABC3BD80-R196-01 (NotRun; verifies REQ-66A23EB41EC8ABC3BD80-R196-01).** NotRun: A→B→D, A→C→D and parallel B→D; required depth[2,2], oracle [e1,e3],[e1,e5],[e2,e4]. Invalid incidence [e1,e4] rejected; scope work stop after first match yields no partial list. Independently compare expected path order and custody, zero live provider calls.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** Actual graph storage/query, endpoint authorization, and reachable-set mode remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion examples/graph/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): EXAMPLE-GRAPH-PURE. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-66A23EB41EC8ABC3BD80-R197-01.** Preserve exact approved role examples/graph/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-66A23EB41EC8ABC3BD80-R197-01 (NotRun; verifies REQ-66A23EB41EC8ABC3BD80-R197-01).** RV197-APPROVAL: compare exact examples/graph/src/main.contract.md membership and scope EXAMPLE-GRAPH-PURE with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — exact selected native implementation handoff

Complete synthetic diamond with parallel edge IDs through original selected Model graph entry. Independent literal expected paths, checked scoped Resource custody. No graph database/provider.

**REQ-R237-EXAMPLES-GRAPH-SRC-MAIN-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-EXAMPLES-GRAPH-SRC-MAIN-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
