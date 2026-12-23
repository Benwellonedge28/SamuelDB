---
document_id: "SDB-DOC-E81FE290E1DCA5B518C7"
title: "Rust contract: crates/samueldb-adaptive/src/recommendation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/recommendation.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/recommendation.contract.md"
implementation_path: "crates/samueldb-adaptive/src/recommendation.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E81FE290E1DCA5B518C7-813FFB0E44","REQ-E81FE290E1DCA5B518C7-6D2BA34116","REQ-E81FE290E1DCA5B518C7-R154-01","REQ-E81FE290E1DCA5B518C7-R154-02","REQ-E81FE290E1DCA5B518C7-R165-01","REQ-E81FE290E1DCA5B518C7-R193-01","REQ-E81FE290E1DCA5B518C7-R195-01","REQ-E81FE290E1DCA5B518C7-R196-01","REQ-E81FE290E1DCA5B518C7-R233-01"]
test_ids: ["TEST-E81FE290E1DCA5B518C7-A2E94225D0","TEST-E81FE290E1DCA5B518C7-1559B87472","TEST-E81FE290E1DCA5B518C7-A565AFE1CA","TEST-E81FE290E1DCA5B518C7-R154-01","TEST-E81FE290E1DCA5B518C7-R154-02","TEST-E81FE290E1DCA5B518C7-R165-01","TEST-E81FE290E1DCA5B518C7-R193-01","TEST-E81FE290E1DCA5B518C7-R195-01","TEST-E81FE290E1DCA5B518C7-R196-01","TEST-E81FE290E1DCA5B518C7-R233-01"]
referenced_requirement_ids: ["F52","F74","P099"]
prior_document_sha256: "b01f78c1fab4451d9a629b8df128b1228e719c92cb3529e0a47526187b3aa5ce"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8602167c95d5a432951518fc79cecc8f1d13071e65c79d0131d0ad9768ab0bfc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E81FE290E1DCA5B518C7-813FFB0E44","REQ-E81FE290E1DCA5B518C7-6D2BA34116"],"dependency":["TEST-E81FE290E1DCA5B518C7-A565AFE1CA"],"verification":["TEST-E81FE290E1DCA5B518C7-A565AFE1CA"]}}
paired_requirement_tests: [{"requirement":"REQ-E81FE290E1DCA5B518C7-R154-01","test":"TEST-E81FE290E1DCA5B518C7-R154-01","status":"NotRun"},{"requirement":"REQ-E81FE290E1DCA5B518C7-R154-02","test":"TEST-E81FE290E1DCA5B518C7-R154-02","status":"NotRun"},{"requirement":"REQ-E81FE290E1DCA5B518C7-R165-01","test":"TEST-E81FE290E1DCA5B518C7-R165-01","status":"NotRun"},{"requirement":"REQ-E81FE290E1DCA5B518C7-R193-01","test":"TEST-E81FE290E1DCA5B518C7-R193-01","status":"NotRun"},{"requirement":"REQ-E81FE290E1DCA5B518C7-R195-01","test":"TEST-E81FE290E1DCA5B518C7-R195-01","status":"NotRun"},{"requirement":"REQ-E81FE290E1DCA5B518C7-R196-01","test":"TEST-E81FE290E1DCA5B518C7-R196-01","status":"NotRun"},{"requirement":"REQ-E81FE290E1DCA5B518C7-R233-01","test":"TEST-E81FE290E1DCA5B518C7-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Need stable recommendation/decision record representation and exact authorized release role."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/recommendation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/recommendation.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Redacted metrics/window and active profile → evidence-qualified reversible proposal

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Explain expected model, named thresholds, alternative and rollback; does not itself execute

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence or PolicyDenied; preserve prior runtime

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Input trend with uncertain samples cannot rewrite storage/permission policy
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Report proposed typed change, exact matched cohorts, complete coverage, baseline and treatment configured resource profiles, and known failures. Do not rank a treatment preferred when semantic/fault parity or sample evidence is unverified. No claim of application until owning subsystem receipt.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-012), [M17-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-015), [M17-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-018).

Bind recommendation kind, immutable evidence basis and non-authorizing disposition. Equal measurements never make an index recommendation usable as a compaction or partition approval. Changed scope/descriptor preserves old evidence for authorized audit but removes its eligibility as current work.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input CandidateAdvice and frozen evidence generation; output typed advisory disposition keyed to scope, kind and expected owner generation. Record rationale and compatible evidence first, then allow delivery through approved visibility only; no promotion authority produced. Fixture: same generation/evidence can refer to identical advice, but an index recommendation cannot be replayed as permission to repartition.

## Paired interface R089 · Q11

[Integration rule Q11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q11) · [Counterpart](../../../crates/samueldb-adaptive/src/controllers.contract.md).

Q11 · Producer for controllers. Emit scoped advisory artifact with operation kind, measured basis, expected owner generation and documented prerequisites; this is not permit, lease or rollback record. An incorrect action kind refuses reuse. Fixture: IndexAdvice cannot serve as compaction shadow request even where both cite identical measured evidence.

## Implementation acceptance R097-QUERY-03

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D03 action-role replay. Authorized owner reads an index recommendation tagged to immutable cohort C and generation 7. Control use its otherwise valid advice digest as approval for a partition/shadow action: reject kind/authority mismatch and retain generation 7. Keep typed recommendation and owner-stage grant separate in evidence; no actuation, provider reservation or rollback event on either display path.

## End-to-end schedule R098-Q07-1

[Implementation schedule Q07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q07) · [Step 2](../../../crates/samueldb-adaptive/src/controllers.contract.md#end-to-end-schedule-r098-q07-2) · [Step 3](../../../crates/samueldb-adaptive/src/policy.contract.md#end-to-end-schedule-r098-q07-3). Documentary acceptance only; not executed.

Q07/1 advice. Optional approved scoped advisor proposes candidate exact alternative T for workload W, expected owner generation g, comparing against baseline B under fixed cohort. Evidence includes preliminary comparator and cost basis plus no activation. If scope changes before trial, recommendation remains only historical authorized advice; no shadow resources reserved for its stale basis.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For scoped candidate T under baseline B and frozen cohort W, record actual advisory artifact ID, operation tag, expected generation and downstream actuation calls. Independent authorization matrix treats planning, display, trial and adoption as distinct. Replaying identical recommendation for newly forbidden operation/generation, treating estimate as qualifying trial, or creating any unapproved active generation blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build immutable scoped advisory artifact from qualified evidence, named expected generation and versioned action class. Governance checks display, trial and actuation separately; recommendation sends no provider work and owns no active descriptor. Unknown/stale evidence or wrong action kind blocks recommendation reuse, never crossing approval class, treating baseline parity as authority or creating implicit rollback rights.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Matched complete evidence with current scope/generation can produce advisory artifact for its exact operation kind, no build or activation. Changing effect role, losing required proof or replaying advice after policy/generation advance makes it historical/insufficient; drop transient analysis and leave active configuration alone. Retry only new scoped observation/advice review; trial or actuation needs separate approval regardless of advice result.

## Master clause reconciliation R118 M17-022

[Pinned master clause M17-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L936-L936) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-022). Reviewed-partial; design only, runtime NotRun.

Represent recommendation, experimental evidence and owner adoption as separate immutable references, not one mutable approved flag. A qualifying adoption request attaches compatible evidence from all applicable prerequisite stages to the current generation; completing one stage cannot erase another stage's refusal or Unknown. Recommendation rendering/transport never supplies a route to unaudited activation or rollback.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later optional advisory artifacts, no G1-V need for provisioning recommendation executor. Require fixture matching immutable operation kind and workload/generation, actual independent stage approval rechecks and zero actuation under display-only grants. While gated no trial/activation or storage generation changes; unverified basis does not become predictive or automatically executable simply because advisory text exists.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive bounded evidence and policy context via allowlisted query/storage-api/governance/observability/resource, emit immutable scoped advice with explicit expected owner/action. Never link live catalog/index/storage mutation owner to dispatch from approval-looking artifact. Stale or incomplete advice can be reported only as historical/unsupported under scope, with no work reservation, generation change or rollback creation.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Form one immutable scoped IndexAdvice for expected owner generation g based on reviewed comparator and matched workload evidence. Independent role/scope table may display that exact advice but must reject replay as CompactionAdvice or as direct trial permission under current roles. Retain advice identity, evidence digest, unrelated action refusal and zero actuation counters; no report claims a new index exists.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E81FE290E1DCA5B518C7-813FFB0E44 | 12 | requirement_group |
| REQ-E81FE290E1DCA5B518C7-6D2BA34116 | 17 | requirement_group |
| TEST-E81FE290E1DCA5B518C7-A2E94225D0 | 22 | evidence_group |
| TEST-E81FE290E1DCA5B518C7-1559B87472 | 61 | evidence_group |
| TEST-E81FE290E1DCA5B518C7-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: Input CandidateAdvice and frozen evidence generation; output typed advisory disposition keyed to scope, kind and expected owner generation. Record rationale and compatible evidence first, then allow delivery through approved visibility only; no promotion authority produced. Fixture: same generation/evidence can refer to identical advice, but an index recommendation cannot be replayed as permission to repartition. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Explain expected model, named thresholds, alternative and rollback; does not itself execute; existing IDs REQ-E81FE290E1DCA5B518C7-813FFB0E44, REQ-E81FE290E1DCA5B518C7-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Receive bounded evidence and policy context via allowlisted query/storage-api/governance/observability/resource, emit immutable scoped advice with explicit expected owner/action. Never link live catalog/index/storage mutation owner to dispatch from approval-looking artifact. Stale or incomplete advice can be reported only as historical/unsupported under scope, with no work reservation, generation change or rollback creation.; existing IDs TEST-E81FE290E1DCA5B518C7-A565AFE1CA | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: Matched complete evidence with current scope/generation can produce advisory artifact for its exact operation kind, no build or activation. Changing effect role, losing required proof or replaying advice after policy/generation advance makes it historical/insufficient; drop transient analysis and leave active configuration alone. Retry only new scoped observation/advice review; trial or actuation needs separate approval regardless of advice result. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R135; L102: Form one immutable scoped IndexAdvice for expected owner generation g based on reviewed comparator and matched workload evidence. Independent role/scope table may display that exact advice but must reject replay as CompactionAdvice or as direct trial permission under current roles. Retain advice identity, evidence digest, unrelated action refusal and zero actuation counters; no report claims a new index exists.; existing IDs TEST-E81FE290E1DCA5B518C7-A565AFE1CA | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E81FE290E1DCA5B518C7-813FFB0E44, REQ-E81FE290E1DCA5B518C7-6D2BA34116 and existing verification identifiers TEST-E81FE290E1DCA5B518C7-A565AFE1CA are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Immutable governed evidence and action context → recommendation with alternative and rollback basis. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-E81FE290E1DCA5B518C7-R154-01.** MUST bind proposed operation, expected generation and measured evidence to artifact

**TEST-E81FE290E1DCA5B518C7-R154-01 (NotRun; verifies REQ-E81FE290E1DCA5B518C7-R154-01).** Compression recommendation generated for g3 cannot be reinterpreted as partition move or apply to g4; new evidence/review needed. (NotRun).

**REQ-E81FE290E1DCA5B518C7-R154-02.** MUST keep advice immutable and distinct from authorization and actual outcome

**TEST-E81FE290E1DCA5B518C7-R154-02 (NotRun; verifies REQ-E81FE290E1DCA5B518C7-R154-02).** Display-only grant renders recommendation; verify recommendation identifier exists but no trial, commit, outcome or rollback receipt is minted. (NotRun).

### Applicability and remaining decisions

Later optional advisory artifact. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [observation.contract.md](observation.contract.md) · [policy.contract.md](policy.contract.md) · [index_advisor.contract.md](index_advisor.contract.md).

**REQ-E81FE290E1DCA5B518C7-R165-01.** MUST qualify read-only recommendation with named data scope, comparable observation cut/input generation and owner admission basis, preserving reason and uncertainty. Stale recommendation or insufficient measurements stays advisory/unqualified, not activation.

**TEST-E81FE290E1DCA5B518C7-R165-01 (NotRun; verifies REQ-E81FE290E1DCA5B518C7-R165-01).** NotRun: An index marked favorable uses sample from pre-change declared comparator and does not match current generation. Return stale advisory with no index build/open, provider callback or plan publication.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

An advisory result carries the exact observation seal, metric units, owner generation, proposed action, prerequisites and estimated deltas distinct from current measured values. Compute drafts privately; emit one non-authorizing proposal only after comparison succeeds. If measurements change, retain old evidence as stale; do not mutate the original proposal into an apparently current one.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [400-r059-adaptive-policy-contract.md](../../../docs/implementation/400-r059-adaptive-policy-contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-E81FE290E1DCA5B518C7-R193-01.** The proposal MUST include an evidence-bound no-change comparison and retain its original evaluation cut across delivery retries.

**TEST-E81FE290E1DCA5B518C7-R193-01 (NotRun; verifies REQ-E81FE290E1DCA5B518C7-R193-01).** A proposal from cut C reports estimated memory delta −12; new cut D measures +3 actual usage. A retry of C must return C-labelled estimate or scoped stale refusal, never present −12 as D measurement. No dispatch.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Need stable recommendation/decision record representation and exact authorized release role..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Form(kind,baselineWitness,candidateWitness,comparison,evidencePrerequisites,grant)→Advisory or InsufficientEvidence. Both exact matched scope/horizon/units/generations and current authorization must be present. Immutable owned result contains exact fixture recommendation ID, kind, original sealed evidence identity, current expected owner generation, measured baseline/candidate metrics, estimated delta separately, named validation prerequisite and explicit no-change alternative. Result may carry an ineligible reason or qualified favorable alternative; never grant effect. No replacement of previous cut on retry, stale if generation changed. Copy all necessary evidence/typed counts under one parent; no sensitive raw samples.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [policy.contract.md](policy.contract.md) · [workload.contract.md](workload.contract.md).

**REQ-E81FE290E1DCA5B518C7-R195-01.** Recommendation MUST keep measurement and estimate lineage separate and bind exact generation and validation basis before qualified favorable advice.

**TEST-E81FE290E1DCA5B518C7-R195-01 (NotRun; verifies REQ-E81FE290E1DCA5B518C7-R195-01).** AL06 measured current100 vs projected candidate80 => estimated savings20, actual remains100. Later generation changes to actual110; original advice stale, does not relabel20 under new cut. Invalid units refuses comparison. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/recommendation.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E81FE290E1DCA5B518C7-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/recommendation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E81FE290E1DCA5B518C7-R196-01 (NotRun; verifies REQ-E81FE290E1DCA5B518C7-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/recommendation.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-E81FE290E1DCA5B518C7-R233-01.** Immutable exact scope/basis/identity recommendation over measured baseline and measured or estimated candidate as separate carrier; checked signed benefit, explicit no-change, generation and unit binding, no grant of execution. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-E81FE290E1DCA5B518C7-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL06 measured100 vs estimated80 delta20 preserves actual100 and stale context denied. Verify selected actual source and default-off graph separately, no production qualification.
