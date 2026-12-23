---
document_id: "SDB-DOC-79BB6355D030931F4676"
title: "Rust contract: crates/samueldb-query/src/optimizer/rules.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/optimizer/rules.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/optimizer/rules.contract.md"
implementation_path: "crates/samueldb-query/src/optimizer/rules.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-79BB6355D030931F4676-813FFB0E44","REQ-79BB6355D030931F4676-6D2BA34116","REQ-79BB6355D030931F4676-R153-01","REQ-79BB6355D030931F4676-R153-02","REQ-79BB6355D030931F4676-R193-01","REQ-79BB6355D030931F4676-R196-01","REQ-79BB6355D030931F4676-R197-01"]
test_ids: ["TEST-79BB6355D030931F4676-A2E94225D0","TEST-79BB6355D030931F4676-FEAEA5B23F","TEST-79BB6355D030931F4676-765BC025D7","TEST-79BB6355D030931F4676-R153-01","TEST-79BB6355D030931F4676-R153-02","TEST-79BB6355D030931F4676-R193-01","TEST-79BB6355D030931F4676-R196-01","TEST-79BB6355D030931F4676-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "d5ff8f079beeadb3e3a347facb70dd4a123568ccad038a0b75f1e914ed01dd95"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c8f92bdee4a3163c97e4ac7c95e522a41b11c7cf63948844ad071e940a98092e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-79BB6355D030931F4676-813FFB0E44","REQ-79BB6355D030931F4676-6D2BA34116"],"dependency":["TEST-79BB6355D030931F4676-765BC025D7"],"verification":["TEST-79BB6355D030931F4676-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-79BB6355D030931F4676-R153-01","test":"TEST-79BB6355D030931F4676-R153-01","status":"NotRun"},{"requirement":"REQ-79BB6355D030931F4676-R153-02","test":"TEST-79BB6355D030931F4676-R153-02","status":"NotRun"},{"requirement":"REQ-79BB6355D030931F4676-R193-01","test":"TEST-79BB6355D030931F4676-R193-01","status":"NotRun"},{"requirement":"REQ-79BB6355D030931F4676-R196-01","test":"TEST-79BB6355D030931F4676-R196-01","status":"NotRun"},{"requirement":"REQ-79BB6355D030931F4676-R197-01","test":"TEST-79BB6355D030931F4676-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified rewrite registry and proof/oracle obligations"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-OPT1-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/optimizer/rules.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/optimizer/rules.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed operator graph and equivalence preconditions → rewritten graph or unchanged reference.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Prove rewrite against NULL semantics, multiplicity, exact type behavior, ordering, errors and policy obligations before selecting it.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unprovable pushdown, comparator or cast leaves the reference graph or fails explicitly if no compatible provider remains.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A proposed filter pushdown that removes an authorized NULL-sensitive row is declined under differential fixture.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Query semantics and completion (R080)

Require equivalence for NULL truth, multiplicity, error observation and policy ordering. Moving right-side WHERE IS NULL into LEFT JOIN ON can introduce a NULL-extended row that the original rejected; absent proof, keep original placement.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedReferencePlan and scoped transformation witness; output equivalent logical rewrite or retain reference. Prove observable order, multiplicity, NULL/error handling and policy preservation under the actual profile before accepting candidate. Discard proof state on missing evidence. Fixture: pushing an IS NULL post-filter into a LEFT JOIN can create a surviving extension and must refuse absent an equivalence proof.

## Paired interface R093 · Q14

[Integration rule Q14](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q14) · [Counterpart](../../../../crates/samueldb-index-inverted/src/lib.contract.md).

Q14 consumer of inverted provider proof for optional rewrite. Match AnalyzerID/revision, result/position semantics, pinned roles and user policy dependencies; preserve exact residual plus proof of no false-negative pruning. Fixture: admitted conservative candidate intersection can refine results; mismatched analyzer leaves reference plan rather than falsely asserting empty tokens.

## Implementation acceptance R097-QUERY-26

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D26 checked predicate placement. In qualified LEFT JOIN scene with left row L and an ON-matching right row R that fails right IS NULL post-filter, reference emits none. Challenge rewrite moving that filter to ON: it would synthesize a surviving NULL extension, so reject. Record immutable counterexample and retained reference choice, not just estimated selectivity.

## End-to-end schedule R101-Q06-2

[Implementation schedule Q06](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q06) · [Step 1](../../../../crates/samueldb-index-inverted/src/lib.contract.md#end-to-end-schedule-r101-q06-1) · [Step 3](../../../../crates/samueldb-query/src/execution/executor.contract.md#end-to-end-schedule-r101-q06-3). Documentary acceptance only; not executed.

Q06 role 2. Match authorized reference predicate, requested token/position semantics and exact conservative candidate coverage before allowing rewrite. Positive A1 candidate retains every occurrence, with full authoritative residual to follow; mismatched A2 keeps scoped reference or refusal, no transparent weakened transform or full-scan grant expansion. Discard proof state on ineligibility.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Capture rule ID, reference operator semantics, bound analyzer/version, authorization dependencies and independent parity verdict before selecting rewritten plan. Evaluate term fixture under authorized A1 authoritative scan and candidate refinement, preserving occurrence bag; inject A2 token omission without matching A1 scope. Any dropped true occurrence, rewrites bypassing policy, or acceptance based on equivalent distinct values alone blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive accepted logical reference graph, declared comparator/NULL/multiplicity semantics and scoped candidate evidence through existing plan and index API boundaries. Return a private equivalent rewrite proof or preserve reference; later selection/cost/authorization remain separate. If proof cannot retain failure observability, exact order or policy, stop transformation without importing analyzer/provider implementation to reinterpret output.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

When equivalence proof preserves order, duplicates, NULL/failure semantics and policy, optimizer may construct inert replacement for same bound plan. A counterexample such as LEFT JOIN post-filter changed into ON or stale analyzer proof defeats rewrite; discard proposal and keep independently qualified reference. Retry proof only under refreshed admitted semantic bundle, never cost-based override or approximate query weakening.

## Master clause reconciliation R117 M16-017

[Pinned master clause M16-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L894-L894) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m16-017). Reviewed-partial; design only, runtime NotRun.

When qualifying a derived index as a plan rewrite, keep source committed data as authority. Attach comparator equivalence proof to the precise invoked role, not the underlying type name. Equality, grouping representatives and total ordering can use different qualified semantics; a rewrite proving EqualKey parity cannot substitute that proof for ordered range or tie order. In particular exact text-byte equality does not prove another collation's ordered token comparison.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later eligible query optimization rules for individually admitted exact query modes, not first G1-V baseline or automatic SQL0 capability. Need same-cut authorized reference parity for multiplicity, NULL, order and relevant failure behavior before rule-based substitution. Until independently qualified leave reference as chosen or refuse unsupported operation; never use optimizer build presence as evidence of runtime equivalence.

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consume bound typed UIR and scoped same-cut evidence from existing query interfaces; authorize neither new field use nor new provider choice. A rewrite witness must preserve exact comparator/error/NULL/multiplicity and policy roles, and final executor independently admits leases. No direct index implementation, analyzer engine or parser dependency to coerce unqualified terms. Failure leaves qualified reference or refusal, not silent rewrite.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Reference LEFT JOIN fixture L/R matches ON but fails post-join right IS NULL, yielding no row. Independent alternate evaluation with post-filter moved into ON yields a synthetic extension, counterexample prohibits rewrite. Reviewer records original/candidate operator manifests, duplicate and NULL truth parity checks, rejection decision and retained exact reference, not favorable perf as proof.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L1: Rust contract: crates/samueldb-query/src/optimizer/rules.rs | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-79BB6355D030931F4676-813FFB0E44 | 12 | requirement_group |
| REQ-79BB6355D030931F4676-6D2BA34116 | 17 | requirement_group |
| TEST-79BB6355D030931F4676-A2E94225D0 | 22 | evidence_group |
| TEST-79BB6355D030931F4676-FEAEA5B23F | 55 | evidence_group |
| TEST-79BB6355D030931F4676-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Input QualifiedReferencePlan and scoped transformation witness; output equivalent logical rewrite or retain reference. Prove observable order, multiplicity, NULL/error handling and policy preservation under the actual profile before accepting candidate. Discard proof state on missing evidence. Fixture: pushing an IS NULL post-filter into a LEFT JOIN can create a surviving extension and must refuse absent an equivalence proof. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Prove rewrite against NULL semantics, multiplicity, exact type behavior, ordering, errors and policy obligations before selecting it.; existing IDs REQ-79BB6355D030931F4676-813FFB0E44, REQ-79BB6355D030931F4676-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Consume bound typed UIR and scoped same-cut evidence from existing query interfaces; authorize neither new field use nor new provider choice. A rewrite witness must preserve exact comparator/error/NULL/multiplicity and policy roles, and final executor independently admits leases. No direct index implementation, analyzer engine or parser dependency to coerce unqualified terms. Failure leaves qualified reference or refusal, not silent rewrite.; existing IDs TEST-79BB6355D030931F4676-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: When equivalence proof preserves order, duplicates, NULL/failure semantics and policy, optimizer may construct inert replacement for same bound plan. A counterexample such as LEFT JOIN post-filter changed into ON or stale analyzer proof defeats rewrite; discard proposal and keep independently qualified reference. Retry proof only under refreshed admitted semantic bundle, never cost-based override or approximate query weakening. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: Reference LEFT JOIN fixture L/R matches ON but fails post-join right IS NULL, yielding no row. Independent alternate evaluation with post-filter moved into ON yields a synthetic extension, counterexample prohibits rewrite. Reviewer records original/candidate operator manifests, duplicate and NULL truth parity checks, rejection decision and retained exact reference, not favorable perf as proof.; existing IDs TEST-79BB6355D030931F4676-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-79BB6355D030931F4676-813FFB0E44, REQ-79BB6355D030931F4676-6D2BA34116 and existing verification identifiers TEST-79BB6355D030931F4676-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed logical graph and explicit equivalence prerequisites → rewritten or unchanged reference graph.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [logical_plan.contract.md](../logical_plan.contract.md) · [join.contract.md](../execution/join.contract.md) · [plan_selection.contract.md](plan_selection.contract.md).

### Normative behaviour and paired acceptance

**REQ-79BB6355D030931F4676-R153-01.** MUST prove rewrite preserves NULL, bag multiplicity, order and errors before selection

**TEST-79BB6355D030931F4676-R153-01 (NotRun; verifies REQ-79BB6355D030931F4676-R153-01).** NotRun: Attempt pushdown of WHERE across LEFT JOIN ON with matched row rejected by WHERE; detect null-extension mismatch and keep reference.

**REQ-79BB6355D030931F4676-R153-02.** MUST refuse unproved policy/comparator/cast parity without substituting approximate behavior

**TEST-79BB6355D030931F4676-R153-02 (NotRun; verifies REQ-79BB6355D030931F4676-R153-02).** NotRun: Offer rewritten comparator with altered exact rational ordering; verify rewrite rejected before execution and reference preserved or explicit refusal.

### Applicability and remaining decisions

Query-local rewrite verification, not external policy grant or plan cost.

**Open before D4:** Independent reference equivalence oracle and error-order tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

A rewrite requires explicit equivalence witness for predicates, null state, occurrences and order plus preserved authorized field access. Compare against untouched graph and retain reference on missing witness. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [F17.md](../../../../docs/implementation/features/F17.md) · [F59.md](../../../../docs/implementation/features/F59.md) · [F62.md](../../../../docs/implementation/features/F62.md) · [F66.md](../../../../docs/implementation/features/F66.md).

**REQ-79BB6355D030931F4676-R193-01.** A rewrite requires explicit equivalence witness for predicates, null state, occurrences and order plus preserved authorized field access; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-79BB6355D030931F4676-R193-01 (NotRun; verifies REQ-79BB6355D030931F4676-R193-01).** Proposed pushdown converts unknown predicate to false and drops row required by admitted semantics; reference retained.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified rewrite registry and proof/oracle obligations.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-OPT1-fixture: Admit only direct literal TRUE conjunction removal with already complete bound field authorization and preserved left-first exact error semantics, no generic heuristic rewrite.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [262-p079-explainable-optimizer.md](../../../../docs/implementation/262-p079-explainable-optimizer.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [statistics.contract.md](statistics.contract.md) · [cost.contract.md](cost.contract.md) · [plan_selection.contract.md](plan_selection.contract.md) · [mod.contract.md](mod.contract.md) · [explain.contract.md](../explain.contract.md).

**REQ-79BB6355D030931F4676-R196-01.** This optimizer/rules role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-79BB6355D030931F4676-R196-01 (NotRun; verifies REQ-79BB6355D030931F4676-R196-01).** Evaluate p AND TRUE vs p on TRUE/FALSE/UNKNOWN and typed error case; same results and permissions, retain plan if p effects/qualification unknown. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/optimizer/rules.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-OPT1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-79BB6355D030931F4676-R197-01.** Preserve exact approved role crates/samueldb-query/src/optimizer/rules.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-79BB6355D030931F4676-R197-01 (NotRun; verifies REQ-79BB6355D030931F4676-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/optimizer/rules.contract.md membership and scope QUERY-OPT1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-79BB6355D030931F4676-R236-01.** Only exact direct literal TRUE conjunct removal with full retained synthetic operand-field permission and known effects, left-first exact result or error parity, no inferred rewrite if proof missing. Existing actual provider, authorization and release scopes held independently.

**TEST-79BB6355D030931F4676-R236-01 (NotRun in design; verifies REQ-79BB6355D030931F4676-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
