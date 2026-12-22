---
document_id: "SDB-DOC-9D2E9E70BDF59D0E14D6"
title: "Rust contract: crates/samueldb-cli/src/commands/diagnostics.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cli/src/commands/diagnostics.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/diagnostics.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/diagnostics.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9D2E9E70BDF59D0E14D6-813FFB0E44","REQ-9D2E9E70BDF59D0E14D6-6D2BA34116","REQ-9D2E9E70BDF59D0E14D6-R154-01","REQ-9D2E9E70BDF59D0E14D6-R154-02"]
test_ids: ["TEST-9D2E9E70BDF59D0E14D6-A2E94225D0","TEST-9D2E9E70BDF59D0E14D6-1559B87472","TEST-9D2E9E70BDF59D0E14D6-462CB555EF","TEST-9D2E9E70BDF59D0E14D6-R154-01","TEST-9D2E9E70BDF59D0E14D6-R154-02"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "9e41be797f6094f241f78b295d987c70eff11141fdcd300e918d1b525e07af83"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9bf028e6e73c0651f6349eb8b8e9210bbb66f85b3c39157b790e1e273202ea48"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9D2E9E70BDF59D0E14D6-813FFB0E44","REQ-9D2E9E70BDF59D0E14D6-6D2BA34116"],"dependency":["TEST-9D2E9E70BDF59D0E14D6-462CB555EF"],"verification":["TEST-9D2E9E70BDF59D0E14D6-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-9D2E9E70BDF59D0E14D6-R154-01","test":"TEST-9D2E9E70BDF59D0E14D6-R154-01","status":"NotRun"},{"requirement":"REQ-9D2E9E70BDF59D0E14D6-R154-02","test":"TEST-9D2E9E70BDF59D0E14D6-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-cli/src/commands/diagnostics.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/diagnostics.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped runtime/case evidence → bounded redacted diagnostic/typed output

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Suppress unauthorized details; no fabricated success

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Malformed or sensitive fixture cannot appear in emitted diagnostic; cap cardinality
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Collect only authorized evidence; attach owner snapshot coordinates per field. An independently sampled group isn't a coherent global cut. A counter sample timeout is unavailable, not zero.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M28-006](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m28-006).

Plan Explorer distinguishes estimated explain from measured execution; absent explicit execute permission it requests the estimate-only path. An unsupported estimate for a mutating statement refuses, rather than running the statement to fabricate timings. Result projection omits hidden predicate literals and inaccessible object names.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BuildDiagnosticSnapshot(case scope, approved observation set, byte/work ceiling) → scoped report or explicit unavailable evidence.** Admit each named source with a scoped lease, capture its generation independently, then project before merging. Two measurements at generations 7 and 8 both retain provenance and cannot be labeled one coherent cut. Release the first lease if the second source refuses; do not print an unapproved partial report.

## Paired interface R089 · O10

[Integration rule O10](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o10) · [Counterpart](../../../../crates/samueldb-observability/src/metrics.contract.md).

**O10 consumer ← Observability Metrics (crates/samueldb-observability/src/metrics.rs).** Preserve sample-generation and coverage evidence in the scoped report. Counts from different emitter generations are displayed separately or refused for an exact delta; a restart cannot become negative errors or inferred zero. Release acquired observations when one required source refuses.

## Implementation acceptance R096-OPS-05

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C05.** Capture a named permitted diagnostic set from sources observed at cuts 10 and 11. A complete compatible single-cut run may state coherent coverage; the mixed-cut run must label separate observations and omit any unsupported delta. Dictated source timeout never implies an observed zero. Drop already acquired sample leases when required coverage fails.

## End-to-end schedule R101-O05-3

[Implementation schedule O05](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o05) · [Step 1](../../../../crates/samueldb-observability/src/logging.contract.md#end-to-end-schedule-r101-o05-1) · [Step 2](../../../../crates/samueldb-observability/src/metrics.contract.md#end-to-end-schedule-r101-o05-2). Documentary acceptance only; not executed.

**O05 · Compare observables.** Render measured counters and known trace/log findings under exact evidence scope, preserving generation resets and omitting prohibited correlators. Mixed generations do not support a coherent delta; if required sample is missing, report unavailable rather than zero. Release all captures when output ends or fails.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Mixed-generation report sign-off.** Compare separately captured owner counters at known generations with actual rendered report. One missing source or changed generation cannot be reported as zero or a coherent delta. Verify reported availability and separately approved scope, disposal of sampled evidence and no change in underlying observation owner counters.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Gather allowed DiagnosticSnapshot/qualified source evidence under current scoped request and bounded lease; include source generations before projecting observed versus estimated facts. Send approved projection to output, not raw private observations. Missing source coverage cannot become zero or coherent single-cut evidence and is reported as unavailable/refused by applicable profile.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** If a required observation is missing or measured at another generation, mark unavailable/mixed rather than observed zero or coherent coverage. If audience permission changes before output, discard report and release sample leases without perturbing the monitored worker or authoritative outcome. Retry only a current scoped capture, not cached private samples or an inferred estimate posing as fact.

## Master clause reconciliation R119 M25-016

[Pinned master clause M25-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1176-L1176) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m25-016). Reviewed-partial; design only, runtime NotRun.

Any diagnostics command must declare observed versus estimated modes and separately scope requested detail and execution. An inspect-only mode cannot run the action to collect timings or reveal denied row identity. Partial sources and mixed cuts remain marked; prevent a coherent snapshot claim from merely rendering all available fields together.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Finite diagnostics is optional even when G1-V resource evidence is required internally. Qualify per owner observation source, authorized projection and coherent generation/cut with unavailable-vs-zero control. Without proof disable unsupported fields/modes or report explicit unavailable; requalify on source, scope or output-profile change without publishing possible hidden measurements.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** CLI may consume observability DiagnosticSnapshot and qualified scoped client/core views. It must not add direct transaction, security, storage or platform inspection imports to retrieve hidden counters or prove readiness. Mixed/missing owner evidence is projected as such; a report block cannot invoke user work or synthesize known decision.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Diagnostic cut worksheet.** Fixture sources provide observed count 0 at generation G and unavailable source at G+1. Independent expected report marks a missing measurement unavailable, and cannot display a synthetic coherent G delta using later generation. Capture raw permitted envelope and source snapshot refs alongside failure-path release; hide scoped fields when narrower audience cannot see them.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-cli/src/commands/diagnostics.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9D2E9E70BDF59D0E14D6-813FFB0E44 | 12 | requirement_group |
| REQ-9D2E9E70BDF59D0E14D6-6D2BA34116 | 17 | requirement_group |
| TEST-9D2E9E70BDF59D0E14D6-A2E94225D0 | 22 | evidence_group |
| TEST-9D2E9E70BDF59D0E14D6-1559B87472 | 61 | evidence_group |
| TEST-9D2E9E70BDF59D0E14D6-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: **BuildDiagnosticSnapshot(case scope, approved observation set, byte/work ceiling) → scoped report or explicit unavailable evidence.** Admit each named source with a scoped lease, capture its generation independently, then project before merging. Two measurements at generations 7 and 8 both retain provenance and cannot be labeled one coherent cut. Release the first lease if the second source refuses; do not print an unapproved partial report. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts; existing IDs REQ-9D2E9E70BDF59D0E14D6-813FFB0E44, REQ-9D2E9E70BDF59D0E14D6-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: **Dependency guard:** CLI may consume observability DiagnosticSnapshot and qualified scoped client/core views. It must not add direct transaction, security, storage or platform inspection imports to retrieve hidden counters or prove readiness. Mixed/missing owner evidence is projected as such; a report block cannot invoke user work or synthesize known decision.; existing IDs TEST-9D2E9E70BDF59D0E14D6-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: **Failure decisions:** If a required observation is missing or measured at another generation, mark unavailable/mixed rather than observed zero or coherent coverage. If audience permission changes before output, discard report and release sample leases without perturbing the monitored worker or authoritative outcome. Retry only a current scoped capture, not cached private samples or an inferred estimate posing as fact. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Diagnostic cut worksheet.** Fixture sources provide observed count 0 at generation G and unavailable source at G+1. Independent expected report marks a missing measurement unavailable, and cannot display a synthetic coherent G delta using later generation. Capture raw permitted envelope and source snapshot refs alongside failure-path release; hide scoped fields when narrower audience cannot see them.; existing IDs TEST-9D2E9E70BDF59D0E14D6-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9D2E9E70BDF59D0E14D6-813FFB0E44, REQ-9D2E9E70BDF59D0E14D6-6D2BA34116 and existing verification identifiers TEST-9D2E9E70BDF59D0E14D6-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded redacted projection of diagnostic evidence and terminal status.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-9D2E9E70BDF59D0E14D6-R154-01.** MUST apply scope filtering before output and cardinality allocation; never expose hidden fields through labels or unbounded raw details

**TEST-9D2E9E70BDF59D0E14D6-R154-01 (NotRun; verifies REQ-9D2E9E70BDF59D0E14D6-R154-01).** NotRun: inject secret-valued diagnostic label and 100 synthetic labels beyond configured cap; assert bounded output with no secret

**REQ-9D2E9E70BDF59D0E14D6-R154-02.** MUST distinguish observed data and estimated values, preserving terminal failures independently of diagnostic collection success

**TEST-9D2E9E70BDF59D0E14D6-R154-02 (NotRun; verifies REQ-9D2E9E70BDF59D0E14D6-R154-02).** NotRun: provide successful metrics retrieval with a failed operation outcome and assert status remains failed rather than healthy-success

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
