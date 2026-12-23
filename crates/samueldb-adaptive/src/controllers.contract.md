---
document_id: "SDB-DOC-30BB57503EF2105F292D"
title: "Rust contract: crates/samueldb-adaptive/src/controllers.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/controllers.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/controllers.contract.md"
implementation_path: "crates/samueldb-adaptive/src/controllers.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-30BB57503EF2105F292D-9E73E878F3","REQ-30BB57503EF2105F292D-53D0C7ED15","REQ-30BB57503EF2105F292D-R154-01","REQ-30BB57503EF2105F292D-R154-02","REQ-30BB57503EF2105F292D-R193-01","REQ-30BB57503EF2105F292D-R195-01","REQ-30BB57503EF2105F292D-R196-01","REQ-30BB57503EF2105F292D-R233-01"]
test_ids: ["TEST-30BB57503EF2105F292D-2B1D6194EB","TEST-30BB57503EF2105F292D-A430D5F66D","TEST-30BB57503EF2105F292D-CC7556B990","TEST-30BB57503EF2105F292D-R154-01","TEST-30BB57503EF2105F292D-R154-02","TEST-30BB57503EF2105F292D-R193-01","TEST-30BB57503EF2105F292D-R195-01","TEST-30BB57503EF2105F292D-R196-01","TEST-30BB57503EF2105F292D-R233-01"]
referenced_requirement_ids: ["F74","P077","P099"]
prior_document_sha256: "a60664f39659054fe093638103fd1ea42323f81b453d7aba37e6abc74410a36a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "defa1efbb04256d6ba923f525e5ad459aa92397526185cbb1b880a43e0e79ade"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-30BB57503EF2105F292D-9E73E878F3","REQ-30BB57503EF2105F292D-53D0C7ED15"],"dependency":["TEST-30BB57503EF2105F292D-CC7556B990"],"verification":["TEST-30BB57503EF2105F292D-CC7556B990"]}}
paired_requirement_tests: [{"requirement":"REQ-30BB57503EF2105F292D-R154-01","test":"TEST-30BB57503EF2105F292D-R154-01","status":"NotRun"},{"requirement":"REQ-30BB57503EF2105F292D-R154-02","test":"TEST-30BB57503EF2105F292D-R154-02","status":"NotRun"},{"requirement":"REQ-30BB57503EF2105F292D-R193-01","test":"TEST-30BB57503EF2105F292D-R193-01","status":"NotRun"},{"requirement":"REQ-30BB57503EF2105F292D-R195-01","test":"TEST-30BB57503EF2105F292D-R195-01","status":"NotRun"},{"requirement":"REQ-30BB57503EF2105F292D-R196-01","test":"TEST-30BB57503EF2105F292D-R196-01","status":"NotRun"},{"requirement":"REQ-30BB57503EF2105F292D-R233-01","test":"TEST-30BB57503EF2105F292D-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"The advisory profile remains separate from selecting any auto-dispatch CAS/journal owner interface, controller mode and coverage thresholds."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/controllers.rs

**Revision 043 P077:** [Candidate refinement](../../../docs/implementation/244-p077-maintenance-controller.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/controllers.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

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

One trial at a time per overlapping effect scope unless an independent isolation proof exists. Freeze distinct baseline and treatment identity, rated work/copy budget, stability window and success/refusal criteria before collecting. Never consider changing a logical invariant to improve the metric.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-007), [M06-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-008), [M07-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-004), [M07-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-005), [M07-006](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-006), [M56-017](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-017).

Observe workload under the approved cohort; propose only independently testable changes. Qualified shadow runs retain exact semantic outputs and comparable matched costs, including failures; promotion requires external owner authorization under expected generation. A faster candidate dropping duplicates must remain rejected, and no controller grants new write, storage or policy authority as a side effect of recommending.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FrozenTrialPlan, authorized effect cohort and resource reservation; output comparable trial disposition, not promotion. Acquire exclusive overlapping trial authority, capture baseline/treatment identity and stable criteria, then verify exact semantic and failure parity before measuring improvement. On stop drain and release actual trial leases. Fixture: matching outputs plus qualified improvement can yield evidence; faster result dropping duplicates is rejected.

## Paired interface R089 · Q11

[Integration rule Q11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q11) · [Counterpart](../../../crates/samueldb-adaptive/src/recommendation.contract.md).

Q11 · Consumer of recommendation. Match evidence scope/generation/current policy, obtain independent trial authorization and exclusive overlapping effect-scope ownership before a private shadow. If parity fails, drain and release exact trial resources, leave prior authority intact. Fixture: faster candidate dropping duplicates returns rejected trial; a valid recommendation without authorization never starts one.

## Implementation acceptance R094-QUERY-23

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A23 fast wrong duplicate trial. Under one frozen authorized trial cohort compare qualified baseline result [x,x] against candidate [x,x] with admitted lower work; record parity and measured improvement as advice. Negative candidate [x] uses even less work but must fail parity with no activated generation. Compare immutable cohort, result bag proof and explicit adoption-gate counter (zero in both) rather than elapsed timing alone.

## End-to-end schedule R098-Q07-2

[Implementation schedule Q07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q07) · [Step 1](../../../crates/samueldb-adaptive/src/recommendation.contract.md#end-to-end-schedule-r098-q07-1) · [Step 3](../../../crates/samueldb-adaptive/src/policy.contract.md#end-to-end-schedule-r098-q07-3). Documentary acceptance only; not executed.

Q07/2 qualified shadow. Separately admit exclusive matched trial and reserve T's private scratch. Fixture B returns exact bag [x,x], candidate T control returns [x] faster; verify parity before accepting improvement, reject and drain scratch/worker, g unchanged. Positive matched [x,x] can emit verified cost/parity evidence only. Interrupted trial keeps failure in cohort and releases actual resources, never gets silently omitted to improve score.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Use isolated optional matched synthetic shadow cohort and capture actual ordered exposure of baseline/treatment, complete outcome populations, parity witness and invocation counters for activation owner. Independent bag comparison rejects [x] against [x,x] despite faster cost. Missing failure samples, approval inferred from experiment success, or scratch not retired before refund blocks signoff; no automatic promotion in measurements.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume qualified evidence and distinct governance authority via existing allowed query/observability/resource boundaries. Reserve one scoped trial over frozen comparison basis, verify exact parity and measured charge, then return private outcome to advisory/actuation owner rather than switching authority. Missing independent permission or mismatch refuses trial/adoption; interrupted work drains under exact resource owner, not private controller refund by fiat.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If matched authorized shadow output exactly preserves reference semantics and complete comparable evidence, controller can produce eligible advisory evidence only, with owner approval still separate. If faster treatment drops a duplicate or mandatory measurements are unavailable, reject promotion, drain trial and retire actual owned scratch/worker grants; retain prior active configuration and failure cohort rather than auto-retrying optimized effect path.

## Master clause reconciliation R117 M17-025

[Pinned master clause M17-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L940-L940) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m17-025). Reviewed-partial; design only, runtime NotRun.

Admission for optional shadow must reserve overlapping peak resources at current approved scope, including simultaneously live baseline/treatment, pending I/O, output/reference buffers and cleanup debt. Estimated steady state is not reservation. A trial blocked on disposal retains its actual charges and cannot transiently exceed capacity by reclassifying outstanding artifacts as inactive.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified scoped shadow/advice; G1-V uses deterministic reference owner and does not require observation or auto-actuation. Need isolated matched cohort, exact semantic parity, bounded resource/accounting and independent owner approval for any later switch. While gated no shadow actuation or automatic index/provider change, and faster metrics do not waive reference build blockers.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use allowed query, storage-api, governance, observability, resource and error boundaries for scoped evidence and isolated trial coordination; no catalog/index runtime or direct storage provider mutation edge. Independent owning service controls actuation after verified parity and current approval. Missing permission/retention/parity keeps recommendation inert and drains test ownership instead of granting it commit or rollback power.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

In approved isolated shadow trial compare complete exact baseline [x,x] to complete candidate [x,x] under same cohort; valid parity can yield trial outcome, never activation. Negative faster candidate [x] and missing mandatory measured outcome both fail—compare independently by occurrence bag and required sample-set ledger. Retain trial/owner scope, admitted stage authorization, live scratch drain counters and no active generation change.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | L91: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R122 | Review section |
| Observability | L63: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-30BB57503EF2105F292D-9E73E878F3 | 14 | requirement_group |
| REQ-30BB57503EF2105F292D-53D0C7ED15 | 19 | requirement_group |
| TEST-30BB57503EF2105F292D-2B1D6194EB | 24 | evidence_group |
| TEST-30BB57503EF2105F292D-A430D5F66D | 63 | evidence_group |
| TEST-30BB57503EF2105F292D-CC7556B990 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input FrozenTrialPlan, authorized effect cohort and resource reservation; output comparable trial disposition, not promotion. Acquire exclusive overlapping trial authority, capture baseline/treatment identity and stable criteria, then verify exact semantic and failure parity before measuring improvement. On stop drain and release actual trial leases. Fixture: matching outputs plus qualified improvement can yield evidence; faster result dropping duplicates is rejected. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Separate observe/plan/authorize/canary/commit, require exactness and fallback evidence; existing IDs REQ-30BB57503EF2105F292D-9E73E878F3, REQ-30BB57503EF2105F292D-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R126; L98: Use allowed query, storage-api, governance, observability, resource and error boundaries for scoped evidence and isolated trial coordination; no catalog/index runtime or direct storage provider mutation edge. Independent owning service controls actuation after verified parity and current approval. Missing permission/retention/parity keeps recommendation inert and drains test ownership instead of granting it commit or rollback power.; existing IDs TEST-30BB57503EF2105F292D-CC7556B990 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R112; L80: If matched authorized shadow output exactly preserves reference semantics and complete comparable evidence, controller can produce eligible advisory evidence only, with owner approval still separate. If faster treatment drops a duplicate or mandatory measurements are unavailable, reject promotion, drain trial and retire actual owned scratch/worker grants; retain prior active configuration and failure cohort rather than auto-retrying optimized effect path. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R135; L104: In approved isolated shadow trial compare complete exact baseline [x,x] to complete candidate [x,x] under same cohort; valid parity can yield trial outcome, never activation. Negative faster candidate [x] and missing mandatory measured outcome both fail—compare independently by occurrence bag and required sample-set ledger. Retain trial/owner scope, admitted stage authorization, live scratch drain counters and no active generation change.; existing IDs TEST-30BB57503EF2105F292D-CC7556B990 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-30BB57503EF2105F292D-9E73E878F3, REQ-30BB57503EF2105F292D-53D0C7ED15 and existing verification identifiers TEST-30BB57503EF2105F292D-CC7556B990 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped evidence and approved operation class → canary coordination request or recommendation. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [244-p077-maintenance-controller.md](../../../docs/implementation/244-p077-maintenance-controller.md) · [49-audit-work-packages.md](../../../docs/implementation/49-audit-work-packages.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-30BB57503EF2105F292D-R154-01.** MUST separate observation, planning, canary authority and owner's activation decision

**TEST-30BB57503EF2105F292D-R154-01 (NotRun; verifies REQ-30BB57503EF2105F292D-R154-01).** Observe and plan approved, but canary grant absent; proposal remains inert and records no mutation or shadow invocation. (NotRun).

**REQ-30BB57503EF2105F292D-R154-02.** MUST block adoption on semantic mismatch even if measured faster; rollback remains owner-qualified

**TEST-30BB57503EF2105F292D-R154-02 (NotRun; verifies REQ-30BB57503EF2105F292D-R154-02).** Baseline ordered rows [1,2], candidate [2,1] 50% faster; independent oracle rejects promotion, baseline remains, no fabricated rollback success. (NotRun).

### Applicability and remaining decisions

Later qualified shadow/advice, not first G1-V. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use four separable controller states: evidence preparation, qualified proposal, owner action pending, owner outcome observed. These labels are internal and do not define a new wire encoding. Before any later authorized dispatch consume one exact intent with owner generation, policy and independent parity oracle per Doc326. Candidate failure or cancellation while collecting evidence leaves the baseline untouched; a lost owner response retains the original operation identity and does not permit inversion. Controller never holds a data-publication capability.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [199-adaptive-promotion-and-rollback.md](../../../docs/implementation/199-adaptive-promotion-and-rollback.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-30BB57503EF2105F292D-R193-01.** Performance evaluation MUST record missing paired attempts and cannot move a proposal to an adoption-eligible state until semantic parity and full declared coverage both hold.

**TEST-30BB57503EF2105F292D-R193-01 (NotRun; verifies REQ-30BB57503EF2105F292D-R193-01).** Ten paired attempts require complete coverage; candidate timed out on pair 7 yet remaining nine are faster with equal results. No adoption eligibility. A later owner-authorized dispatch with reply lost must remain unresolved and route only original identity resolution.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** The advisory profile remains separate from selecting any auto-dispatch CAS/journal owner interface, controller mode and coverage thresholds..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

EvaluateCanary(expected ordered pair identities and strata,baseline/candidate completed evidence,policy,grant)→CanaryEligibility. No actual trial dispatch. Validate exact same workload/cut/units, one baseline+candidate per pair, alternating order by ordinal parity within stratum from frozen pair plan, all expected terminal outcomes present. Require strict full coverage in this initial local edition; failure/timeout retained, any hard semantic/noncompletion/authorization mismatch veto before timing. Compare exact semantic parity and outcome/effect observations from independent fixture; not digest self-report. For each stratum and each side sort measured u64 values deterministically with checked work; nearest rank ceil(n*p/100) p in 1..100, n>0. Compare candidate percentile × denominator ≤ baseline percentile × ratio numerator under exact u128. Baseline zero accepts only zero unless explicitly declared absolute bound (if present compare candidate≤bound). Every mandatory stratum must pass; no pooling or survivor filtering. Return eligibility evidence only, not approval/dispatch.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [198-adaptive-plan-feedback-and-shadow.md](../../../docs/implementation/198-adaptive-plan-feedback-and-shadow.md) · [199-adaptive-promotion-and-rollback.md](../../../docs/implementation/199-adaptive-promotion-and-rollback.md).

**REQ-30BB57503EF2105F292D-R195-01.** Canary evaluation MUST require complete paired parity and stratified exact threshold before eligibility; no actual adoption call.

**TEST-30BB57503EF2105F292D-R195-01 (NotRun; verifies REQ-30BB57503EF2105F292D-R195-01).** AL12 20 baseline100, candidate18×100+2×106, p95=106 >105% threshold fails; timeout of one candidate still fails full coverage. A valid all100 candidate passes while action remains unauthorized. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/controllers.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-30BB57503EF2105F292D-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/controllers.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-30BB57503EF2105F292D-R196-01 (NotRun; verifies REQ-30BB57503EF2105F292D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/controllers.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-30BB57503EF2105F292D-R233-01.** Exact ordered baseline/candidate pairs, alternating stratum ordinal, matched independent logical result/effect byte witnesses, strict completion, deterministic nearest rank per stratum, exact ratio comparison and no adoption. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-30BB57503EF2105F292D-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL12 p95 106 vs baseline100 threshold105 fails; timeout unknown; all100 eligible only; semantic parity mismatch veto. Verify selected actual source and default-off graph separately, no production qualification.
