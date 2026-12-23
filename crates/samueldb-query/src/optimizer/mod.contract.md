---
document_id: "SDB-DOC-EF880E4DD39FBB7F6C46"
title: "Rust contract: crates/samueldb-query/src/optimizer/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/optimizer/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/optimizer/mod.contract.md"
implementation_path: "crates/samueldb-query/src/optimizer/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EF880E4DD39FBB7F6C46-813FFB0E44","REQ-EF880E4DD39FBB7F6C46-6D2BA34116","REQ-EF880E4DD39FBB7F6C46-R153-01","REQ-EF880E4DD39FBB7F6C46-R153-02","REQ-EF880E4DD39FBB7F6C46-R193-01","REQ-EF880E4DD39FBB7F6C46-R196-01","REQ-EF880E4DD39FBB7F6C46-R197-01"]
test_ids: ["TEST-EF880E4DD39FBB7F6C46-A2E94225D0","TEST-EF880E4DD39FBB7F6C46-55116AEEF9","TEST-EF880E4DD39FBB7F6C46-83E15902D6","TEST-EF880E4DD39FBB7F6C46-R153-01","TEST-EF880E4DD39FBB7F6C46-R153-02","TEST-EF880E4DD39FBB7F6C46-R193-01","TEST-EF880E4DD39FBB7F6C46-R196-01","TEST-EF880E4DD39FBB7F6C46-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "58f32c428cbc1b5db0cdf7062946e5a7ec9400b8d61dc6e823f6a2ef31f533a4"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9443a48a3e314e7a4e2fb31d1e9c7d27b6cb3871a5b37c83988d786d74b56a25"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EF880E4DD39FBB7F6C46-813FFB0E44","REQ-EF880E4DD39FBB7F6C46-6D2BA34116"],"dependency":["TEST-EF880E4DD39FBB7F6C46-83E15902D6"],"verification":["TEST-EF880E4DD39FBB7F6C46-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-EF880E4DD39FBB7F6C46-R153-01","test":"TEST-EF880E4DD39FBB7F6C46-R153-01","status":"NotRun"},{"requirement":"REQ-EF880E4DD39FBB7F6C46-R153-02","test":"TEST-EF880E4DD39FBB7F6C46-R153-02","status":"NotRun"},{"requirement":"REQ-EF880E4DD39FBB7F6C46-R193-01","test":"TEST-EF880E4DD39FBB7F6C46-R193-01","status":"NotRun"},{"requirement":"REQ-EF880E4DD39FBB7F6C46-R196-01","test":"TEST-EF880E4DD39FBB7F6C46-R196-01","status":"NotRun"},{"requirement":"REQ-EF880E4DD39FBB7F6C46-R197-01","test":"TEST-EF880E4DD39FBB7F6C46-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Selected optimizer graph and approved reference-plan profile"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-OPT1-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/optimizer/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/optimizer/mod.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (cost, plan_selection, rules, statistics), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact observations and bounded native execution (R082)

Return only eligible alternatives whose typed output, required order, completeness and authorization match the admitted logical plan; record why an otherwise cheap alternative was excluded. No cost/statistics result can admit an unsupported access path or widen snapshot scope. Fixture: stale index estimates may affect ranking among sound choices, but absent coverage proof forces an eligible exact alternative or refusal rather than empty success.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedBoundUIR and independent eligibility context; output reference or eligible physical alternative, not pin, privilege or mutable plan effect. Verify semantic equivalence and scope before admitting candidates to cost ranking and dispose unusable candidate state. Fixture: fastest candidate with mismatch loses even if only rated plan; original exact fallback must still be independently eligible.

## Paired interface R093 · Q18

[Integration rule Q18](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q18) · [Counterpart](../../../../crates/samueldb-query/src/execution/incremental_view.contract.md).

Q18 consumer of view eligibility evidence. Match definition, source roles, exact cut, comparator and policy before considering materialized alternative; plan template owns no live view lease. Fixture: qualified view may replace same-cut reference, but a newer watermark with mismatching descriptor cannot alter result semantics.

## Implementation acceptance R097-QUERY-25

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D25 reference parity first. Optional rewrite has qualified equivalence proof for same cut, projection and exact/NULL semantics; consider it under cost. Negative candidate only preserves visible distinct values but collapses duplicate occurrences; keep qualified reference and retire candidate leases. Record rejected equivalence role independently of run-time improvement.

## End-to-end schedule R100-Q05-2

[Implementation schedule Q05](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q05) · [Step 1](../../../../crates/samueldb-query/src/execution/incremental_view.contract.md#end-to-end-schedule-r100-q05-1) · [Step 3](../../../../crates/samueldb-query/src/reproducibility.contract.md#end-to-end-schedule-r100-q05-3). Documentary acceptance only; not executed.

Q05 role 2. Consider candidate only after matching exact requested cut 8, definition, comparator and authorized projection semantics. Request at cut 9 cannot use stale cut 8 view, or use a differently rounded reducer. Keep qualified same-cut reference or explicit refusal and retire tentative candidate view lease; cost cannot invent eligibility.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Measure reference and considered derived plan identities, exact source cut and definition/type/comparator witnesses plus selection reason before cost. Independent oracle qualifies materialized view cut 8 only for matching exact bound request, not cut 9 or rounded reducer. A chosen plan lacking parity, current proof or same-cut reference eligibility blocks signoff despite cheap cost.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Build the query-owned optimizer façade over admitted typed UIR and current qualification from existing reference/index interfaces; keep rule, cost and candidate generation modules private. Establish semantic eligibility before comparison, return an inert scoped physical choice to executor, and independently lease actual sources at admission. No concrete provider/adaptive dependency: missing original-cut equivalence leaves qualified reference or typed refusal, not a latest-cut rewrite.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A qualified materialized view at exact requested cut with same definition, comparer and authorization may enter selection. A newer/older view or partial frontier covering same apparent rows cannot replace exact reference. Retire provisional view proofs/leases on failure and keep independently valid reference if available. Retry at original cut with matching proof, not blindly reusing cached template or choosing latest automatically.

## Master clause reconciliation R119 M16-006

[Pinned master clause M16-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L880-L880) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m16-006). Reviewed-partial; design only, runtime NotRun.

Full-text rewrite requires exact analyzer/token-position roles plus authorized conservative cover and residual compatibility before costing. A bag of independent postings cannot witness phrase semantics without qualified positions on the same source revision. Unknown cover retains a qualified original reference or refuses rather than imputing exact phrase eligibility.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SQL0/SDL and optionally qualified optimizer alternatives, not first G1-V reference requirement. Require evaluated source snapshot/authority, exact equivalence/parity and independent resource/cancellation controls before changing strategy. Until qualified no substitution or approximate downgrade; an accepted query profile can still use only its eligible reference plan and requalifies optimization independently.

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Take typed immutable plan and authorized comparator/provider evidence through query's own bounded interfaces, using existing index-api and resource contracts when applicable. Optimizer owns inert choices, never live access grant, catalog switch or worker activation; no concrete provider/adaptive controller edge. Missing same-cut equivalence retains independently admissible reference or refuses without weakening exact semantics.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

For optional review of exact cut materialized-view alternate, baseline reads cut 8 with exact Integer reducer and visible group semantics. Independently verify eligibility of a fully covered matching cut-8 variant; controls are equal displayed outputs from cut 9 and approximate/rounded reducer even with lower cost. Retain bound semantic manifest, exact cut/proof class and chosen qualified reference/refusal, documenting no provider declaration or optimizer presence implies runtime eligibility.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EF880E4DD39FBB7F6C46-813FFB0E44 | 12 | requirement_group |
| REQ-EF880E4DD39FBB7F6C46-6D2BA34116 | 17 | requirement_group |
| TEST-EF880E4DD39FBB7F6C46-A2E94225D0 | 22 | evidence_group |
| TEST-EF880E4DD39FBB7F6C46-55116AEEF9 | 55 | evidence_group |
| TEST-EF880E4DD39FBB7F6C46-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input AuthorizedBoundUIR and independent eligibility context; output reference or eligible physical alternative, not pin, privilege or mutable plan effect. Verify semantic equivalence and scope before admitting candidates to cost ranking and dispose unusable candidate state. Fixture: fastest candidate with mismatch loses even if only rated plan; original exact fallback must still be independently eligible. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (cost, plan_selection, rules, statistics), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-EF880E4DD39FBB7F6C46-813FFB0E44, REQ-EF880E4DD39FBB7F6C46-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Take typed immutable plan and authorized comparator/provider evidence through query's own bounded interfaces, using existing index-api and resource contracts when applicable. Optimizer owns inert choices, never live access grant, catalog switch or worker activation; no concrete provider/adaptive controller edge. Missing same-cut equivalence retains independently admissible reference or refuses without weakening exact semantics.; existing IDs TEST-EF880E4DD39FBB7F6C46-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: A qualified materialized view at exact requested cut with same definition, comparer and authorization may enter selection. A newer/older view or partial frontier covering same apparent rows cannot replace exact reference. Retire provisional view proofs/leases on failure and keep independently valid reference if available. Retry at original cut with matching proof, not blindly reusing cached template or choosing latest automatically. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: For optional review of exact cut materialized-view alternate, baseline reads cut 8 with exact Integer reducer and visible group semantics. Independently verify eligibility of a fully covered matching cut-8 variant; controls are equal displayed outputs from cut 9 and approximate/rounded reducer even with lower cost. Retain bound semantic manifest, exact cut/proof class and chosen qualified reference/refusal, documenting no provider declaration or optimizer presence implies runtime eligibility.; existing IDs TEST-EF880E4DD39FBB7F6C46-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EF880E4DD39FBB7F6C46-813FFB0E44, REQ-EF880E4DD39FBB7F6C46-6D2BA34116 and existing verification identifiers TEST-EF880E4DD39FBB7F6C46-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified rules, statistics, cost and plan selection → reviewed optimizer namespace.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [rules.contract.md](rules.contract.md) · [statistics.contract.md](statistics.contract.md) · [plan_selection.contract.md](plan_selection.contract.md).

### Normative behaviour and paired acceptance

**REQ-EF880E4DD39FBB7F6C46-R153-01.** MUST keep internal cost sample/provider validators private and expose only reviewed surface

**TEST-EF880E4DD39FBB7F6C46-R153-01 (NotRun; verifies REQ-EF880E4DD39FBB7F6C46-R153-01).** NotRun: Inspect module public exports; no raw statistics collector or provider handle reexported.

**REQ-EF880E4DD39FBB7F6C46-R153-02.** MUST avoid optimizer activation by importing namespace under unqualified optional feature

**TEST-EF880E4DD39FBB7F6C46-R153-02 (NotRun; verifies REQ-EF880E4DD39FBB7F6C46-R153-02).** NotRun: Import module with reference-only configuration; assert no adaptive sample collection or selection activation solely by import.

### Applicability and remaining decisions

Optimizer façade; no duplicate optimization or policy ownership.

**Open before D4:** Actual feature visibility and no hidden effects test remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate statistics evidence, cost estimates, rule equivalence and selected plan output. Import must not execute rewrite or activate physical provider. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [F17.md](../../../../docs/implementation/features/F17.md) · [F59.md](../../../../docs/implementation/features/F59.md) · [F62.md](../../../../docs/implementation/features/F62.md) · [F66.md](../../../../docs/implementation/features/F66.md).

**REQ-EF880E4DD39FBB7F6C46-R193-01.** Separate statistics evidence, cost estimates, rule equivalence and selected plan output; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-EF880E4DD39FBB7F6C46-R193-01 (NotRun; verifies REQ-EF880E4DD39FBB7F6C46-R193-01).** Facade import while planner disabled causes no stats read/rewrite/provider launch; unqualified selection remains unavailable.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Selected optimizer graph and approved reference-plan profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-OPT1-fixture: Expose inert fixture statistics/cost/rule/selection helpers under compile-only scope; does not activate physical executor, adaptive controller or provider.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [262-p079-explainable-optimizer.md](../../../../docs/implementation/262-p079-explainable-optimizer.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [statistics.contract.md](statistics.contract.md) · [cost.contract.md](cost.contract.md) · [rules.contract.md](rules.contract.md) · [plan_selection.contract.md](plan_selection.contract.md) · [explain.contract.md](../explain.contract.md).

**REQ-EF880E4DD39FBB7F6C46-R196-01.** This optimizer/mod role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-EF880E4DD39FBB7F6C46-R196-01 (NotRun; verifies REQ-EF880E4DD39FBB7F6C46-R196-01).** Positive compile-only choice returns supplied plan descriptor; selected feature cannot run chosen physical operator or open storage. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/optimizer/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-OPT1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EF880E4DD39FBB7F6C46-R197-01.** Preserve exact approved role crates/samueldb-query/src/optimizer/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EF880E4DD39FBB7F6C46-R197-01 (NotRun; verifies REQ-EF880E4DD39FBB7F6C46-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/optimizer/mod.contract.md membership and scope QUERY-OPT1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-EF880E4DD39FBB7F6C46-R236-01.** Compile-only finite synthetic OPT1 role facade over complete typed descriptors; no live optimizer or provider. Existing actual provider, authorization and release scopes held independently.

**TEST-EF880E4DD39FBB7F6C46-R236-01 (NotRun in design; verifies REQ-EF880E4DD39FBB7F6C46-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
