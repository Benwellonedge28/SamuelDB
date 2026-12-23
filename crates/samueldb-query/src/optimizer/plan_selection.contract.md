---
document_id: "SDB-DOC-44A0F18DBA9E3D80087F"
title: "Rust contract: crates/samueldb-query/src/optimizer/plan_selection.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/optimizer/plan_selection.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/optimizer/plan_selection.contract.md"
implementation_path: "crates/samueldb-query/src/optimizer/plan_selection.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-44A0F18DBA9E3D80087F-813FFB0E44","REQ-44A0F18DBA9E3D80087F-6D2BA34116","REQ-44A0F18DBA9E3D80087F-R152-01","REQ-44A0F18DBA9E3D80087F-R152-02","REQ-44A0F18DBA9E3D80087F-R188-01","REQ-44A0F18DBA9E3D80087F-R193-01","REQ-44A0F18DBA9E3D80087F-R196-01","REQ-44A0F18DBA9E3D80087F-R197-01"]
test_ids: ["TEST-44A0F18DBA9E3D80087F-A2E94225D0","TEST-44A0F18DBA9E3D80087F-F1B43DFE62","TEST-44A0F18DBA9E3D80087F-FB90353C69","TEST-44A0F18DBA9E3D80087F-R152-01","TEST-44A0F18DBA9E3D80087F-R152-02","TEST-44A0F18DBA9E3D80087F-R188-01","TEST-44A0F18DBA9E3D80087F-R193-01","TEST-44A0F18DBA9E3D80087F-R196-01","TEST-44A0F18DBA9E3D80087F-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P099"]
prior_document_sha256: "d5a9482cfa03b900aa35fb911fbfe9fd1d0e2f6451483e6572fba6ad6346967a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9bfc91a8c83610222f0cb54f9abe09db20681ecd6545ca06dd8b9c505f0617bb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-44A0F18DBA9E3D80087F-813FFB0E44","REQ-44A0F18DBA9E3D80087F-6D2BA34116"],"dependency":["TEST-44A0F18DBA9E3D80087F-FB90353C69"],"verification":["TEST-44A0F18DBA9E3D80087F-FB90353C69"]}}
paired_requirement_tests: [{"requirement":"REQ-44A0F18DBA9E3D80087F-R152-01","test":"TEST-44A0F18DBA9E3D80087F-R152-01","status":"NotRun"},{"requirement":"REQ-44A0F18DBA9E3D80087F-R152-02","test":"TEST-44A0F18DBA9E3D80087F-R152-02","status":"NotRun"},{"requirement":"REQ-44A0F18DBA9E3D80087F-R188-01","test":"TEST-44A0F18DBA9E3D80087F-R188-01","status":"NotRun"},{"requirement":"REQ-44A0F18DBA9E3D80087F-R193-01","test":"TEST-44A0F18DBA9E3D80087F-R193-01","status":"NotRun"},{"requirement":"REQ-44A0F18DBA9E3D80087F-R196-01","test":"TEST-44A0F18DBA9E3D80087F-R196-01","status":"NotRun"},{"requirement":"REQ-44A0F18DBA9E3D80087F-R197-01","test":"TEST-44A0F18DBA9E3D80087F-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"P079 cost comparator/tie order and approved physical candidates"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-OPT1-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/optimizer/plan_selection.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/optimizer/plan_selection.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped physical alternatives, budget and qualified evidence → selected plan with deterministic decision rationale.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Discard incompatible alternatives before comparing scoped estimated costs and never promote approximations on an exact request.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Excluded or stale candidates fall back to qualified alternatives, not altered guarantees or raw hidden stats.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A faster ANN alternative is ineligible for an exact vector request even when the selected reference exceeds the optimistic estimate.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## JPAR1 exact parallel equijoin (R065)

Require explicit JPAR1 request/negotiation, eligible single equikey, source validation envelope and matching equality projection, same-cut authority, stable authorized ordering, total remaining expressions, and bounded resource plan. Refuse implicit nested-loop replacement (eager validation can see failures beyond a reference LIMIT). Without evidence retain authorized reference or refuse before workers start; integrity failure after admission is not a fallback trigger.

## Commit-aligned online index cutover (R070)

Physical template may remember a descriptor but supplies no live lease. After old generation drops admission, qualify a new exact index or authorized scan only at the same read cut, before output. Pre-W query does not read through a replacement that lacks that history.

## Complete federated observations (R074)

Exact federated plan identity includes source semantic epoch and explicit qualified completion proof class per required source. A candidate-superset proof and local refinement cannot compensate for unavailable coverage. Any alternate request requires its own egress admission, not optimizer cost preference.

## Exact-cut materialized view selection (R075)

A view replacement plan must witness exact matching source scope/cut, view definition and compatible projection/comparator/policy. Cached plans do not hold reference pins; a later frontier or metric does not prove eligibility. When missing, replan only to qualified reference at the original cut before release.

## Query semantics and completion (R080)

Cost only eligible plans; distinguish semantic mismatch, retired index generation and missing provider qualification. If a cheap index retired, try the qualified same-cut scan before output or refuse without minting a newer snapshot.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-228](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-228).

Cost a materialized analytics candidate only after verifying same cut, group identity, precision semantics and authorization as the requested reference. A faster float-sum view cannot replace exact Integer SUM; keep qualified original reference or refuse without changing the requested arithmetic.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundSemanticPlan, eligible alternatives and matched CostCohort; output selected qualified variant or reference/refusal. Compute eligibility first, compare typed costs only among eligible alternatives, use stable tie ordering when admitted, and retain no live lease in cached template. Fixture: faster stale index loses to slower same-cut scan; unavailable exact alternatives do not yield approximate plan because it is the only one rated.

## Paired interface R089 · Q09

[Integration rule Q09](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q09) · [Counterpart](../../../../crates/samueldb-query/src/optimizer/cost.contract.md).

Q09 · Consumer of optimizer/cost. Independently verify eligibility prior to requesting/using cost; require matching descriptor/cut and cohort for an ordinary comparison, apply deterministic decision only among qualified options, retain reference when evidence is insufficient. Fixture: a cheaper candidate with stale index does not beat the reference, even if cost is numerically lower.

## Implementation acceptance R096-QUERY-18

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C18 valid cheaper plan loses on required capability. Among eligible exact alternatives, matching cheaper index may win while fixture preserves reference output order and duplicate parity. Hold estimate fixed but remove comparator/coverage qualifier; ineligible candidate loses before cost ranking, use exact reference or refuse. Record decision rationale privately distinguishing proof-class refusal from cost selection, never expose hidden names.

## End-to-end schedule R098-Q08-3

[Implementation schedule Q08](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q08) · [Step 1](../../../../crates/samueldb-index-api/src/index_descriptor.contract.md#end-to-end-schedule-r098-q08-1) · [Step 2](../../../../crates/samueldb-index-api/src/index_scan.contract.md#end-to-end-schedule-r098-q08-2). Documentary acceptance only; not executed.

Q08/3 no stale template lease. Cached g1 template carries no live admission. After exact owner activation g2, recheck initial cut and scope, choose separately qualified original-cut reference if neither index eligible; otherwise explicit refusal. Reader previously admitted under g1 consumes its original lease, not a template-granted latest view. Capture manifest/decision and current acquired pin separately; cleanup never conflates planning metadata with retained index ownership.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Capture original cut and explicit acquired lease separately from cached template and evaluated cost. Independently enumerate eligible alternatives at W−1 before/after g2 cutover; original pin may retain g1 while new attempt needs same-cut qualified source. A cheap stale candidate chosen without proof or read silently retargeted to cut W blocks signoff; retain scope-safe rationale and lease release observations.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume qualified semantic eligibility from query, same-cut candidate evidence from existing index/read abstractions and local matched estimates. Compare cost only after exact rule/proof checks, recording result as inert decision rationale rather than executable authority. Cached templates never retain or mint lease; if no qualified alternative can serve original scope use only independently authorized reference or explicit refusal, never relax comparator or permission.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

For already eligible same-cut exact alternatives compare matched cost and choose a scoped candidate proposal subject to later lease validation. A stale generation or missing comparator parity is ineligible regardless of cost; release its scratch or provisional lease, retain independently qualified reference or refuse. Retry only after fresh same-cut qualification, never retarget newest cut or silently approximate.

## Master clause reconciliation R119 M17-019

[Pinned master clause M17-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L929-L929) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m17-019). Reviewed-partial; design only, runtime NotRun.

Adaptive suggested plan enters selection as non-authorizing template with frozen dependency tags. Query independently checks comparator, semantic effects, source cover and same-cut grant before using cost evidence. Faster plan with possible false-negative predicate pruning remains ineligible and safe same-cut reference or refusal prevails.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later scoped optional plan choice, no prerequisite for G1-V primary typed reference execution. Require exact proof of eligible order/coverage/cut and matched comparison corpus; adaptation/refinement must not change semantic mode. While gated deterministic reference remains or typed refusal, no latest-cut switch, ANN substitute or caching runtime lease in template.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use authorized typed reference plan, exact scoped candidate descriptors, resource estimate and query-local equivalence evidence—no direct adaptive or concrete provider edge to bypass admission. Query optimizer selects inert eligible candidate; owner obtains actual same-cut lease independently. Invalid semantic/parity evidence keeps authorized reference or refuses, not cheaper incompatible plan or provider/lease authority from template.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later separately qualified optimizer verification compares exact authorized same-cut reference with an admitted alternative; freeze ordered/multiset semantics, measured cost cohorts and generation eligibility. Inject cheaper stale index returning the same visible prefix; independent authority oracle must still exclude it before ranking. Capture actual selected role and released/retained leases, with no automatic approximate/default substitution or implied G1-V dependency.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L107: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L83: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L53: Implementation handoff R086 | Review section |
| Concurrency | L27: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L8: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L89: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L101: Release qualification relevance R124 | Review section |
| Observability | L77: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Commit-aligned online index cutover (R070) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-44A0F18DBA9E3D80087F-813FFB0E44 | 12 | requirement_group |
| REQ-44A0F18DBA9E3D80087F-6D2BA34116 | 17 | requirement_group |
| TEST-44A0F18DBA9E3D80087F-A2E94225D0 | 22 | evidence_group |
| TEST-44A0F18DBA9E3D80087F-F1B43DFE62 | 77 | evidence_group |
| TEST-44A0F18DBA9E3D80087F-FB90353C69 | 113 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L54–59, Implementation handoff R086; L58: Input BoundSemanticPlan, eligible alternatives and matched CostCohort; output selected qualified variant or reference/refusal. Compute eligibility first, compare typed costs only among eligible alternatives, use stable tie ordering when admitted, and retain no live lease in cached template. Fixture: faster stale index loses to slower same-cut scan; unavailable exact alternatives do not yield approximate plan because it is the only one rated. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Discard incompatible alternatives before comparing scoped estimated costs and never promote approximations on an exact request.; existing IDs REQ-44A0F18DBA9E3D80087F-813FFB0E44, REQ-44A0F18DBA9E3D80087F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L108–113, Dependency and authority boundary R127; L112: Use authorized typed reference plan, exact scoped candidate descriptors, resource estimate and query-local equivalence evidence—no direct adaptive or concrete provider edge to bypass admission. Query optimizer selects inert eligible candidate; owner obtains actual same-cut lease independently. Invalid semantic/parity evidence keeps authorized reference or refuses, not cheaper incompatible plan or provider/lease authority from template.; existing IDs TEST-44A0F18DBA9E3D80087F-FB90353C69 | Review applicability and completeness |
| Failure/recovery | L90–95, Failure decisions R113; L94: For already eligible same-cut exact alternatives compare matched cost and choose a scoped candidate proposal subject to later lease validation. A stale generation or missing comparator parity is ineligible regardless of cost; release its scratch or provisional lease, retain independently qualified reference or refuse. Retry only after fresh same-cut qualification, never retarget newest cut or silently approximate. | Review applicability and completeness |
| Acceptance evidence | L114–120, Implementation evidence packet R131; L118: Later separately qualified optimizer verification compares exact authorized same-cut reference with an admitted alternative; freeze ordered/multiset semantics, measured cost cohorts and generation eligibility. Inject cheaper stale index returning the same visible prefix; independent authority oracle must still exclude it before ranking. Capture actual selected role and released/retained leases, with no automatic approximate/default substitution or implied G1-V dependency.; existing IDs TEST-44A0F18DBA9E3D80087F-FB90353C69 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-44A0F18DBA9E3D80087F-813FFB0E44, REQ-44A0F18DBA9E3D80087F-6D2BA34116 and existing verification identifiers TEST-44A0F18DBA9E3D80087F-FB90353C69 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Query's optimizer consumes scoped alternatives and eligibility evidence; it discards those whose qualified semantics, cut, resource plan or provider coverage do not satisfy the requested profile before cost comparison, then reports a deterministic eligible selection. Stored templates are not live leases.

Related controlling paths: [query.md](../../../../docs/implementation/crates/query.md) · [exact_nearest.contract.md](../execution/exact_nearest.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md).


**REQ-44A0F18DBA9E3D80087F-R152-01.** MUST exclude an unqualified approximate candidate before comparing costs for an exact vector request; favorable estimated cost cannot relax coverage or comparator semantics.

**TEST-44A0F18DBA9E3D80087F-R152-01 (NotRun; verifies REQ-44A0F18DBA9E3D80087F-R152-01).** NotRun: present a 1-unit ANN estimate without exact cover and an eligible 50-unit reference to the same exact request. Assert only the reference remains eligible, with a sanitized exclusion reason and no hidden row statistics exposed.

**REQ-44A0F18DBA9E3D80087F-R152-02.** MUST treat missing pre-admission eligibility and post-admission integrity failure differently; absence may select the qualified reference or refuse, but detected integrity failure after admission cannot become a silent fallback.

**TEST-44A0F18DBA9E3D80087F-R152-02 (NotRun; verifies REQ-44A0F18DBA9E3D80087F-R152-02).** NotRun: compare a JPAR1 candidate lacking the matching equality projection before workers start against a qualified admitted JPAR1 candidate whose integrity fails after admission. Assert reference/refusal in the first schedule and explicit integrity failure plus worker cleanup in the second, never a successful replacement result.

**Applicability:** Applies to optimizer alternative selection, not provider implementation or authorization issuance. JPAR1 remains opt-in; a candidate's cost or remembered generation does not supply a current lease.

**Open before D4:** Executable parity oracle, independent resource accounting, equality projection and stale-generation qualification evidence remain NotRun.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

Keep adaptive/alternative plan selection unavailable for this candidate reference cell, even if a future index appears to have compatible key ordering. Comparator, full original coverage, tie identity and resource/terminal scopes must be qualified in a separate profile before any alternative is admitted. No automatic substitution after a comparison or allocation refusal, and no LIMIT optimization inferred from the old SQL0 syntax.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [physical_plan.contract.md](../physical_plan.contract.md) · [sort.contract.md](../execution/sort.contract.md).

**REQ-44A0F18DBA9E3D80087F-R188-01.** Optimizer MUST NOT change the proposed reference route or turn refusal into success by selecting another plan.

**TEST-44A0F18DBA9E3D80087F-R188-01 (NotRun; verifies REQ-44A0F18DBA9E3D80087F-R188-01).** O-26: provide a cost-favored index and later deny scratch; use only reference eligibility and preserve refusal instead of switching to index or spill.


## Revision 193 — Remaining source-companion contract reconciliation

Filter alternatives first for exactness, policy, coverage and profile eligibility. Rank only comparable cost evidence using declared tie order; fall back solely to qualified reference, never cheaper incompatible path. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [F17.md](../../../../docs/implementation/features/F17.md) · [F59.md](../../../../docs/implementation/features/F59.md) · [F62.md](../../../../docs/implementation/features/F62.md) · [F66.md](../../../../docs/implementation/features/F66.md).

**REQ-44A0F18DBA9E3D80087F-R193-01.** Filter alternatives first for exactness, policy, coverage and profile eligibility; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-44A0F18DBA9E3D80087F-R193-01 (NotRun; verifies REQ-44A0F18DBA9E3D80087F-R193-01).** ANN candidate estimated cheaper than exact scan is ineligible on exact request; unknown costs do not override exact reference qualification.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** P079 cost comparator/tie order and approved physical candidates.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-OPT1-fixture: Filter by exact semantic and authorization coverage first, choose minimum comparable Integer cost and stable canonical alternative identity tie. Only independently eligible designated reference may fallback for incomparable estimates.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [262-p079-explainable-optimizer.md](../../../../docs/implementation/262-p079-explainable-optimizer.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [statistics.contract.md](statistics.contract.md) · [cost.contract.md](cost.contract.md) · [rules.contract.md](rules.contract.md) · [mod.contract.md](mod.contract.md) · [explain.contract.md](../explain.contract.md).

**REQ-44A0F18DBA9E3D80087F-R196-01.** This optimizer/plan_selection role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-44A0F18DBA9E3D80087F-R196-01 (NotRun; verifies REQ-44A0F18DBA9E3D80087F-R196-01).** A100 exact, B20 approximate excluded, C/D30 exact choose smaller canonical C; changed cohort chooses admitted A or refusal. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/optimizer/plan_selection.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-OPT1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-44A0F18DBA9E3D80087F-R197-01.** Preserve exact approved role crates/samueldb-query/src/optimizer/plan_selection.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-44A0F18DBA9E3D80087F-R197-01 (NotRun; verifies REQ-44A0F18DBA9E3D80087F-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/optimizer/plan_selection.contract.md membership and scope QUERY-OPT1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-44A0F18DBA9E3D80087F-R236-01.** Complete eligible semantic roles, exact minimum comparable cost, canonical alternative ID tie, qualified designated reference fallback only when unknown costs prevent comparison. Existing actual provider, authorization and release scopes held independently.

**TEST-44A0F18DBA9E3D80087F-R236-01 (NotRun in design; verifies REQ-44A0F18DBA9E3D80087F-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
