---
document_id: "SDB-DOC-0DFD7B8AC7F385C5FA52"
title: "Rust contract: crates/samueldb-adaptive/src/intelligence.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/intelligence.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/intelligence.contract.md"
implementation_path: "crates/samueldb-adaptive/src/intelligence.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0DFD7B8AC7F385C5FA52-813FFB0E44","REQ-0DFD7B8AC7F385C5FA52-6D2BA34116","REQ-0DFD7B8AC7F385C5FA52-R154-01","REQ-0DFD7B8AC7F385C5FA52-R154-02"]
test_ids: ["TEST-0DFD7B8AC7F385C5FA52-A2E94225D0","TEST-0DFD7B8AC7F385C5FA52-E3641F06A0","TEST-0DFD7B8AC7F385C5FA52-66BC268FF8","TEST-0DFD7B8AC7F385C5FA52-R154-01","TEST-0DFD7B8AC7F385C5FA52-R154-02"]
referenced_requirement_ids: ["F52","F74"]
prior_document_sha256: "50dfe20a78e0a36d478f4896affbf646eeb1f4ea53f2cbef65bdf6a481ea49c8"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "388f378393f6fe81c7f29bb20ae546d65bec98fe8b8bc6cfb47ba14dcc262b70"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0DFD7B8AC7F385C5FA52-813FFB0E44","REQ-0DFD7B8AC7F385C5FA52-6D2BA34116"],"dependency":["TEST-0DFD7B8AC7F385C5FA52-66BC268FF8"],"verification":["TEST-0DFD7B8AC7F385C5FA52-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-0DFD7B8AC7F385C5FA52-R154-01","test":"TEST-0DFD7B8AC7F385C5FA52-R154-01","status":"NotRun"},{"requirement":"REQ-0DFD7B8AC7F385C5FA52-R154-02","test":"TEST-0DFD7B8AC7F385C5FA52-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-adaptive/src/intelligence.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/intelligence.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Redacted signals, authorized policies and approved operation classes → bound canary or recommendation

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate observe/plan/authorize/canary/commit, require exactness and fallback evidence

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied or StalePlan; no hidden optimizing downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unsafe semantic optimization cannot activate even when faster
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Controller coordinates notifications and qualified proposals, never owns catalog writes or treats provider metrics as authority. Separate advisory, approved trial, active change and independently measured result. Exposure of scoped recommendations does not grant raw workload visibility.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ApprovedControlPolicy, immutable evidence and candidate advice; output owner-routed recommendation status, never an effect. Match scope and declared operation, then distinguish report, controlled shadow and separately authorized adoption. Withdraw stale recommendation rights before publication. Fixture: candidate with failed parity is rejected even if latency improves; advice alone mints no writer grant.

## Paired interface R090 · C12

[Integration rule C12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c12) · [Counterpart](../../../crates/samueldb-adaptive/src/anomaly.contract.md).

C12 consumer of adaptive/anomaly. Check signal scope, current generation and qualified evidence before proposing advice, and independently require action-specific trial/actuation gates. Record signal as diagnostic not property violation proof. Fixture: current redacted anomaly can justify investigating a shadow proposal; an Unknown or stale signal cannot start repartition or bypass rollback policy.

## Implementation acceptance R097-QUERY-01

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D01 same signal, different permission. Feed a qualifying scoped anomaly with matching cohort and complete detector evidence into explicitly observation-only intelligence. Valid advice may appear, but attestation records zero shadow starts. Control replay same signal after policy epoch advances prohibiting that evidence use; stop the recommendation path under current scope and clean sample lease without attempting actuation or retroactively relabeling the old observation.

## End-to-end schedule R101-Q07-2

[Implementation schedule Q07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q07) · [Step 1](../../../crates/samueldb-adaptive/src/anomaly.contract.md#end-to-end-schedule-r101-q07-1) · [Step 3](../../../crates/samueldb-adaptive/src/partition_advisor.contract.md#end-to-end-schedule-r101-q07-3). Documentary acceptance only; not executed.

Q07 role 2. Use same scope/current generation and known qualifying signal to request analysis from independently admitted advisory port. Control Unknown or expired evidence under new generation cannot become authority by score blending. Drop unmatched observation scratch, produce diagnostic eligibility or unknown only, no worker/partition change.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Collect current scoped anomaly evidence class, horizon/generation, matching policy decision and advisory-port dispatch count before proposing analysis. Independent fixture treats verified comparable skew as eligible for review and missing mandatory sample as Unknown. A score merger silently converting Unknown into proof, starting a worker without scope or reporting detached forecasts as observed truth blocks qualification.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Read scoped measurements/recommendations via allowed observability, query, governance and bounded resource inputs; separate private policy/basis filtering from owner-facing proposal. A signal or forecast is not actuation authority; transfer qualified advice only through admitted operation owner after current scope checks. Stale/Unknown evidence or missed parity refuses promotion, never calls catalog/index implementation or mutates policy to achieve a metric.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Known scoped signal under current approval can be routed to independent authorized advisory analysis. Unknown or revoked evidence refuses routing/actuation and discards private policy-sensitive payload; no hidden transport or action scheduling. Retry via qualifying new signal and current explicit stage permission, not allowing predicted urgency or previously issued advice to override policy.

## Master clause reconciliation R119 M17-007

[Pinned master clause M17-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L914-L914) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m17-007). Reviewed-partial; design only, runtime NotRun.

Distinguish planned index selection, discarded candidate attempt, actual scoped refinement and reference-only fallback in utilization evidence. A cached template and cheaper estimate are not observed hits and cannot justify retirement. Keep failure/cleanup population and retained reader evidence scoped so cold use cannot be inferred from only released rows.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later scoped advisory orchestration, not G1-V release evidence. Require explicit observation, trial and actuation gate results plus qualified parity and current owner-generation witness. Requalify action-specific authority on transition. While gated the façade cannot start shadows, modify policy, expand read scope or auto-switch storage/indexes, and no optimized claim substitutes for passing baseline reference gates.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted query/storage-api/governance/observability/resource/error ports for governed advice and trial coordination; avoid reverse provider or frontend implementation dependencies. Recommendation producer owns proposal, while independent physical owner/approval gate owns actuation. Stale cohort, unknown parity or missing current approval refuses switch and preserves active configuration, never combining diagnostic confidence with effect authority.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Route one observed current-scope anomaly signal with qualifying complete basis to a separately allowed advisory analysis; independently verify accepted advisor request and zero physical effects. Control identical signal data but Unknown coverage or older policy generation: refuse actionable routing, not score-blend missing evidence. Retain permission/role checks, sanitized diagnostic and trial/actuation counters as distinct records.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0DFD7B8AC7F385C5FA52-813FFB0E44 | 12 | requirement_group |
| REQ-0DFD7B8AC7F385C5FA52-6D2BA34116 | 17 | requirement_group |
| TEST-0DFD7B8AC7F385C5FA52-A2E94225D0 | 22 | evidence_group |
| TEST-0DFD7B8AC7F385C5FA52-E3641F06A0 | 55 | evidence_group |
| TEST-0DFD7B8AC7F385C5FA52-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input ApprovedControlPolicy, immutable evidence and candidate advice; output owner-routed recommendation status, never an effect. Match scope and declared operation, then distinguish report, controlled shadow and separately authorized adoption. Withdraw stale recommendation rights before publication. Fixture: candidate with failed parity is rejected even if latency improves; advice alone mints no writer grant. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate observe/plan/authorize/canary/commit, require exactness and fallback evidence; existing IDs REQ-0DFD7B8AC7F385C5FA52-813FFB0E44, REQ-0DFD7B8AC7F385C5FA52-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use permitted query/storage-api/governance/observability/resource/error ports for governed advice and trial coordination; avoid reverse provider or frontend implementation dependencies. Recommendation producer owns proposal, while independent physical owner/approval gate owns actuation. Stale cohort, unknown parity or missing current approval refuses switch and preserves active configuration, never combining diagnostic confidence with effect authority.; existing IDs TEST-0DFD7B8AC7F385C5FA52-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Known scoped signal under current approval can be routed to independent authorized advisory analysis. Unknown or revoked evidence refuses routing/actuation and discards private policy-sensitive payload; no hidden transport or action scheduling. Retry via qualifying new signal and current explicit stage permission, not allowing predicted urgency or previously issued advice to override policy. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Route one observed current-scope anomaly signal with qualifying complete basis to a separately allowed advisory analysis; independently verify accepted advisor request and zero physical effects. Control identical signal data but Unknown coverage or older policy generation: refuse actionable routing, not score-blend missing evidence. Retain permission/role checks, sanitized diagnostic and trial/actuation counters as distinct records.; existing IDs TEST-0DFD7B8AC7F385C5FA52-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0DFD7B8AC7F385C5FA52-813FFB0E44, REQ-0DFD7B8AC7F385C5FA52-6D2BA34116 and existing verification identifiers TEST-0DFD7B8AC7F385C5FA52-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Governed observations and trial/operation policies → orchestrated advice or owner-directed trial request. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

### Normative behaviour and paired acceptance

**REQ-0DFD7B8AC7F385C5FA52-R154-01.** MUST require distinct current grants at each named stage, never derive actuation authority from observation

**TEST-0DFD7B8AC7F385C5FA52-R154-01 (NotRun; verifies REQ-0DFD7B8AC7F385C5FA52-R154-01).** Observation and display granted, trial and actuation denied: orchestrator returns advice only; no deployment/provider invocation. (NotRun).

**REQ-0DFD7B8AC7F385C5FA52-R154-02.** MUST preserve parity and generation evidence across transition

**TEST-0DFD7B8AC7F385C5FA52-R154-02 (NotRun; verifies REQ-0DFD7B8AC7F385C5FA52-R154-02).** Canary qualifies at generation g5, source changes to g6 before owner action; no promotion through old evidence; request explicit requalification. (NotRun).

### Applicability and remaining decisions

Later scoped orchestration, not G1-V evidence. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
