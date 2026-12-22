---
document_id: "SDB-DOC-EB543E5635DF28A54DD6"
title: "Rust contract: crates/samueldb-query/src/optimizer/statistics.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/optimizer/statistics.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/optimizer/statistics.contract.md"
implementation_path: "crates/samueldb-query/src/optimizer/statistics.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EB543E5635DF28A54DD6-813FFB0E44","REQ-EB543E5635DF28A54DD6-6D2BA34116","REQ-EB543E5635DF28A54DD6-R153-01","REQ-EB543E5635DF28A54DD6-R153-02"]
test_ids: ["TEST-EB543E5635DF28A54DD6-A2E94225D0","TEST-EB543E5635DF28A54DD6-FEAEA5B23F","TEST-EB543E5635DF28A54DD6-83E15902D6","TEST-EB543E5635DF28A54DD6-R153-01","TEST-EB543E5635DF28A54DD6-R153-02"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "beb79b36d9440ab7af2245a0d0a76e92eb0c8091c35c9ae18f654881529e705c"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dab9d7ae2d4bb9863e9a19b6c1b621ff5dc1c23eae29c541e15bca9fb3e3ca3c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EB543E5635DF28A54DD6-813FFB0E44","REQ-EB543E5635DF28A54DD6-6D2BA34116"],"dependency":["TEST-EB543E5635DF28A54DD6-83E15902D6"],"verification":["TEST-EB543E5635DF28A54DD6-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-EB543E5635DF28A54DD6-R153-01","test":"TEST-EB543E5635DF28A54DD6-R153-01","status":"NotRun"},{"requirement":"REQ-EB543E5635DF28A54DD6-R153-02","test":"TEST-EB543E5635DF28A54DD6-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-query/src/optimizer/statistics.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/optimizer/statistics.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded scoped samples with snapshot/control policies → measured or estimated typed summary

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence on scope, missing or drift

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A stale histogram cannot by itself authorize plan mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Record estimate provenance, exact analyzed scope, generation and sample completeness. Replan may consume stale estimates only under existing proof and must label them; they cannot authorize candidate pruning, alter logical semantics or expose protected counts.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedSampleDescriptor, comparator identity and source cut; output qualified bounded summary with provenance or Unknown. Reject stale generation and incomplete required cover before use; never publish hidden-column statistics through ordinary EXPLAIN. Fixture: sampled histogram is usable as estimate only; absence of the bucket is not proof of no matching rows.

## Paired interface R092 · Q11

[Integration rule Q11](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q11) · [Counterpart](../../../../crates/samueldb-query/src/explain.contract.md).

Q11 producer for EXPLAIN diagnostic evidence. Expose admissible scoped statistics with provenance as estimate/observation/Unknown, independent of plan permission or proof of row coverage. Fixture: admitted sample can explain selectivity as estimate; hidden-column statistics or omitted sample can't turn into exact zero output rows.

## Implementation acceptance R097-QUERY-27

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D27 eligible estimate vs stale evidence. From approved scoped sample at matching cut retain estimated selectivity with labeled provenance. Control show same histogram carrying prior comparator generation; mark Unknown for current decision and do not suppress candidate rows. Capture sample scope and required generation privately; no unapproved details in explanation.

## End-to-end schedule R101-Q08-1

[Implementation schedule Q08](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q08) · [Step 2](../../../../crates/samueldb-query/src/optimizer/cost.contract.md#end-to-end-schedule-r101-q08-2) · [Step 3](../../../../crates/samueldb-query/src/explain.contract.md#end-to-end-schedule-r101-q08-3). Documentary acceptance only; not executed.

Q08 role 1. Under approved visibility generate labeled estimated row count for authorized field F from scoped sampling at cut C; known measured counters stay labeled measured. Control sample from stale comparator revision: mark Unknown, retain no invalid proof of emptiness. Release sample lease after producing bounded scoped summary.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record authorized sample generation, actual measurement/estimate/Unknown class and release scope; compare measured counters against independent count of approved fixture rows while retaining sampled estimates as claims with uncertainty. Stale comparator revision or missing mandatory cohort role must not produce exact emptiness or a decisive unqualified statistic. Treat hidden row-count disclosure or ordinary output changing due to protected sample as a blocker.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Receive scoped approved observations or existing authorized sampled values through query/resource boundaries; no query-to-adaptive or query-to-telemetry-backend dependency. Keep denominator, cohort, cut and comparator tied to estimate/measurement class; expose only permitted summary to planning and EXPLAIN. Missing or mismatched evidence returns Unknown and cannot authorize pruning, broader data scans or hidden-cardinality disclosure.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Scoped sample with current compatible comparator may inform estimated cost, explicitly not exact row presence. Missing cohort cover or stale generation is Unknown, not zero or proof of no matching rows; release sample lease and hide unauthorized measurements. Retry only authorized comparable fresh evidence, or plan without metric; no provider scan widening or redacted-number leakage.

## Master clause reconciliation R119 M17-023

[Pinned master clause M17-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L938-L938) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m17-023). Reviewed-partial; design only, runtime NotRun.

Bind measurements to actual evaluated predicate, role/comparator profile, authorized cut and all expected outcome classes before proposing qualifying evidence. A sample filtered under a candidate's different semantics cannot stand in for complete matched evaluation. Separate scoped cost estimates from any independently required exact coverage proof.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later qualified scoped query costing/diagnostics, not G1-V typed reference release. Require actual authorized statistics scope, generation/comparator match and independently verified estimate/observed/Unknown behavior on stale or incomplete evidence. Requalify any changed sampling cohort or public exposure. Until then no hidden counts, no zero inference from absent sample, and no provider seek solely to populate estimates.

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Accept scoped approved read/sample evidence supplied to query, and resource/cut context through allowlisted contracts, not direct telemetry/observability backend or adaptive dependency. Return bounded typed estimated/observed/Unknown input to optimizer; no expensive validation scan or decision solely to fill a histogram. Scope/policy mismatch refuses detail and cannot certify empty coverage or publish hidden cardinality.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

With authorized field F at cut C and matching comparator, record declared estimated selectivity from complete synthetic sampled cohort, separately record true exact count from isolated fixture oracle. Change comparator generation while keeping sample bytes unchanged; must return Unknown/unqualified, not numeric zero or user-visible certainty. Retain sample scope/basis, expected label and measured private sample-resource release; authorized estimates cannot attest emptiness.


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
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EB543E5635DF28A54DD6-813FFB0E44 | 12 | requirement_group |
| REQ-EB543E5635DF28A54DD6-6D2BA34116 | 17 | requirement_group |
| TEST-EB543E5635DF28A54DD6-A2E94225D0 | 22 | evidence_group |
| TEST-EB543E5635DF28A54DD6-FEAEA5B23F | 55 | evidence_group |
| TEST-EB543E5635DF28A54DD6-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input ScopedSampleDescriptor, comparator identity and source cut; output qualified bounded summary with provenance or Unknown. Reject stale generation and incomplete required cover before use; never publish hidden-column statistics through ordinary EXPLAIN. Fixture: sampled histogram is usable as estimate only; absence of the bucket is not proof of no matching rows. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate estimates/actuals, maintain exact context, mask confidential labels and invalidate stale observations; existing IDs REQ-EB543E5635DF28A54DD6-813FFB0E44, REQ-EB543E5635DF28A54DD6-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Accept scoped approved read/sample evidence supplied to query, and resource/cut context through allowlisted contracts, not direct telemetry/observability backend or adaptive dependency. Return bounded typed estimated/observed/Unknown input to optimizer; no expensive validation scan or decision solely to fill a histogram. Scope/policy mismatch refuses detail and cannot certify empty coverage or publish hidden cardinality.; existing IDs TEST-EB543E5635DF28A54DD6-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Scoped sample with current compatible comparator may inform estimated cost, explicitly not exact row presence. Missing cohort cover or stale generation is Unknown, not zero or proof of no matching rows; release sample lease and hide unauthorized measurements. Retry only authorized comparable fresh evidence, or plan without metric; no provider scan widening or redacted-number leakage. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: With authorized field F at cut C and matching comparator, record declared estimated selectivity from complete synthetic sampled cohort, separately record true exact count from isolated fixture oracle. Change comparator generation while keeping sample bytes unchanged; must return Unknown/unqualified, not numeric zero or user-visible certainty. Retain sample scope/basis, expected label and measured private sample-resource release; authorized estimates cannot attest emptiness.; existing IDs TEST-EB543E5635DF28A54DD6-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EB543E5635DF28A54DD6-813FFB0E44, REQ-EB543E5635DF28A54DD6-6D2BA34116 and existing verification identifiers TEST-EB543E5635DF28A54DD6-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized bounded samples and versioned snapshot/control context → typed scoped summaries.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [cost.contract.md](cost.contract.md) · [explain.contract.md](../explain.contract.md).

### Normative behaviour and paired acceptance

**REQ-EB543E5635DF28A54DD6-R153-01.** MUST distinguish observed and estimated values and invalidate stale context

**TEST-EB543E5635DF28A54DD6-R153-01 (NotRun; verifies REQ-EB543E5635DF28A54DD6-R153-01).** NotRun: Supply measured sample from generation A for plan at B; verify stale evidence rejected, not treated as current observation.

**REQ-EB543E5635DF28A54DD6-R153-02.** MUST remove confidential labels and refuse unapproved sampling

**TEST-EB543E5635DF28A54DD6-R153-02 (NotRun; verifies REQ-EB543E5635DF28A54DD6-R153-02).** NotRun: Deny hidden field statistics while sample grant covers public field; verify no hidden labels/counts and no expanded provider query.

### Applicability and remaining decisions

Scoped statistics only; not plan selection, monitoring authority or unrestricted provider sampling.

**Open before D4:** Independent scope and drift fixture remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
