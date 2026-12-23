---
document_id: "SDB-DOC-0E6DE2771760FDDA9CAA"
title: "Rust contract: crates/samueldb-query/src/optimizer/cost.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/optimizer/cost.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/optimizer/cost.contract.md"
implementation_path: "crates/samueldb-query/src/optimizer/cost.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0E6DE2771760FDDA9CAA-813FFB0E44","REQ-0E6DE2771760FDDA9CAA-6D2BA34116","REQ-0E6DE2771760FDDA9CAA-R153-01","REQ-0E6DE2771760FDDA9CAA-R153-02","REQ-0E6DE2771760FDDA9CAA-R193-01","REQ-0E6DE2771760FDDA9CAA-R196-01","REQ-0E6DE2771760FDDA9CAA-R197-01"]
test_ids: ["TEST-0E6DE2771760FDDA9CAA-A2E94225D0","TEST-0E6DE2771760FDDA9CAA-FEAEA5B23F","TEST-0E6DE2771760FDDA9CAA-83E15902D6","TEST-0E6DE2771760FDDA9CAA-R153-01","TEST-0E6DE2771760FDDA9CAA-R153-02","TEST-0E6DE2771760FDDA9CAA-R193-01","TEST-0E6DE2771760FDDA9CAA-R196-01","TEST-0E6DE2771760FDDA9CAA-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "c5fd203a0ca67344412ad822817d426e1eea8bcc1ddefd0145fa7f403c649c2c"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e90acc4a9f232d87ee27ce00ffbadbb696d6edcada9142019c26c2124ad34bee"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0E6DE2771760FDDA9CAA-813FFB0E44","REQ-0E6DE2771760FDDA9CAA-6D2BA34116"],"dependency":["TEST-0E6DE2771760FDDA9CAA-83E15902D6"],"verification":["TEST-0E6DE2771760FDDA9CAA-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-0E6DE2771760FDDA9CAA-R153-01","test":"TEST-0E6DE2771760FDDA9CAA-R153-01","status":"NotRun"},{"requirement":"REQ-0E6DE2771760FDDA9CAA-R153-02","test":"TEST-0E6DE2771760FDDA9CAA-R153-02","status":"NotRun"},{"requirement":"REQ-0E6DE2771760FDDA9CAA-R193-01","test":"TEST-0E6DE2771760FDDA9CAA-R193-01","status":"NotRun"},{"requirement":"REQ-0E6DE2771760FDDA9CAA-R196-01","test":"TEST-0E6DE2771760FDDA9CAA-R196-01","status":"NotRun"},{"requirement":"REQ-0E6DE2771760FDDA9CAA-R197-01","test":"TEST-0E6DE2771760FDDA9CAA-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified cost dimensions, model/cohort and overflow/resource policy"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-OPT1-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/optimizer/cost.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/optimizer/cost.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped comparable metrics and already eligible candidate identities → estimate, qualified observed cost, or Unknown.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Label cost basis and cohort explicitly; do not choose, execute, actuate, or grant rollback authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence or PolicyDenied; preserve prior runtime

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Input trend with uncertain samples cannot rewrite storage/permission policy
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Cost comparison between distinct workload/runtime profiles is advisory only unless cohort prerequisites match. Include failed or canceled execution work and charge true peak buffers, avoid choosing plans based on retrospectively sampled successes only.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ComparableCohort and already eligible alternatives; output bounded estimates or Unknown. Match workload shape, resource class and equivalent failure semantics before comparing, and distinguish estimate from observed cost. Release estimator reservations on missing evidence. Fixture: two matched treatments may be ordered by measured cost; missing canceled runs cannot turn an unmatched treatment into a certified win.

## Paired interface R089 · Q09

[Integration rule Q09](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q09) · [Counterpart](../../../../crates/samueldb-query/src/optimizer/plan_selection.contract.md).

Q09 · Producer for plan_selection. Return typed estimate/observed statistic/Unknown for already eligible alternatives inside the frozen comparable cohort. No recommendation activation or rollback authority is produced. Fixture: measured lower cost under different semantic context is Unknown/noncomparable for this choice, not eligible promotion evidence.

## Implementation acceptance R097-QUERY-24

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D24 matched speed is evidence not eligibility. Under identical admitted semantic plan basis compare A and B with complete matched measurements and frozen resource profile; cost layer may rank estimates. Remove one mandatory treatment measurement or change durability profile in B control; mark unknown/noncomparable rather than declare cheaper. No cost producer emits release or activation witness.

## End-to-end schedule R101-Q08-2

[Implementation schedule Q08](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q08) · [Step 1](../../../../crates/samueldb-query/src/optimizer/statistics.contract.md#end-to-end-schedule-r101-q08-1) · [Step 3](../../../../crates/samueldb-query/src/explain.contract.md#end-to-end-schedule-r101-q08-3). Documentary acceptance only; not executed.

Q08 role 2. Compare only independently eligible exact alternatives under like resource/cohort semantics; legitimate approximate estimate influences cost but never semantic qualification. Control unmatched/stale sample must not produce a decisive cost advantage or promote stale index; use admissible reference decision or Unknown cost. Keep estimate provenance on decision.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Collect exact cohort identity, admitted eligible alternatives, completeness/outcome population and typed cost label. Recompute declared score independently over complete matched fixture counters, with stale and missing canceled-run controls. Cost-only promotion of semantically ineligible path, treating missing observation as zero, or reporting a winner from unmatched distributions fails signoff, even when selected row projections appear equal.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive only semantically eligible candidate identities and matched authorized cost-cohort evidence from query boundary, not direct telemetry/backend or adaptive inputs. Compute scoped comparable estimates privately and return estimates/Unknown to selection; never mint eligibility, activation or new provider rights. Missing comparable failure/budget history refuses ranking or retains reference preference under existing rules, not heuristic approximate fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Comparable matched outcomes among already eligible exact variants can yield bounded ranking evidence. Stale comparator, incomplete cohort or unmatched durability/work envelope produces Unknown/noncomparable, not inferred cheaper plan; discard private cost scratch. Retry only refreshed complete matched evidence at same admitted semantics, or use independently qualified reference/inability result; no cost-driven authority or activation expansion.

## Master clause reconciliation R117 M17-006

[Pinned master clause M17-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L913-L913) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m17-006). Reviewed-partial; design only, runtime NotRun.

Tag each cost component as model estimate or scoped observation and give it a comparable unit/context, separately from candidate eligibility. Do not combine aggregate latencies from different result caps or incomplete output modes into a single matched comparison. A low partial-result cost cannot beat a high complete exact result cost as though they produce the same operation.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional costing over independently qualified query variants, not G1-V deterministic reference. Require matched cohort units/outcomes/failure populations and independent verification costs don't affect semantic eligibility. While evidence incomplete retain existing qualified reference or refusal; report Unknown rather than fastest despite absent data and never approve activation from cost.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Keep cost layer behind allowed query/internal plan and resource interfaces; scoped samples are injected and cannot justify a reverse query-to-adaptive/observability backend edge. Optimizer costs eligible templates but does not own actuation or catalog changes. Missing matched evidence yields Unknown or keeps eligible reference, rather than opening independent telemetry/provider access or approving a plan by numerical speed.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Under independently eligible alternatives A/B, fix identical scope, original cut, ruler, run counts and resource budget; synthetic complete matched cohort reports declared work units A=[5,7],B=[3,5]. Independent mean oracle ranks B on that metric only. Control remove B's required failure/cancel measurement or alter durability basis; no decisive matched advantage. Review artifact retains modeled versus observed label, cohort qualification and unchanged semantic selection gates, not a production speed claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L83: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0E6DE2771760FDDA9CAA-813FFB0E44 | 12 | requirement_group |
| REQ-0E6DE2771760FDDA9CAA-6D2BA34116 | 17 | requirement_group |
| TEST-0E6DE2771760FDDA9CAA-A2E94225D0 | 22 | evidence_group |
| TEST-0E6DE2771760FDDA9CAA-FEAEA5B23F | 55 | evidence_group |
| TEST-0E6DE2771760FDDA9CAA-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input ComparableCohort and already eligible alternatives; output bounded estimates or Unknown. Match workload shape, resource class and equivalent failure semantics before comparing, and distinguish estimate from observed cost. Release estimator reservations on missing evidence. Fixture: two matched treatments may be ordered by measured cost; missing canceled runs cannot turn an unmatched treatment into a certified win. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Label cost basis and cohort explicitly; do not choose, execute, actuate, or grant rollback authority.; existing IDs REQ-0E6DE2771760FDDA9CAA-813FFB0E44, REQ-0E6DE2771760FDDA9CAA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: Keep cost layer behind allowed query/internal plan and resource interfaces; scoped samples are injected and cannot justify a reverse query-to-adaptive/observability backend edge. Optimizer costs eligible templates but does not own actuation or catalog changes. Missing matched evidence yields Unknown or keeps eligible reference, rather than opening independent telemetry/provider access or approving a plan by numerical speed.; existing IDs TEST-0E6DE2771760FDDA9CAA-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Comparable matched outcomes among already eligible exact variants can yield bounded ranking evidence. Stale comparator, incomplete cohort or unmatched durability/work envelope produces Unknown/noncomparable, not inferred cheaper plan; discard private cost scratch. Retry only refreshed complete matched evidence at same admitted semantics, or use independently qualified reference/inability result; no cost-driven authority or activation expansion. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Under independently eligible alternatives A/B, fix identical scope, original cut, ruler, run counts and resource budget; synthetic complete matched cohort reports declared work units A=[5,7],B=[3,5]. Independent mean oracle ranks B on that metric only. Control remove B's required failure/cancel measurement or alter durability basis; no decisive matched advantage. Review artifact retains modeled versus observed label, cohort qualification and unchanged semantic selection gates, not a production s […]; existing IDs TEST-0E6DE2771760FDDA9CAA-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0E6DE2771760FDDA9CAA-813FFB0E44, REQ-0E6DE2771760FDDA9CAA-6D2BA34116 and existing verification identifiers TEST-0E6DE2771760FDDA9CAA-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Comparable scoped eligible-candidate metrics → labeled estimate, observation or Unknown.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [statistics.contract.md](statistics.contract.md) · [plan_selection.contract.md](plan_selection.contract.md).

### Normative behaviour and paired acceptance

**REQ-0E6DE2771760FDDA9CAA-R153-01.** MUST compare costs only within qualified cohort and basis

**TEST-0E6DE2771760FDDA9CAA-R153-01 (NotRun; verifies REQ-0E6DE2771760FDDA9CAA-R153-01).** NotRun: Compare a stale measurement from different cut and fresh estimate; assert unmatched cohort not ranked as observed comparable.

**REQ-0E6DE2771760FDDA9CAA-R153-02.** MUST return explicit Unknown/InsufficientEvidence when observations unavailable rather than false zero

**TEST-0E6DE2771760FDDA9CAA-R153-02 (NotRun; verifies REQ-0E6DE2771760FDDA9CAA-R153-02).** NotRun: Provide absent authorized cost sample; verify no zero cost and no automatic plan choice.

### Applicability and remaining decisions

Cost evaluator only; plan selection and actuator remain other owners.

**Open before D4:** Cost reproducibility and metadata privacy tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Tag every estimate with candidate identity, comparison cohort, units, model version and evidence cut. Reject comparison when any required cost dimension is incomparable; no numeric sentinel for unknown. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [F17.md](../../../../docs/implementation/features/F17.md) · [F59.md](../../../../docs/implementation/features/F59.md) · [F62.md](../../../../docs/implementation/features/F62.md) · [F66.md](../../../../docs/implementation/features/F66.md).

**REQ-0E6DE2771760FDDA9CAA-R193-01.** Tag every estimate with candidate identity, comparison cohort, units, model version and evidence cut; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-0E6DE2771760FDDA9CAA-R193-01 (NotRun; verifies REQ-0E6DE2771760FDDA9CAA-R193-01).** Plan A has measured latency and plan B only unsupported estimate units; cannot order by pretending unknown = 0.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified cost dimensions, model/cohort and overflow/resource policy.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-OPT1-fixture: Compare supplied exact nonnegative Integer work-unit estimates only in same qualified cost version/cohort; unknown/negative/incomparable cannot become zero or measured time.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [262-p079-explainable-optimizer.md](../../../../docs/implementation/262-p079-explainable-optimizer.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [statistics.contract.md](statistics.contract.md) · [rules.contract.md](rules.contract.md) · [plan_selection.contract.md](plan_selection.contract.md) · [mod.contract.md](mod.contract.md) · [explain.contract.md](../explain.contract.md).

**REQ-0E6DE2771760FDDA9CAA-R196-01.** This optimizer/cost role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-0E6DE2771760FDDA9CAA-R196-01 (NotRun; verifies REQ-0E6DE2771760FDDA9CAA-R196-01).** Cost20 and cost100 same units compare 20<100; unknown units or negative estimate refuses comparator. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/optimizer/cost.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-OPT1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0E6DE2771760FDDA9CAA-R197-01.** Preserve exact approved role crates/samueldb-query/src/optimizer/cost.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0E6DE2771760FDDA9CAA-R197-01 (NotRun; verifies REQ-0E6DE2771760FDDA9CAA-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/optimizer/cost.contract.md membership and scope QUERY-OPT1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-0E6DE2771760FDDA9CAA-R236-01.** Nonnegative exact arbitrary Integer work estimates; matching model/version/cohort only, unknown remains unknown. Existing actual provider, authorization and release scopes held independently.

**TEST-0E6DE2771760FDDA9CAA-R236-01 (NotRun in design; verifies REQ-0E6DE2771760FDDA9CAA-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
