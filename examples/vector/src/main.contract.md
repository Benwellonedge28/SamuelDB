---
document_id: "SDB-DOC-9E9C3DBC0BB4B20AF337"
title: "Rust contract: examples/vector/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "examples/vector/src/main.rs"
contract_level: 4
design_path: "examples/vector/src/main.contract.md"
implementation_path: "examples/vector/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9E9C3DBC0BB4B20AF337-813FFB0E44","REQ-9E9C3DBC0BB4B20AF337-6D2BA34116","REQ-9E9C3DBC0BB4B20AF337-R154-01","REQ-9E9C3DBC0BB4B20AF337-R154-02","REQ-9E9C3DBC0BB4B20AF337-R193-01","REQ-9E9C3DBC0BB4B20AF337-R196-01","REQ-9E9C3DBC0BB4B20AF337-R197-01"]
test_ids: ["TEST-9E9C3DBC0BB4B20AF337-A2E94225D0","TEST-9E9C3DBC0BB4B20AF337-FEAEA5B23F","TEST-9E9C3DBC0BB4B20AF337-83E15902D6","TEST-9E9C3DBC0BB4B20AF337-R154-01","TEST-9E9C3DBC0BB4B20AF337-R154-02","TEST-9E9C3DBC0BB4B20AF337-R193-01","TEST-9E9C3DBC0BB4B20AF337-R196-01","TEST-9E9C3DBC0BB4B20AF337-R197-01"]
referenced_requirement_ids: ["F42","F72"]
prior_document_sha256: "a24dd19e6a2cb390dddcd19c98a91187a4c903ed9f2b38f849d43bd2cf03bc3f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f8340f57d4dd2585aaa01562fcec75c9a8ec4e5a4bb5acf47ef4580292dd4a1f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9E9C3DBC0BB4B20AF337-813FFB0E44","REQ-9E9C3DBC0BB4B20AF337-6D2BA34116"],"dependency":["TEST-9E9C3DBC0BB4B20AF337-83E15902D6"],"verification":["TEST-9E9C3DBC0BB4B20AF337-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-9E9C3DBC0BB4B20AF337-R154-01","test":"TEST-9E9C3DBC0BB4B20AF337-R154-01","status":"NotRun"},{"requirement":"REQ-9E9C3DBC0BB4B20AF337-R154-02","test":"TEST-9E9C3DBC0BB4B20AF337-R154-02","status":"NotRun"},{"requirement":"REQ-9E9C3DBC0BB4B20AF337-R193-01","test":"TEST-9E9C3DBC0BB4B20AF337-R193-01","status":"NotRun"},{"requirement":"REQ-9E9C3DBC0BB4B20AF337-R196-01","test":"TEST-9E9C3DBC0BB4B20AF337-R196-01","status":"NotRun"},{"requirement":"REQ-9E9C3DBC0BB4B20AF337-R197-01","test":"TEST-9E9C3DBC0BB4B20AF337-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified vector descriptor, exact metric and stable comparator; approximate mode remains distinct."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"Search/rank, approximate indexes, external embedding/processor and provider authority held."}
approved_design_scopes: ["EXAMPLE-VECTOR-PURE: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/vector/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/vector/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F42](../../../docs/implementation/features/F42.md), [F72](../../../docs/implementation/features/F72.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact scoped vector reference example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Stable tie and compatible model only; approximation labeled rather than default replacement.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Use q=(0,0), ordered identifiers A,B,C with (1,0),(0,1),(2,0). Squared distances 1,1,4 preserve A before B under qualified tie semantics. Equal dimension in an unrelated space is not sufficient for ranking; optional approximate output uses a distinct label.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Exact squared-L2 on query (1,1) with K1=(0,1), K2=(1,0), K3=(2,2), scores 1,1,2. Feed scorer orders K3/K2/K1 and K2/K1/K3, expect typed-key order K1,K2 for TOP 2. Withdraw distance-disclosure permission under otherwise identical request with WITH DISTANCE; no ranked payload should succeed. Label exactness and distance kind explicitly.

## Paired interface R092 · V10

[Integration rule V10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v10) · [Counterpart](../../../tests/integration/model_interoperability.contract.md).

V10 example half: run same exact fixture showing score type Integer and A/B tie under explicit stable ordering. A withheld distance-disclosure right disallows successful WITH DISTANCE response despite admission to see IDs, and mismatch of metric identity does not invoke approximate fallback. Display result under named metric and score authorization only.

## Implementation acceptance R096-TESTS-27

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C27 fixture: separately qualified exact squared-L2 query (1,1), candidates X=(2,1),Y=(1,2),Z=(3,1), distances 1,1,4. Interrupt candidate materialization before required final exhaust proof at TOP 2; cannot claim X/Y complete despite known scores. Positive covered run returns X,Y under declared typed tie key. Emit examined cut, exact profile and no fallback to approximate results.

## End-to-end schedule R102-Q02-1

[Implementation schedule Q02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q02) · [Step 2](../../../crates/samueldb-query/src/language/vector/mod.contract.md#end-to-end-schedule-r102-q02-2) · [Step 3](../../../crates/samueldb-query/src/retrieval.contract.md#end-to-end-schedule-r102-q02-3). Documentary acceptance only; not executed.

Q02 role 1. Use a wholly synthetic fixture for the separately admitted exact SDL-V1 vector example, with q=(0,0), rows a=(3,4) and b=(0,5), authorized stable keys and TOP 1. Mode configuration must be explicit; absent qualified vector profile reports Unsupported rather than enabling one or calling any model/provider outside the fixture. Keep expected output declaration and zero external calls as evidence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R102-Q02-1 bind actual example target, SDL-V1 profile, comparator revision, q=(0,0), TOP 1 and exact independent squared distances 25 for a=(3,4) and b=(0,5). Authorized tie key selects a only in eligible exact profile. Missing comparable cut/tie or zero-external-call witness is Incomplete; unsupported profile cannot enable a model call or display a pretended ranking.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wait for qualified SDL-V1 surface through languages/samueldb-sdl/src/parser/vector_search.rs and exact ranking owned by samueldb-query/src/execution/exact_nearest.rs, with independent typed query, admitted space, score/tie oracle and scope. Only then show bounded result in public example; developer docs consume verified profile identity separately. Missing exact coverage, rank-use or comparator evidence blocks this example, no model call or approximate fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R102-Q02-1: without admitted exact profile, unsupported is expected and no model call occurs. Within eligible profile, TOP 1 over tied exact scores 25 must return a under declared stable comparator; b, approximate fallback or ordinary complete output without coverage is Fail when reached. Missing comparator/cut or explicit activation observation is Incomplete. Keep synthetic vectors and bound role/space evidence; rerun exact same metric/keys under independently matched profile.

## Master clause reconciliation R120 M40-002

[Pinned master clause M40-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2803-L2803) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m40-002). Reviewed-partial; design only, runtime NotRun.

In the explicitly qualified exact squared-L2 demo, use query (0,0) and vectors A=(3,−4), B=(−3,4), C=(−2,−2). Verify independent signed differences then exact squared sums 25,25,8; TOP 2 is C then A under typed A<B tie, not by cosine, encoded order or a guessed sign convention. Incompatible exact component descriptor refuses. Numerical fixture labels ordinary signed arithmetic and does not imply default vector support.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later exact SDL-V1 example, not required for G1-V release. Admit only proven metric, typed stable tie key, exact source coverage and authorized score/rank use; absent eligible profile prints Unsupported without model calls or approximate substitute. Documentary squared-distance examples are independent reference fixtures, never a run or an assurance of general multimodal capability.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use named approved vector query surface bounded by languages/samueldb-language-api/src/surface/vector_search.rs and exact rank semantics of samueldb-query/src/execution/exact_nearest.rs. Independent score table predicts outcomes, never substitutes incomplete provider output or pulls raw hidden vectors. If exact space/tie/coverage or rights unproved, refuse qualified search without model execution, approximate fallback or forcing an index scan.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR03 fixture: qualified squared L2 q=(0,0), a=(3,4), b=(0,5), c=(5,1), TOP 1. Independent scores 25,25,26 choose a under declared typed tie order. Lose last eligible coverage before final release and require no complete list; unrelated same dimensions cannot replace space. Retain metric/space/comparator descriptor, candidate order oracle and exact completeness status. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-018

**Vector wide exact score.**

- **Input and exact expected result:** Later exact SDL-V1 q=(0,0), A=(2^64,1), B=(2^64,0) produce squared distances 2^128+1 and 2^128. TOP 1 B after complete authorized coverage, even where host floats would tie. Independent binomial-square oracle checks exact scores and ranking if distance disclosure authorized.
- **Scope, failure and reviewer evidence:** Under missing required candidate coverage refuse exact completion and never choose approximate neighbor; missing grants or profile unsupported remains distinct from exact result. Retain scope/snapshot, typed distance evidence and candidate-cost counters, not a latency claim. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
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
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9E9C3DBC0BB4B20AF337-813FFB0E44 | 12 | requirement_group |
| REQ-9E9C3DBC0BB4B20AF337-6D2BA34116 | 17 | requirement_group |
| TEST-9E9C3DBC0BB4B20AF337-A2E94225D0 | 22 | evidence_group |
| TEST-9E9C3DBC0BB4B20AF337-FEAEA5B23F | 55 | evidence_group |
| TEST-9E9C3DBC0BB4B20AF337-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/core.md](../../../docs/implementation/crates/core.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Exact squared-L2 on query (1,1) with K1=(0,1), K2=(1,0), K3=(2,2), scores 1,1,2. Feed scorer orders K3/K2/K1 and K2/K1/K3, expect typed-key order K1,K2 for TOP 2. Withdraw distance-disclosure permission under otherwise identical request with WITH DISTANCE; no ranked payload should succeed. Label exactness and distance kind explicitly. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-9E9C3DBC0BB4B20AF337-813FFB0E44, REQ-9E9C3DBC0BB4B20AF337-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use named approved vector query surface bounded by languages/samueldb-language-api/src/surface/vector_search.rs and exact rank semantics of samueldb-query/src/execution/exact_nearest.rs. Independent score table predicts outcomes, never substitutes incomplete provider output or pulls raw hidden vectors. If exact space/tie/coverage or rights unproved, refuse qualified search without model execution, approximate fallback or forcing an index scan.; existing IDs TEST-9E9C3DBC0BB4B20AF337-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: R102-Q02-1: without admitted exact profile, unsupported is expected and no model call occurs. Within eligible profile, TOP 1 over tied exact scores 25 must return a under declared stable comparator; b, approximate fallback or ordinary complete output without coverage is Fail when reached. Missing comparator/cut or explicit activation observation is Incomplete. Keep synthetic vectors and bound role/space evidence; rerun exact same metric/keys under independently matched profile. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R134; L96: WR03 fixture: qualified squared L2 q=(0,0), a=(3,4), b=(0,5), c=(5,1), TOP 1. Independent scores 25,25,26 choose a under declared typed tie order. Lose last eligible coverage before final release and require no complete list; unrelated same dimensions cannot replace space. Retain metric/space/comparator descriptor, candidate order oracle and exact completeness status. NotRun.; existing IDs TEST-9E9C3DBC0BB4B20AF337-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9E9C3DBC0BB4B20AF337-813FFB0E44, REQ-9E9C3DBC0BB4B20AF337-6D2BA34116 and existing verification identifiers TEST-9E9C3DBC0BB4B20AF337-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic bound vector space, metric, scope and top-k → qualified exact rank demonstration.

Controlling and related design paths: [exact_nearest.contract.md](../../../crates/samueldb-query/src/execution/exact_nearest.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-9E9C3DBC0BB4B20AF337-R154-01.** MUST preserve exact squared-L2 ties under declared stable comparator and traversal permutation

**TEST-9E9C3DBC0BB4B20AF337-R154-01 (NotRun; verifies REQ-9E9C3DBC0BB4B20AF337-R154-01).** NotRun: For q=(1,1), K1=(0,1), K2=(1,0), K3=(2,2), both traversal permutations return K1,K2 with scores 1,1 under TOP 2.

**REQ-9E9C3DBC0BB4B20AF337-R154-02.** MUST refuse exact result when disclosure, provider cover or required profile is absent without approximation or model call

**TEST-9E9C3DBC0BB4B20AF337-R154-02 (NotRun; verifies REQ-9E9C3DBC0BB4B20AF337-R154-02).** NotRun: Withdraw distance grant from otherwise equal WITH DISTANCE fixture; no successful ranked payload, no model or ANN substitute.

### Applicability and remaining decisions

Synthetic exact reference only; no profile activation or real embeddings/model execution.

**Open before D4:** Independent score table and actual permission/cover observers remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use only the selected exact metric/profile; display metric descriptor and model identity beside result. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F42.md](../../../docs/implementation/features/F42.md) · [F72.md](../../../docs/implementation/features/F72.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [model_interoperability.contract.md](../../../tests/integration/model_interoperability.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md).

**REQ-9E9C3DBC0BB4B20AF337-R193-01.** Tied scores MUST use the selected deterministic ID order, never provider arrival order.

**TEST-9E9C3DBC0BB4B20AF337-R193-01 (NotRun; verifies REQ-9E9C3DBC0BB4B20AF337-R193-01).** Under exact squared Euclidean metric with query (0,0), vectors IDs 2:(-1,0), 1:(1,0), 3:(2,0) all same model: exact scores 1,1,4, ties ordered by contracted ID rule. Give incompatible model vector with same coordinates and require selection refusal/exclusion according to admitted request rather than treating it comparable. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified vector descriptor, exact metric and stable comparator; approximate mode remains distinct..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Use approved public Model exact vector pair metric only; construct exact Integer components via existing Types/Numeric public checked constructors and supply existing typed operation seam and Resource grant. Model owns descriptor/score, no direct Numeric edge in owner itself. No embedding inference/search/top-k or approximate fallback; a positive pair score is not a ranked nearest-neighbor result. New explicit isolated synthetic example package samueldb-example-vector, existing binary vector at src/main.rs only. Native x86_64-unknown-linux-gnu edition2021 resolver2, default-off example selector model-vec1-l2-pure; exact normal edges model/model-vec1-l2-pure, types/g1-v, numeric/g1-v, resource/g1-v, error/g1-v; existing approved Model selected library closure only, all other owner edges inherit existing g1-v defaults-off, no dev/build/external/new targets or product reverse reachability. No real provider initialization, only public exact selected fixture façade. Build actual selected graph and exact inputs separately after approval.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-model/Cargo.toml.contract.md) · [metric.contract.md](../../../crates/samueldb-model/src/vector/metric.contract.md) · [lib.contract.md](../../../crates/samueldb-model/src/lib.contract.md).

**REQ-9E9C3DBC0BB4B20AF337-R196-01.** Exact pair metric example MUST preserve descriptor identity and compute full squared distance without machine-float narrowing or partial score.

**TEST-9E9C3DBC0BB4B20AF337-R196-01 (NotRun; verifies REQ-9E9C3DBC0BB4B20AF337-R196-01).** NotRun: shared space/version/dimension and axes; a=[9007199254740993,-1], b=[9007199254740992,3]; exact score (1)^2+(-4)^2=17. Mismatched model identity refuses even equal coordinates; budget stop after first term cannot output 1 as complete score. Compare independent exact arithmetic and complete grant/custody trace.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** Search/rank, approximate indexes, external embedding/processor and provider authority held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion examples/vector/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): EXAMPLE-VECTOR-PURE. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9E9C3DBC0BB4B20AF337-R197-01.** Preserve exact approved role examples/vector/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-9E9C3DBC0BB4B20AF337-R197-01 (NotRun; verifies REQ-9E9C3DBC0BB4B20AF337-R197-01).** RV197-APPROVAL: compare exact examples/vector/src/main.contract.md membership and scope EXAMPLE-VECTOR-PURE with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Actual reviewed host context and original typed vector pair API for wide Integer L2=17, exact literal score, shape/provenance mismatch and cancellation refusal; release checked owned values. No ANN or provider.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
