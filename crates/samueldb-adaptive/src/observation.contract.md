---
document_id: "SDB-DOC-86AEE4C1749CF3137D61"
title: "Rust contract: crates/samueldb-adaptive/src/observation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/observation.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/observation.contract.md"
implementation_path: "crates/samueldb-adaptive/src/observation.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-86AEE4C1749CF3137D61-9E73E878F3","REQ-86AEE4C1749CF3137D61-53D0C7ED15","REQ-86AEE4C1749CF3137D61-R154-01","REQ-86AEE4C1749CF3137D61-R154-02"]
test_ids: ["TEST-86AEE4C1749CF3137D61-2B1D6194EB","TEST-86AEE4C1749CF3137D61-722E1AEF94","TEST-86AEE4C1749CF3137D61-EB5F2AB0C0","TEST-86AEE4C1749CF3137D61-R154-01","TEST-86AEE4C1749CF3137D61-R154-02"]
referenced_requirement_ids: ["F52","F74"]
prior_document_sha256: "80043d33aa46d4519a93b3985e2c3a4d5ae1fea4891f9cee8f05be308dd57c85"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c88ccfe04255e926306fe5b0978fe07de120f97a9bf647f5c94d4f5bcbf7fa2e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-86AEE4C1749CF3137D61-9E73E878F3","REQ-86AEE4C1749CF3137D61-53D0C7ED15"],"dependency":["TEST-86AEE4C1749CF3137D61-EB5F2AB0C0"],"verification":["TEST-86AEE4C1749CF3137D61-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-86AEE4C1749CF3137D61-R154-01","test":"TEST-86AEE4C1749CF3137D61-R154-01","status":"NotRun"},{"requirement":"REQ-86AEE4C1749CF3137D61-R154-02","test":"TEST-86AEE4C1749CF3137D61-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-adaptive/src/observation.rs

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/198-adaptive-plan-feedback-and-shadow.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/observation.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded scoped samples with snapshot/control policies → measured or estimated typed summary

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence on scope, missing or drift

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A stale histogram cannot by itself authorize plan mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

FEEDBACK-COMP1 records each sample under tenant, qualified query semantics/physical profile, resource-envelope and telemetry generation plus immutable attempt ID. Deduplicate original attempt ID before contributing metrics; interrupted or excluded observations are labeled, not lost. Exact result parity evidence is separate from duration observations.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedOperationMetric and scoped cohort identity; output typed sanitized observation or excluded/Unknown. Validate exact generation, measurement units and collection grant before charging aggregation; retain refused/canceled occurrences where policy admits them. Fixture: counted zero result and missing sample differ; a value captured under old scope cannot enter current cohort without proof.

## Paired interface R089 · Q10

[Integration rule Q10](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q10) · [Counterpart](../../../crates/samueldb-adaptive/src/workload.contract.md).

Q10 · Producer for workload. Attach scope, measurement definition, resource class, generation and outcome/coverage status to every admitted sample before aggregation. A missing observation is tagged unavailable, not zero; values not approved for aggregation are excluded under evidence rules. Fixture: completed zero-sort rows and canceled task with no observed result are distinct observations.

## Implementation acceptance R096-QUERY-24

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C24 missing attempts not free. Matched admitted cohort includes one complete scoped sample and one attempted but canceled operation with available cancellation boundary evidence. Preserve both status classes. Control collection gap erases cancellation evidence; mark uncertainty/incomplete rather than count only successful sample as same measured cohort. Verify redact unauthorized labels and distinguish observed actual from estimate.

## End-to-end schedule R099-Q08-1

[Implementation schedule Q08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q08) · [Step 2](../../../crates/samueldb-adaptive/src/workload.contract.md#end-to-end-schedule-r099-q08-2) · [Step 3](../../../crates/samueldb-adaptive/src/cache_advisor.contract.md#end-to-end-schedule-r099-q08-3). Documentary acceptance only; not executed.

Q08/1 measured populations. Optional authorized telemetry for same local generation g reports two complete accesses and one completed bypass; count peer sample statuses separately and sanitize payload. In control dynamic loss removes required bypass evidence; mark Unknown/incomplete rather than zero. No cache actuation, and rights for excluded observations are not broadened.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Collect scheduled population, outcome count, scoped labels and attempt data gaps for a controlled two-qualified-access/one-bypass cohort. Independently replay fixture event ledger, including denied and canceled exposures as distinct qualified statuses. Stale cohort generation merged into current evidence, missing bypass counted as zero, or hidden labels leaving authorized scope blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Accept only scoped telemetry supplied by authorized observability boundary, bound units/outcome labels and current generation. Sanitize and validate coverage before delivering typed observation to workload/trial owner; do not link query to observers, actuators or data export. Missing samples remain explicit and stale scope or disallowed field disclosure refuses rather than dropping failure populations, defaulting zero or exposing protected raw measurements.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A qualified complete scoped sample can inform collected actual cohort and preserve its canceled/bypass status according to observed evidence. Expired grant, counter-range mismatch or missing measurement produces excluded/Unknown, not invented zero or proof of no bypass. Release aggregate scratch and accept only independently admitted fresh sample or verified source correction; do not substitute another tenant or secretly demand provider data.

## Master clause reconciliation R118 M17-003

[Pinned master clause M17-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L910-L910) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-003). Reviewed-partial; design only, runtime NotRun.

Count scoped query frequency by admitted semantic shape and observation kind with one stable operation-occurrence identity per request; shadow executions, delivery retransmits and original invocations are distinct observation roles. Redact original text/parameter literals, and if required role coverage is missing keep frequency unknown for that cohort rather than estimating zero or exposing protected raw counts.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later scoped telemetry/adaptive eligibility; G1-V requires checked explicit resource accounting but no external observation export or adaptive metrics service. Before enabling require observed/canceled/unknown cohorts preserved with scoped generation/consent and redaction controls. While gated keep evidence local to existing owner instrumentation, not automatic network export, cross-tenant aggregation or advice based on incomplete counts.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive approved scoped observation/vetted metric interfaces through allowed observability/resource/governance edges; do not inspect query internals, raw provider storage or unrelated tenant telemetry to fill gaps. Adaptive owns sanitized cohort input only, not authority to observe otherwise denied fields or execute. Missing required measurement stays Unknown; no direct collector installation or private data export by default.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Emit two completed scoped read observations plus one known bypass and one canceled outcome in synthetic exact generation g. Independent operation ledger checks each classified occurrence and expected complete window. Control lose mandatory bypass evidence or mix a protected other-scope event; preserve Unknown/denied rather than measured zero or cross-tenant aggregation. Retain sanitized cohort counts and labels, no private source/key leakage or authorization to act.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R124 | Review section |
| Observability | L57: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-86AEE4C1749CF3137D61-9E73E878F3 | 14 | requirement_group |
| REQ-86AEE4C1749CF3137D61-53D0C7ED15 | 19 | requirement_group |
| TEST-86AEE4C1749CF3137D61-2B1D6194EB | 24 | evidence_group |
| TEST-86AEE4C1749CF3137D61-722E1AEF94 | 57 | evidence_group |
| TEST-86AEE4C1749CF3137D61-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R088; L38: Input AdmittedOperationMetric and scoped cohort identity; output typed sanitized observation or excluded/Unknown. Validate exact generation, measurement units and collection grant before charging aggregation; retain refused/canceled occurrences where policy admits them. Fixture: counted zero result and missing sample differ; a value captured under old scope cannot enter current cohort without proof. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations; existing IDs REQ-86AEE4C1749CF3137D61-9E73E878F3, REQ-86AEE4C1749CF3137D61-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R127; L92: Receive approved scoped observation/vetted metric interfaces through allowed observability/resource/governance edges; do not inspect query internals, raw provider storage or unrelated tenant telemetry to fill gaps. Adaptive owns sanitized cohort input only, not authority to observe otherwise denied fields or execute. Missing required measurement stays Unknown; no direct collector installation or private data export by default.; existing IDs TEST-86AEE4C1749CF3137D61-EB5F2AB0C0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R114; L74: A qualified complete scoped sample can inform collected actual cohort and preserve its canceled/bypass status according to observed evidence. Expired grant, counter-range mismatch or missing measurement produces excluded/Unknown, not invented zero or proof of no bypass. Release aggregate scratch and accept only independently admitted fresh sample or verified source correction; do not substitute another tenant or secretly demand provider data. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R135; L98: Emit two completed scoped read observations plus one known bypass and one canceled outcome in synthetic exact generation g. Independent operation ledger checks each classified occurrence and expected complete window. Control lose mandatory bypass evidence or mix a protected other-scope event; preserve Unknown/denied rather than measured zero or cross-tenant aggregation. Retain sanitized cohort counts and labels, no private source/key leakage or authorization to act.; existing IDs TEST-86AEE4C1749CF3137D61-EB5F2AB0C0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-86AEE4C1749CF3137D61-9E73E878F3, REQ-86AEE4C1749CF3137D61-53D0C7ED15 and existing verification identifiers TEST-86AEE4C1749CF3137D61-EB5F2AB0C0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded authorized sample window/context → measured or estimated scoped summary. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [198-adaptive-plan-feedback-and-shadow.md](../../../docs/implementation/198-adaptive-plan-feedback-and-shadow.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-86AEE4C1749CF3137D61-R154-01.** MUST preserve actual, estimate, canceled and Unknown roles in cohort summaries

**TEST-86AEE4C1749CF3137D61-R154-01 (NotRun; verifies REQ-86AEE4C1749CF3137D61-R154-01).** Inputs measured 0, estimated 5, canceled and missing: four distinct outcomes retained; no four actual observations counted. (NotRun).

**REQ-86AEE4C1749CF3137D61-R154-02.** MUST bind scope, generation and redaction before input reuse

**TEST-86AEE4C1749CF3137D61-R154-02 (NotRun; verifies REQ-86AEE4C1749CF3137D61-R154-02).** Sample from tenant A generation g2; tenant B or g3 request cannot consume A private label nor silently relabel observation. (NotRun).

### Applicability and remaining decisions

Later scoped telemetry, not adaptive prerequisite for G1-V. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
