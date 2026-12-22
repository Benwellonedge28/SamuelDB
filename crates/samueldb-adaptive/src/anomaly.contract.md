---
document_id: "SDB-DOC-40BB44136B9D1572A829"
title: "Rust contract: crates/samueldb-adaptive/src/anomaly.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/anomaly.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/anomaly.contract.md"
implementation_path: "crates/samueldb-adaptive/src/anomaly.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-40BB44136B9D1572A829-9E73E878F3","REQ-40BB44136B9D1572A829-53D0C7ED15","REQ-40BB44136B9D1572A829-R154-01","REQ-40BB44136B9D1572A829-R154-02"]
test_ids: ["TEST-40BB44136B9D1572A829-2B1D6194EB","TEST-40BB44136B9D1572A829-1407B53B47","TEST-40BB44136B9D1572A829-EB5F2AB0C0","TEST-40BB44136B9D1572A829-R154-01","TEST-40BB44136B9D1572A829-R154-02"]
referenced_requirement_ids: ["F52","F74","P076"]
prior_document_sha256: "0082b3d7fae2423cac7ad098414ac67c6ea119878da1004907bc653465eee2ac"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d674c8adc3e59be7df61f18aacd6a94e8a2f626a20d962a171a40cf578792ff3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-40BB44136B9D1572A829-9E73E878F3","REQ-40BB44136B9D1572A829-53D0C7ED15"],"dependency":["TEST-40BB44136B9D1572A829-EB5F2AB0C0"],"verification":["TEST-40BB44136B9D1572A829-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-40BB44136B9D1572A829-R154-01","test":"TEST-40BB44136B9D1572A829-R154-01","status":"NotRun"},{"requirement":"REQ-40BB44136B9D1572A829-R154-02","test":"TEST-40BB44136B9D1572A829-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-adaptive/src/anomaly.rs

**Revision 043 P076:** [Candidate refinement](../../../docs/implementation/243-p076-anomaly-classification.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/anomaly.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped sanitized metric series and declared detector → confidence-tagged advisory

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compare qualified rate/quality window and redact underlying data

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence when samples or authority missing

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Synthetic noisy workload does not create corruption or repair decision
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Emit a qualified telemetry anomaly versus a comparable baseline with observation quality and conservative class. Resource shifts, clock resets or unreported failures cannot be promoted to corruption evidence. Integrity response requires independent verification by the owning subsystem.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedCompleteObservationWindow and versioned baseline; output private advisory signal with basis or Unknown. Validate authorized sample scope, comparable units and data-quality coverage before comparing; no presentation of causal claim from threshold trip. Fixture: one qualified elevated observation can flag a deviation, while a telemetry outage is Unknown, not zero traffic.

## Paired interface R090 · C12

[Integration rule C12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c12) · [Counterpart](../../../crates/samueldb-adaptive/src/intelligence.contract.md).

C12 producer for adaptive/intelligence. Under scoped comparable measurements return an advisory signal with evidence basis, measurement class and Unknown if any necessary observation unavailable. Do not claim causation, index permission or actuation. Fixture: verified deviation may trigger recommendation review; stale health sample during outage is unproved, not a zero-rate signal.

## Implementation acceptance R095-QUERY-24

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B24 measured zero versus telemetry gap. Authorized detector gets equally shaped scope windows with first carrying complete observed-zero evidence and second missing a mandatory bin. Deliver distinct status and recomputation basis; missing window is Unknown, not zero usage or anomaly correction actuator. Redact raw observations on release and drop expired sample windows.

## End-to-end schedule R101-Q07-1

[Implementation schedule Q07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q07) · [Step 2](../../../crates/samueldb-adaptive/src/intelligence.contract.md#end-to-end-schedule-r101-q07-2) · [Step 3](../../../crates/samueldb-adaptive/src/partition_advisor.contract.md#end-to-end-schedule-r101-q07-3). Documentary acceptance only; not executed.

Q07 role 1. Optional scoped observation fixture confirms comparable high skew across qualified windows and qualified detector reports advisory signal, not causal conclusion. Remove mandatory interval sample as control, output Unknown rather than zero demand. Retain approved aggregates and sanitized evidence, no placement or routing effect.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record detector/version, approved comparable windows, actual sample statuses and typed output class. Independent replay of matching high-skew fixture can justify a bounded deviation signal, while deleting a mandatory observation yields Unknown. Treating a missing or unauthorized interval as observed zero, inferring causation from threshold trip, or triggering actuation on signal alone blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Receive authorized scoped observations and declared baseline through approved observability/resource edges, then match generation, unit and interval cover before comparing. Send only sanitized signal/Unknown with evidence class to intelligence/advisory owner. Missing interval or stale cohort stops diagnosis of deviation and may not imply low load, causal proof, a shadow reservation or actuation capability.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Fully comparable authorized sample windows can yield an advisory signal tied to current detector and evidence class. Missing mandatory interval or incompatible generation returns Unknown, releasing sample lease and never causing auto-remediation. Retry by collecting independently qualified current evidence, not treating gaps as zero or applying a previously authorized action to an unrelated tenant/source.

## Master clause reconciliation R117 M17-011

[Pinned master clause M17-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L918-L918) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m17-011). Reviewed-partial; design only, runtime NotRun.

Treat suspected regression evidence as a calibrated comparison within a frozen cohort, not a cause or safe rollback conclusion. Compare measured outcomes with the same authorization-, resource- and completeness-class baseline; include cancellation and missing observations according to declared status semantics. On generation or cohort mismatch, withhold actionable regression outcome instead of asserting no regression or applying a prior rollback.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional scoped detector, never required for synthetic G1-V. Require approved comparable observation windows, exact generation/units, verified measured-vs-gap controls and no action on stale or Unknown signal. Requalify detector or cohort changes independently. Until then do not advertise anomaly detection, infer zero from missing telemetry or treat alerts as resource/actuation authority.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume qualified scoped observation and generation through allowed observability/resource/governance inputs, with query metrics only via approved query evidence. Do not reach through provider/cache internals or register ambient collectors. Detector owns advisory signal, not switch/rollback authority. Unknown window or invalid scope yields no actionable diagnosis and cannot be used to infer zero traffic.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

For independently enabled synthetic advisory profile freeze detector comparison on three complete matching observation windows and exercise one known elevated authorized window with its declared fixture threshold. Independent labels distinguish measured deviation from causal claim. Remove required sample as control: Unknown rather than observed zero or healthy. Retain scope/generation, complete-window witness and actual recommendation/actuation counters, with no actuation on either branch.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L61: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-40BB44136B9D1572A829-9E73E878F3 | 14 | requirement_group |
| REQ-40BB44136B9D1572A829-53D0C7ED15 | 19 | requirement_group |
| TEST-40BB44136B9D1572A829-2B1D6194EB | 24 | evidence_group |
| TEST-40BB44136B9D1572A829-1407B53B47 | 57 | evidence_group |
| TEST-40BB44136B9D1572A829-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R088; L38: Input ScopedCompleteObservationWindow and versioned baseline; output private advisory signal with basis or Unknown. Validate authorized sample scope, comparable units and data-quality coverage before comparing; no presentation of causal claim from threshold trip. Fixture: one qualified elevated observation can flag a deviation, while a telemetry outage is Unknown, not zero traffic. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Compare qualified rate/quality window and redact underlying data; existing IDs REQ-40BB44136B9D1572A829-9E73E878F3, REQ-40BB44136B9D1572A829-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R128; L92: Consume qualified scoped observation and generation through allowed observability/resource/governance inputs, with query metrics only via approved query evidence. Do not reach through provider/cache internals or register ambient collectors. Detector owns advisory signal, not switch/rollback authority. Unknown window or invalid scope yields no actionable diagnosis and cannot be used to infer zero traffic.; existing IDs TEST-40BB44136B9D1572A829-EB5F2AB0C0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R115; L74: Fully comparable authorized sample windows can yield an advisory signal tied to current detector and evidence class. Missing mandatory interval or incompatible generation returns Unknown, releasing sample lease and never causing auto-remediation. Retry by collecting independently qualified current evidence, not treating gaps as zero or applying a previously authorized action to an unrelated tenant/source. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R135; L98: For independently enabled synthetic advisory profile freeze detector comparison on three complete matching observation windows and exercise one known elevated authorized window with its declared fixture threshold. Independent labels distinguish measured deviation from causal claim. Remove required sample as control: Unknown rather than observed zero or healthy. Retain scope/generation, complete-window witness and actual recommendation/actuation counters, with no actuation on either branch.; existing IDs TEST-40BB44136B9D1572A829-EB5F2AB0C0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-40BB44136B9D1572A829-9E73E878F3, REQ-40BB44136B9D1572A829-53D0C7ED15 and existing verification identifiers TEST-40BB44136B9D1572A829-EB5F2AB0C0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped sanitized measured metric series, detector edition and comparable window → confidence-tagged advice. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [243-p076-anomaly-classification.md](../../../docs/implementation/243-p076-anomaly-classification.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-40BB44136B9D1572A829-R154-01.** MUST distinguish measured zero, missing and stale detector input

**TEST-40BB44136B9D1572A829-R154-01 (NotRun; verifies REQ-40BB44136B9D1572A829-R154-01).** Window samples [4,Unknown,6] must not become [4,0,6]; withhold detector confidence requiring complete sample evidence. (NotRun).

**REQ-40BB44136B9D1572A829-R154-02.** MUST not infer corruption or trigger repair from statistical anomaly

**TEST-40BB44136B9D1572A829-R154-02 (NotRun; verifies REQ-40BB44136B9D1572A829-R154-02).** Synthetic spike 10→100 from authorized comparable cohort may flag anomaly but no repair call or corruption verdict; compare stale generation variant refuses. (NotRun).

### Applicability and remaining decisions

Optional advisory detector independent G1-V. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
