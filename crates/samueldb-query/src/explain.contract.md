---
document_id: "SDB-DOC-188CC131BDC1DBC497E1"
title: "Rust contract: crates/samueldb-query/src/explain.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/explain.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/explain.contract.md"
implementation_path: "crates/samueldb-query/src/explain.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-188CC131BDC1DBC497E1-9E73E878F3","REQ-188CC131BDC1DBC497E1-53D0C7ED15","REQ-188CC131BDC1DBC497E1-R153-01","REQ-188CC131BDC1DBC497E1-R153-02","REQ-188CC131BDC1DBC497E1-R193-01","REQ-188CC131BDC1DBC497E1-R196-01","REQ-188CC131BDC1DBC497E1-R197-01"]
test_ids: ["TEST-188CC131BDC1DBC497E1-2B1D6194EB","TEST-188CC131BDC1DBC497E1-1407B53B47","TEST-188CC131BDC1DBC497E1-E40261D091","TEST-188CC131BDC1DBC497E1-R153-01","TEST-188CC131BDC1DBC497E1-R153-02","TEST-188CC131BDC1DBC497E1-R193-01","TEST-188CC131BDC1DBC497E1-R196-01","TEST-188CC131BDC1DBC497E1-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P079"]
prior_document_sha256: "fd068b125bf9d7b8a0767fe127bc443e38d0a52d272293c544b679961a7b1a73"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fc5e1c0c03ea74f2a2d292520def73e7161ff167573c880f9a5e74e6f516b049"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-188CC131BDC1DBC497E1-9E73E878F3","REQ-188CC131BDC1DBC497E1-53D0C7ED15"],"dependency":["TEST-188CC131BDC1DBC497E1-E40261D091"],"verification":["TEST-188CC131BDC1DBC497E1-E40261D091"]}}
paired_requirement_tests: [{"requirement":"REQ-188CC131BDC1DBC497E1-R153-01","test":"TEST-188CC131BDC1DBC497E1-R153-01","status":"NotRun"},{"requirement":"REQ-188CC131BDC1DBC497E1-R153-02","test":"TEST-188CC131BDC1DBC497E1-R153-02","status":"NotRun"},{"requirement":"REQ-188CC131BDC1DBC497E1-R193-01","test":"TEST-188CC131BDC1DBC497E1-R193-01","status":"NotRun"},{"requirement":"REQ-188CC131BDC1DBC497E1-R196-01","test":"TEST-188CC131BDC1DBC497E1-R196-01","status":"NotRun"},{"requirement":"REQ-188CC131BDC1DBC497E1-R197-01","test":"TEST-188CC131BDC1DBC497E1-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"P079 redaction vocabulary, qualified cost/explain profile"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-OPT1-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/explain.rs

**Revision 044 P079:** [Candidate refinement](../../../docs/implementation/262-p079-explainable-optimizer.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/explain.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized plan, redacted costs and capability evidence → scoped explanation with observed versus estimated claims.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Filter stable identifiers, predicates and statistics by policy before any output, while preserving enough safe reason to explain actual selection.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
When a detail cannot be disclosed, emit a redacted reason rather than substituting hidden counts or pretending measurement occurred.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A denied indexed column is absent from both plan descriptions and cost explanations even when it affected internal planning.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Query semantics and completion (R080)

Label estimates, qualified measured values and unavailable information distinctly without executing solely to populate estimates. Denied-table cardinalities and counts of withheld plan alternatives must not surface through public display.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedPlanExplanation and visible detail grants; output redacted diagnostic, not execution evidence. Separate estimates from measured traces and qualified failure reasons; reveal only approved schema/projection attributes, and discard private explanation on revocation before publication. Fixture: changing denied-column cardinality under identical public context does not disclose a hidden measurement or alternative count.

## Paired interface R092 · Q11

[Integration rule Q11](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q11) · [Counterpart](../../../crates/samueldb-query/src/optimizer/statistics.contract.md).

Q11 consumer of optimizer/statistics. Check output grants, evidence label and current scope before rendering. Format absent/redacted slots without disclosing suppressed counts or private source digest; never run query solely to populate estimate. Fixture: approved estimate displays as estimate, while denied statistic changing beneath same visible plan reveals no difference.

## Implementation acceptance R095-QUERY-20

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B20 identical visible diagnosis. Under exact authorized preview two otherwise equal plans differ by denied-column count; query explanation may report approved sources as estimates but must not disclose hidden counts, names or difference via withheld alternatives. Control add an approved measured statistic for visible field, label as observed, not inferred cost or semantic proof. Keep revoked private diagnostics out of publication and release sample buffers.

## End-to-end schedule R101-Q08-3

[Implementation schedule Q08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q08) · [Step 1](../../../crates/samueldb-query/src/optimizer/statistics.contract.md#end-to-end-schedule-r101-q08-1) · [Step 2](../../../crates/samueldb-query/src/optimizer/cost.contract.md#end-to-end-schedule-r101-q08-2). Documentary acceptance only; not executed.

Q08 role 3. Produce public estimate label and approved rationale only; no hidden field count, unapproved name or data access to fill missing evidence. Control denial between explanation build and release discards private diagnostic; matched authorized summary can publish, denied statistics remain silent/redacted rather than literal zero. Retire result/diagnostic scratch and preserve proof class distinctions.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Measure proof-backed label estimate versus observed, safe reason projection and gate status on two identical public plans with differing denied counts. Independent authorized redaction oracle yields identical exposed withheld detail and no private cardinality. Running query to fill missing evidence, disclosing hidden alternatives or publishing stale buffered diagnosis after revocation blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use admitted query plan and approved scoped estimates/observations supplied via planning/security boundary, retaining independent labels for estimated, measured and unavailable. Build redacted diagnostic privately and publish only approved projection at live gate; no provider execution merely to fill explanation. Missing detail authorization is redaction/refusal, not an exposed hidden count, force-run, replacement sample or planner authority change.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An approved matched estimate may be rendered as estimate with authorized rationale after gate. Hidden-cardinality change, stale witness or denied detail cannot become a numeric default, disclosure or cause a query execution merely for explanation. Discard private diagnostics on failed current scope; retry only within existing authorized visible projection/evidence class or return safe redaction.

## Master clause reconciliation R117 M39-154

[Pinned master clause M39-154](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2659-L2659) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m39-154). Reviewed-partial; design only, runtime NotRun.

Define whether every public explanation field is structural estimate, authorized measurement or absent; render estimates from qualified input basis only. A withheld reason cannot become a non-redacted fallback code whose variants reveal which hidden provider or column was considered. Explain must not itself acquire a source lease to populate missing observed fields; use admitted evidence or omit.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later independently gated scoped diagnostic/explain capability for admitted query planner, not G1-V errors/resource metrics. Require actual estimate-vs-observed label, no hidden field/row count disclosure, and current release-right checks. Until qualified use approved typed error/diagnostic only; no executing requests solely for missing measurements or publishing private observations.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use approved query plan and authorized estimate/observation evidence through existing query/security/resource interfaces; no dependency on telemetry backend, frontend renderer or direct provider execution. Explain owns private disclosure projection, not policy or proof promotion. Missing visibility/detail rights yields redaction or typed refusal, never query run to obtain hidden counts or authorize new observable metrics.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Build authorized explanation under two otherwise equal visible plans with different denied-column statistics. Independent redaction projection expects same visible reason/withheld fields and no provider execution just for missing estimate. Include control public authorized estimate labeled estimated rather than measured. Retain complete authorized render/decision and hidden-detail non-leak check without placing private stats in ordinary output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R113 | Review section |
| Serialization | L43: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-188CC131BDC1DBC497E1-9E73E878F3 | 14 | requirement_group |
| REQ-188CC131BDC1DBC497E1-53D0C7ED15 | 19 | requirement_group |
| TEST-188CC131BDC1DBC497E1-2B1D6194EB | 24 | evidence_group |
| TEST-188CC131BDC1DBC497E1-1407B53B47 | 57 | evidence_group |
| TEST-188CC131BDC1DBC497E1-E40261D091 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: Input AdmittedPlanExplanation and visible detail grants; output redacted diagnostic, not execution evidence. Separate estimates from measured traces and qualified failure reasons; reveal only approved schema/projection attributes, and discard private explanation on revocation before publication. Fixture: changing denied-column cardinality under identical public context does not disclose a hidden measurement or alternative count. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Filter stable identifiers, predicates and statistics by policy before any output, while preserving enough safe reason to explain actual selection.; existing IDs REQ-188CC131BDC1DBC497E1-9E73E878F3, REQ-188CC131BDC1DBC497E1-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R129; L92: Use approved query plan and authorized estimate/observation evidence through existing query/security/resource interfaces; no dependency on telemetry backend, frontend renderer or direct provider execution. Explain owns private disclosure projection, not policy or proof promotion. Missing visibility/detail rights yields redaction or typed refusal, never query run to obtain hidden counts or authorize new observable metrics.; existing IDs TEST-188CC131BDC1DBC497E1-E40261D091 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R113; L74: An approved matched estimate may be rendered as estimate with authorized rationale after gate. Hidden-cardinality change, stale witness or denied detail cannot become a numeric default, disclosure or cause a query execution merely for explanation. Discard private diagnostics on failed current scope; retry only within existing authorized visible projection/evidence class or return safe redaction. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R133; L98: Build authorized explanation under two otherwise equal visible plans with different denied-column statistics. Independent redaction projection expects same visible reason/withheld fields and no provider execution just for missing estimate. Include control public authorized estimate labeled estimated rather than measured. Retain complete authorized render/decision and hidden-detail non-leak check without placing private stats in ordinary output.; existing IDs TEST-188CC131BDC1DBC497E1-E40261D091 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-188CC131BDC1DBC497E1-9E73E878F3, REQ-188CC131BDC1DBC497E1-53D0C7ED15 and existing verification identifiers TEST-188CC131BDC1DBC497E1-E40261D091 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized plan and redacted cost/capability evidence → scoped explanation.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [cost.contract.md](optimizer/cost.contract.md) · [statistics.contract.md](optimizer/statistics.contract.md).

### Normative behaviour and paired acceptance

**REQ-188CC131BDC1DBC497E1-R153-01.** MUST separate measured facts from estimates and do not fabricate observations

**TEST-188CC131BDC1DBC497E1-R153-01 (NotRun; verifies REQ-188CC131BDC1DBC497E1-R153-01).** NotRun: Explain a plan with predicted cost but no execution samples; retain Estimated and no actual throughput.

**REQ-188CC131BDC1DBC497E1-R153-02.** MUST redact denied plan statistics and labels before output without revealing through fallback numbers

**TEST-188CC131BDC1DBC497E1-R153-02 (NotRun; verifies REQ-188CC131BDC1DBC497E1-R153-02).** NotRun: Explain chosen index with hidden cardinality; assert permitted reason without count/identifier or disguised numeric estimate.

### Applicability and remaining decisions

Diagnostic projection, not planner selection or runtime profiling authority.

**Open before D4:** Disclosure review and observed-vs-estimated fixture remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Capture safe structural reason for chosen eligible plan separately from estimates and measured evidence. Apply disclosure before rendering nested expression/statistic/identity references; never replace a forbidden count with a derived count. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [262-p079-explainable-optimizer.md](../../../docs/implementation/262-p079-explainable-optimizer.md) · [F17.md](../../../docs/implementation/features/F17.md) · [F59.md](../../../docs/implementation/features/F59.md) · [F62.md](../../../docs/implementation/features/F62.md).

**REQ-188CC131BDC1DBC497E1-R193-01.** Capture safe structural reason for chosen eligible plan separately from estimates and measured evidence; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-188CC131BDC1DBC497E1-R193-01 (NotRun; verifies REQ-188CC131BDC1DBC497E1-R193-01).** A denied predicate field used internally is absent from all explain output including node label and cost basis; safe chosen reason remains.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** P079 redaction vocabulary, qualified cost/explain profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-OPT1-fixture: Render complete deterministic redacted immutable fixture plan tree and safe choice reasons, estimates labelled separate from observations. No actual query or runtime metrics.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [262-p079-explainable-optimizer.md](../../../docs/implementation/262-p079-explainable-optimizer.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [statistics.contract.md](optimizer/statistics.contract.md) · [cost.contract.md](optimizer/cost.contract.md) · [rules.contract.md](optimizer/rules.contract.md) · [plan_selection.contract.md](optimizer/plan_selection.contract.md) · [mod.contract.md](optimizer/mod.contract.md).

**REQ-188CC131BDC1DBC497E1-R196-01.** This explain role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-188CC131BDC1DBC497E1-R196-01 (NotRun; verifies REQ-188CC131BDC1DBC497E1-R196-01).** Selected plan has denied field and hidden count; safe operator label/reason visible, nested protected predicate/field/count absent; no AnalyzeRead call. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/explain.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-OPT1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-188CC131BDC1DBC497E1-R197-01.** Preserve exact approved role crates/samueldb-query/src/explain.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-188CC131BDC1DBC497E1-R197-01 (NotRun; verifies REQ-188CC131BDC1DBC497E1-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/explain.contract.md membership and scope QUERY-OPT1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-188CC131BDC1DBC497E1-R236-01.** Complete checked immutable preorder plan, approved operator/reason labels and separately projected estimate/observation labels, no protected field or count output. Existing actual provider, authorization and release scopes held independently.

**TEST-188CC131BDC1DBC497E1-R236-01 (NotRun in design; verifies REQ-188CC131BDC1DBC497E1-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
