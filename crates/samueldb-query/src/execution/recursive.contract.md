---
document_id: "SDB-DOC-256F0D155CD9D245D04A"
title: "Rust contract: crates/samueldb-query/src/execution/recursive.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/recursive.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/recursive.contract.md"
implementation_path: "crates/samueldb-query/src/execution/recursive.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-256F0D155CD9D245D04A-813FFB0E44","REQ-256F0D155CD9D245D04A-6D2BA34116","REQ-256F0D155CD9D245D04A-R153-01","REQ-256F0D155CD9D245D04A-R153-02","REQ-256F0D155CD9D245D04A-R193-01","REQ-256F0D155CD9D245D04A-R196-01","REQ-256F0D155CD9D245D04A-R197-01"]
test_ids: ["TEST-256F0D155CD9D245D04A-A2E94225D0","TEST-256F0D155CD9D245D04A-1865E8E7DD","TEST-256F0D155CD9D245D04A-26A923AB66","TEST-256F0D155CD9D245D04A-R153-01","TEST-256F0D155CD9D245D04A-R153-02","TEST-256F0D155CD9D245D04A-R193-01","TEST-256F0D155CD9D245D04A-R196-01","TEST-256F0D155CD9D245D04A-R197-01"]
referenced_requirement_ids: ["F73","P099"]
prior_document_sha256: "abab9e9cd758cec05a294f9d3211eee2c4d964a3a4837e195e906386354471ac"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a6ddca0ea785902945cca7a4923061b2575a037d43a78dab9db32a2e680fed23"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-256F0D155CD9D245D04A-813FFB0E44","REQ-256F0D155CD9D245D04A-6D2BA34116"],"dependency":["TEST-256F0D155CD9D245D04A-26A923AB66"],"verification":["TEST-256F0D155CD9D245D04A-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-256F0D155CD9D245D04A-R153-01","test":"TEST-256F0D155CD9D245D04A-R153-01","status":"NotRun"},{"requirement":"REQ-256F0D155CD9D245D04A-R153-02","test":"TEST-256F0D155CD9D245D04A-R153-02","status":"NotRun"},{"requirement":"REQ-256F0D155CD9D245D04A-R193-01","test":"TEST-256F0D155CD9D245D04A-R193-01","status":"NotRun"},{"requirement":"REQ-256F0D155CD9D245D04A-R196-01","test":"TEST-256F0D155CD9D245D04A-R196-01","status":"NotRun"},{"requirement":"REQ-256F0D155CD9D245D04A-R197-01","test":"TEST-256F0D155CD9D245D04A-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"F73 qualified closure semantics, complete adjacency view and resource bound"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-REACH1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-REACH1-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/execution/recursive.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/recursive.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** [49-audit-work-packages](../../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F73](../../../../docs/implementation/features/F73.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Admitted graph seed, compatible adjacency evidence and fixed cut → verified scoped reachability identities or typed failure.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expand authorized adjacency under the qualified exact closure or caller-depth profile; no approximate closure or ordinary partial success.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact recursive graph reachability (R074)

Start authorized seed at depth 0; expand prior delta only, deduplicate each qualified frontier against all seen scoped node IDs and stage stable output by (first depth, canonical ID). Claim full fixed point only when verified expansions yield empty new delta. A user-requested depth ceiling gives complete within-depth output without expansion past it; an engine ceiling or exhausted grant cannot certify closure. Seal complete result under current policy.

## Exact observations and bounded native execution (R082)

For a qualified reachability plan retain internal visited identity separately from output projection; mark under the controlling frontier/order and charge each actual expansion. A cycle, repeated candidate or denied edge is not an automatic terminal witness. Fixture: identity-distinct nodes sharing the same display label remain distinct; cancel before exhausting the authorized frontier cannot return a complete empty reachability result.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-026](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-026), [M15-022](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-022).

For local identity closure reserve visited state keyed by scoped NodeID, maintain earliest depth and revalidate coverage for each mandatory frontier. Cycle A→B→A terminates at two identities; rerouting arrival order must not change the result. If B adjacency is unavailable, do not certify closure or treat engine quota as caller-selected depth.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ReachabilitySeed, pinned graph cut and qualified expansion/depth contract; output verified reachable identities ordered by first depth and stable scoped ID in the selected profile. Reserve visited/frontier state, authenticate each required adjacency witness, then expand and dedupe. Return private incomplete on missing witness and drain workers. Fixture: A→B→A closes at A,B after a verified empty delta; caller depth 1 is within-depth completion, not full closure evidence.

## Paired interface R090 · C10

[Integration rule C10](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c10) · [Counterpart](../../../../crates/samueldb-query/src/execution/graph_match.contract.md).

C10 consumer of compatible adjacency evidence constrained by graph_match reference. Require complete per-frontier authorized directed adjacency under same cut, then dedupe reachable identity independently of edge occurrence. Fixture: two parallel A→B edges yield one reachable B; when only a projected/limited edge stream is available, refuse full closure rather than inferring missing neighbors.

## Implementation acceptance R095-QUERY-15

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B15 requested depth vs actual closure. Complete authorized A→B→C adjacency under pinned graph; compare caller depth 1 yielding [A,B] within-depth to unbounded profile closure [A,B,C] with empty final delta proof. In control engine grant caps work at depth 1; cannot pass it off as requested depth. Drain expansion after refusal and retain role/coverage evidence privately.

## End-to-end schedule R102-Q04-1

[Implementation schedule Q04](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q04) · [Step 2](../../../../crates/samueldb-query/src/execution/aggregation.contract.md#end-to-end-schedule-r102-q04-2) · [Step 3](../../../../crates/samueldb-query/src/execution/mod.contract.md#end-to-end-schedule-r102-q04-3). Documentary acceptance only; not executed.

Q04 role 1. One optional local graph attempt G, authorized seed A and complete A→B→A witnesses, stages typed reachability identities A,B after verified empty frontier. Control missing B adjacency: returns private incomplete rather than an empty delta. Evidence identifies operation G, exact cut and mandatory coverage; forwarding rows does not imply any unqualified aggregate-over-graph composition.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Capture earliest-depth map, typed frontier evidence per authorized scoped node, fixed-point or within-depth label and task/lease closure. Independently breadth-first enumerate A→B→A and bounded A→B→C in the fixture. Engine budget or missing B adjacency can never certify closure, even if set equals an expected prefix; such status or premature refund blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive pinned authorized graph roles and qualified adjacency evidence from query/model read abstractions. Privately charge seed/frontier/visited state, expand only complete admissible frontiers and label fixed point versus caller-depth result, then call normal publication gate. Missing required adjacency or engine resource ceiling prevents full closure; no raw backing store traversal or using limited projection as authoritative graph cover.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Authorized finite complete frontier leading to empty new delta can certify full closure. Caller-selected depth permits only within-depth completion; exhausted grant or unavailable mandatory adjacency does not enact that bound automatically. Discard incomplete private results, drain frontier tasks, and refund only returned grants. Retry needs supported same-cut cover/new grant, independently re-bound caller depth or explicit new request, never relabel engine partials.

## Master clause reconciliation R117 M09-026

[Pinned master clause M09-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L390-L390) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-026). Reviewed-partial; design only, runtime NotRun.

At optional exact closure, verify complete expansion for every previously admitted frontier layer before promoting next frontier as complete. A repeated node at depth d+1 already seen at d is discarded only for identity output; it does not remove the need to validate its incoming eligible edge evidence under the mandatory adjacency proof. A caller-selected depth ceiling closes only completed bounded layers.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later optional exact graph reachability, separate from G1-V and directed one-edge SDL-G1. Need independently verified frontier coverage and first-depth/duplicate semantics, bounded-depth vs fixed-point distinction and cancellation cleanup. While gate remains open refuse recursion rather than label partial frontier as closure or use runtime grants to truncate step count.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Candidate adjacency arrives through model/query's authorized graph view at bound cut, not direct graph engine, storage-native cursor or generic algorithm plugin edge. Query owns scoped frontier and result proof only, not graph mutation or visibility policy. Unqualified adjacency, missing required coverage or exceeded budget cannot certify fixed point; no projected neighbor proof or arbitrary depth fallback.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For separately qualified identity closure, create A→B→A and A→C→D under one authorized cut. Independent breadth-first oracle returns depths A0,B1,C1,D2 and must prove exhausted frontier; request depth 1 yields within-depth A,B,C not full closure. Remove C adjacency witness on unbounded path: no certified closure. Retain exact scoped frontier proof labels and attempt-owned resource drain record, not worker-timing guess.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-020 · ReachableNodeSet](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-020)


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
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L57: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-256F0D155CD9D245D04A-813FFB0E44 | 12 | requirement_group |
| REQ-256F0D155CD9D245D04A-6D2BA34116 | 17 | requirement_group |
| TEST-256F0D155CD9D245D04A-A2E94225D0 | 22 | evidence_group |
| TEST-256F0D155CD9D245D04A-1865E8E7DD | 65 | evidence_group |
| TEST-256F0D155CD9D245D04A-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R087; L46: Input ReachabilitySeed, pinned graph cut and qualified expansion/depth contract; output verified reachable identities ordered by first depth and stable scoped ID in the selected profile. Reserve visited/frontier state, authenticate each required adjacency witness, then expand and dedupe. Return private incomplete on missing witness and drain workers. Fixture: A→B→A closes at A,B after a verified empty delta; caller depth 1 is within-depth completion, not full closure evidence. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expand authorized adjacency under the qualified exact closure or caller-depth profile; no approximate closure or ordinary partial success.; existing IDs REQ-256F0D155CD9D245D04A-813FFB0E44, REQ-256F0D155CD9D245D04A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R129; L100: Candidate adjacency arrives through model/query's authorized graph view at bound cut, not direct graph engine, storage-native cursor or generic algorithm plugin edge. Query owns scoped frontier and result proof only, not graph mutation or visibility policy. Unqualified adjacency, missing required coverage or exceeded budget cannot certify fixed point; no projected neighbor proof or arbitrary depth fallback.; existing IDs TEST-256F0D155CD9D245D04A-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R114; L82: Authorized finite complete frontier leading to empty new delta can certify full closure. Caller-selected depth permits only within-depth completion; exhausted grant or unavailable mandatory adjacency does not enact that bound automatically. Discard incomplete private results, drain frontier tasks, and refund only returned grants. Retry needs supported same-cut cover/new grant, independently re-bound caller depth or explicit new request, never relabel engine partials. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: For separately qualified identity closure, create A→B→A and A→C→D under one authorized cut. Independent breadth-first oracle returns depths A0,B1,C1,D2 and must prove exhausted frontier; request depth 1 yields within-depth A,B,C not full closure. Remove C adjacency witness on unbounded path: no certified closure. Retain exact scoped frontier proof labels and attempt-owned resource drain record, not worker-timing guess.; existing IDs TEST-256F0D155CD9D245D04A-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-256F0D155CD9D245D04A-813FFB0E44, REQ-256F0D155CD9D245D04A-6D2BA34116 and existing verification identifiers TEST-256F0D155CD9D245D04A-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted graph seed and same-cut authorized adjacency → exact closure or qualified depth result.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [graph_match.contract.md](graph_match.contract.md) · [pipeline.contract.md](pipeline.contract.md).

### Normative behaviour and paired acceptance

**REQ-256F0D155CD9D245D04A-R153-01.** MUST deduplicate authorized node identity for reachability without altering source edge-bag semantics

**TEST-256F0D155CD9D245D04A-R153-01 (NotRun; verifies REQ-256F0D155CD9D245D04A-R153-01).** NotRun: Use cycle A→B→A and two A→B edges; assert closure contains A/B once under qualified set semantics, not repeated edge outputs.

**REQ-256F0D155CD9D245D04A-R153-02.** MUST refuse ordinary completion when required adjacency is incomplete

**TEST-256F0D155CD9D245D04A-R153-02 (NotRun; verifies REQ-256F0D155CD9D245D04A-R153-02).** NotRun: Cut with missing authorized neighbors for B; assert no complete exact closure despite already discovered nodes.

### Applicability and remaining decisions

Qualified recursive closure/depth profile; one-hop multiplicity remains graph_match authority.

**Open before D4:** Exact reachability oracle and cycle/resource fixtures remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Read adjacency only from original coherent cut and authorized nodes/edges; maintain frontier and dedupe by identity per admitted reachability mode. Exhausted grant is explicit failure, not a reduced closure. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [49-audit-work-packages.md](../../../../docs/implementation/49-audit-work-packages.md) · [F73.md](../../../../docs/implementation/features/F73.md) · [RUST-CONTRACT-INDEX.md](../../../../docs/implementation/RUST-CONTRACT-INDEX.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-256F0D155CD9D245D04A-R193-01.** Read adjacency only from original coherent cut and authorized nodes/edges; maintain frontier and dedupe by identity per admitted reachability mode; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-256F0D155CD9D245D04A-R193-01 (NotRun; verifies REQ-256F0D155CD9D245D04A-R193-01).** Cycle A→B→A terminates under distinct reachability; cancellation after B returns no complete closure.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** F73 qualified closure semantics, complete adjacency view and resource bound.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-REACH1-fixture: Consume approved model adjacency fixture, construct FIFO visited/queued exact graph closure under explicit identity/depth policy, compare only fully drained frontier for selected depth. No implicit graph path enumeration or live result.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [218-p034-exact-multi-hop-paths.md](../../../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-256F0D155CD9D245D04A-R196-01.** This execution/recursive role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-256F0D155CD9D245D04A-R196-01 (NotRun; verifies REQ-256F0D155CD9D245D04A-R196-01).** Diamond plus cycle reaches D once, never loops through A twice. Check depth1/depth0 distinct output and cancel-before-completion returns no ordinary list. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-REACH1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/recursive.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-REACH1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-256F0D155CD9D245D04A-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/recursive.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-256F0D155CD9D245D04A-R197-01 (NotRun; verifies REQ-256F0D155CD9D245D04A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/recursive.contract.md membership and scope QUERY-REACH1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-256F0D155CD9D245D04A-R236-01.** Model graph owner validates entire supplied identity/incidence via exact path helper; charged deterministic bounded FIFO distinct reachability and ascending identities, immutable admitted finite graph only. Existing actual provider, authorization and release scopes held independently.

**TEST-256F0D155CD9D245D04A-R236-01 (NotRun in design; verifies REQ-256F0D155CD9D245D04A-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
