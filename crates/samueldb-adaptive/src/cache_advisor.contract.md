---
document_id: "SDB-DOC-1C24CC56EBAA64E9A8CE"
title: "Rust contract: crates/samueldb-adaptive/src/cache_advisor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/cache_advisor.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/cache_advisor.contract.md"
implementation_path: "crates/samueldb-adaptive/src/cache_advisor.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1C24CC56EBAA64E9A8CE-9E73E878F3","REQ-1C24CC56EBAA64E9A8CE-53D0C7ED15","REQ-1C24CC56EBAA64E9A8CE-R154-01","REQ-1C24CC56EBAA64E9A8CE-R154-02","REQ-1C24CC56EBAA64E9A8CE-R193-01","REQ-1C24CC56EBAA64E9A8CE-R195-01","REQ-1C24CC56EBAA64E9A8CE-R196-01","REQ-1C24CC56EBAA64E9A8CE-R233-01"]
test_ids: ["TEST-1C24CC56EBAA64E9A8CE-2B1D6194EB","TEST-1C24CC56EBAA64E9A8CE-1407B53B47","TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0","TEST-1C24CC56EBAA64E9A8CE-R154-01","TEST-1C24CC56EBAA64E9A8CE-R154-02","TEST-1C24CC56EBAA64E9A8CE-R193-01","TEST-1C24CC56EBAA64E9A8CE-R195-01","TEST-1C24CC56EBAA64E9A8CE-R196-01","TEST-1C24CC56EBAA64E9A8CE-R233-01"]
referenced_requirement_ids: ["F52","F74","P074"]
prior_document_sha256: "ca201bc6335445006eb51d7b60cc3f4fe90fdf7756adbd9fec214f89650bef6c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "89b3627bb0832df6c07c9287b70a6bca883260bf89204137afe378364faf174e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1C24CC56EBAA64E9A8CE-9E73E878F3","REQ-1C24CC56EBAA64E9A8CE-53D0C7ED15"],"dependency":["TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0"],"verification":["TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-1C24CC56EBAA64E9A8CE-R154-01","test":"TEST-1C24CC56EBAA64E9A8CE-R154-01","status":"NotRun"},{"requirement":"REQ-1C24CC56EBAA64E9A8CE-R154-02","test":"TEST-1C24CC56EBAA64E9A8CE-R154-02","status":"NotRun"},{"requirement":"REQ-1C24CC56EBAA64E9A8CE-R193-01","test":"TEST-1C24CC56EBAA64E9A8CE-R193-01","status":"NotRun"},{"requirement":"REQ-1C24CC56EBAA64E9A8CE-R195-01","test":"TEST-1C24CC56EBAA64E9A8CE-R195-01","status":"NotRun"},{"requirement":"REQ-1C24CC56EBAA64E9A8CE-R196-01","test":"TEST-1C24CC56EBAA64E9A8CE-R196-01","status":"NotRun"},{"requirement":"REQ-1C24CC56EBAA64E9A8CE-R233-01","test":"TEST-1C24CC56EBAA64E9A8CE-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve cache metrics/bypass denominator and reversible owner action/capacity matrix."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/cache_advisor.rs

**Revision 042 P074:** [Candidate refinement](../../../docs/implementation/225-p074-scoped-cache-admission.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/cache_advisor.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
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

## Cache generation and waiter ownership (R078)

Use a complete tenant-local observation window for entry pressure and recommend independent stage/waiter capacity. Incomplete signals, stale generations and bypass demand are Unknown, not zero. Advisory change cannot alter existing pins, security eligibility or completion semantics.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedPressureWindow, cache generation and eligible policy; output advisory sizing decision or Unknown. Compare charged live bytes, measurable waiters and bypass observations in a matched cohort; do not coalesce missing samples into zero or revoke existing ownership as sizing action. Fixture: complete constrained telemetry can recommend capacity review; missing waiter samples cannot justify eviction.

## Paired interface R091 · J12

[Integration rule J12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j12) · [Counterpart](../../../crates/samueldb-adaptive/src/prediction.contract.md).

J12 consumer of prediction evidence where admitted. Treat a matched forecast as advisory input, require comparable captured cache generation and independent measured pressure, and never evict/pin from the recommendation path. Fixture: forecast increasing bypass demand can justify a review when telemetry covers it; stale forecast does not justify reclaiming existing protected buffers.

## Implementation acceptance R095-QUERY-25

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B25 generation and bypass evidence. Matched authorized cohort records complete waiter demand and independently measured bypass, qualified advice can recommend a bounded review under expected generation. Remove required waiter measurement as negative; current cache keeps entries, charges and pins, no eviction proposal presented as safe action. Record qualification/advice version and zero activation effects.

## End-to-end schedule R099-Q08-3

[Implementation schedule Q08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q08) · [Step 1](../../../crates/samueldb-adaptive/src/observation.contract.md#end-to-end-schedule-r099-q08-1) · [Step 2](../../../crates/samueldb-adaptive/src/workload.contract.md#end-to-end-schedule-r099-q08-2). Documentary acceptance only; not executed.

Q08/3 non-authorizing recommendation. Under matched completed cohort and current g, pressure may produce scoped advisory with budget and generation. If observed status incomplete or g replaced before decision, refuse to classify actionable and leave existing pins, bytes and eviction state unchanged. Evidence records estimated impact and qualified snapshot, zero trial/activation effects on either path.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Capture full scoped waiter/bypass measurements, generation and advisory decision basis against independent counted fixture events. Complete matched sample may justify bounded recommendation; mandatory waiter measurement missing or cache generation stale makes advice ineligible, no eviction. Automatic mutation, reusing revoked advice or refund while actual live cache users still hold grants blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use scoped comparable measurements and explicit cache generation through approved telemetry/resource boundaries to form private advice. Scoped generation, waiter ownership and bypass evidence must match before handing advisory to live cache owner under governance. Stale/incomplete metrics preserve old configuration/pins; no direct mutation, forced eviction, charged-byte refund or reclassification of Unknown as zero demand.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Complete matched waiter/bypass/memory measurements under live cache generation can justify bounded advisory. Missing pressure or stale generation refuses actionable status, leaves pins and charges intact and releases only private analysis scratch. Retry after qualified refreshed measurements and independent owner approval; no eviction, waiter reownership or freeing charged buffers inferred from advice.

## Master clause reconciliation R118 M17-017

[Pinned master clause M17-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L927-L927) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-017). Reviewed-partial; design only, runtime NotRun.

Distinguish requested entry capacity from actual charged bytes retained by pinned users, in-flight reads and ambiguous cleanup; forecast saving cannot be accounted as available memory until lease return evidence. Present waiter/capacity recommendations against exact scope and observed cache generation only, with Unknown bypass/sample coverage explicit. No advice may evict held entries or weaken live authorization.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later cache-advisory capability independent of G1-V checked allocations and used only over an independently qualified cache path. Require measured waiter, bypass and held-byte populations under valid generation, explicit stale/missing cohort refusal, and verified no forced eviction. While gated keep existing owner configuration and resource accounting; do not refund pins or tune capacity from incomplete metrics.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume scoped generation, charged bytes, waiter and bypass evidence through authorized storage-api/resource/observability paths. Advisor has no reverse edge into cache or device allocator to evict, transfer lease ownership or refund bytes. Actual cache owner changes runtime only via qualified decision. If measurements or cover are unavailable, retain current policy and report unavailable rather than interpreting missing samples as zero pressure.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Use approved complete cohort at observed cache generation g: fixture includes waiting request, bypass and held-byte counts for scoped pressure review. Independent resource ledger keeps held bytes charged, even if advice suggests a smaller capacity. Control remove waiter measurement or advance generation before delivery, which cannot justify eviction/advice reuse. Retain scope, complete population and physical-retention evidence; no cache change, lease transfer or refund.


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
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L49: literal candidate | Review context |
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
| REQ-1C24CC56EBAA64E9A8CE-9E73E878F3 | 14 | requirement_group |
| REQ-1C24CC56EBAA64E9A8CE-53D0C7ED15 | 19 | requirement_group |
| TEST-1C24CC56EBAA64E9A8CE-2B1D6194EB | 24 | evidence_group |
| TEST-1C24CC56EBAA64E9A8CE-1407B53B47 | 57 | evidence_group |
| TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: Input AuthorizedPressureWindow, cache generation and eligible policy; output advisory sizing decision or Unknown. Compare charged live bytes, measurable waiters and bypass observations in a matched cohort; do not coalesce missing samples into zero or revoke existing ownership as sizing action. Fixture: complete constrained telemetry can recommend capacity review; missing waiter samples cannot justify eviction. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Explain expected model, named thresholds, alternative and rollback; does not itself execute; existing IDs REQ-1C24CC56EBAA64E9A8CE-9E73E878F3, REQ-1C24CC56EBAA64E9A8CE-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R127; L92: Consume scoped generation, charged bytes, waiter and bypass evidence through authorized storage-api/resource/observability paths. Advisor has no reverse edge into cache or device allocator to evict, transfer lease ownership or refund bytes. Actual cache owner changes runtime only via qualified decision. If measurements or cover are unavailable, retain current policy and report unavailable rather than interpreting missing samples as zero pressure.; existing IDs TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R115; L74: Complete matched waiter/bypass/memory measurements under live cache generation can justify bounded advisory. Missing pressure or stale generation refuses actionable status, leaves pins and charges intact and releases only private analysis scratch. Retry after qualified refreshed measurements and independent owner approval; no eviction, waiter reownership or freeing charged buffers inferred from advice. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R135; L98: Use approved complete cohort at observed cache generation g: fixture includes waiting request, bypass and held-byte counts for scoped pressure review. Independent resource ledger keeps held bytes charged, even if advice suggests a smaller capacity. Control remove waiter measurement or advance generation before delivery, which cannot justify eviction/advice reuse. Retain scope, complete population and physical-retention evidence; no cache change, lease transfer or refund.; existing IDs TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1C24CC56EBAA64E9A8CE-9E73E878F3, REQ-1C24CC56EBAA64E9A8CE-53D0C7ED15 and existing verification identifiers TEST-1C24CC56EBAA64E9A8CE-EB5F2AB0C0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized waiter/bypass/held-byte cohorts and cache profile → reversible advice. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [225-p074-scoped-cache-admission.md](../../../docs/implementation/225-p074-scoped-cache-admission.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-1C24CC56EBAA64E9A8CE-R154-01.** MUST use aligned generation and complete outcome populations when comparing cache options

**TEST-1C24CC56EBAA64E9A8CE-R154-01 (NotRun; verifies REQ-1C24CC56EBAA64E9A8CE-R154-01).** Cohort A records 10 waits, 20 bypasses and 100 charged bytes; cohort B misses bypass events. No comparative promotion recommendation from incomplete B. (NotRun).

**REQ-1C24CC56EBAA64E9A8CE-R154-02.** MUST keep lease/eviction/resource authority with cache owner

**TEST-1C24CC56EBAA64E9A8CE-R154-02 (NotRun; verifies REQ-1C24CC56EBAA64E9A8CE-R154-02).** Recommendation to reduce held bytes 100→80 while live lease retains 30 does not evict/refund or act on lease; verify zero allocator/evict calls. (NotRun).

### Applicability and remaining decisions

Later qualified cache path. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Evaluate a qualified proposal from two complete comparable cohorts: charge/hit counters share units, owner generation and time/window identity. Compute hit share from actual hits and misses with declared treatment of bypasses; if hit+miss is zero, leave rate undefined. Estimate retained footprint including live leases and separately label expected savings; no authoritative reclaim count until owner receipt. Proposal carries current owner generation and explicit no-change alternative.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [225-p074-scoped-cache-admission.md](../../../docs/implementation/225-p074-scoped-cache-admission.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-1C24CC56EBAA64E9A8CE-R193-01.** Cache improvement MUST NOT use an undefined hit denominator or estimate savings from presently pinned backing as available capacity.

**TEST-1C24CC56EBAA64E9A8CE-R193-01 (NotRun; verifies REQ-1C24CC56EBAA64E9A8CE-R193-01).** A reports hits=0, misses=0, bypass=12 versus B hits=6, misses=6, bypass=0. A cannot be ranked by hit fraction. A proposal reducing 120 retained bytes to 70 while 80 are pinned cannot certify a feasible immediate footprint. Confirm zero eviction calls.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve cache metrics/bypass denominator and reversible owner action/capacity matrix..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Locality(trace of admitted opaque fixture entry IDs in same cache generation, approved fixed buckets,grant)→summary/Unknown. Keep private ordered distinct-ID recency vector newest first. For each touch, find prior ID by exact full byte equality; if present reuse distance is its current index (number distinct intervening touches), then move to front without duplication; absent prior or history loss/reset gives Unknown first touch, not cold distance. Maintain counters only in approved fixed disjoint buckets (validate sorted bounds); retain no raw IDs in returned result. Full trace and each recency movement charged; finite grant bounds history, refusal instead of arbitrary eviction. Resize advice compares two complete same-scope measured cohorts with verified live pinned bytes and target peak/reservation; no target below pinned footprint, actual hit ratio hits/(hits+miss) only if denominator>0, bypass excluded by declared mode. Never evict or change quota.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [399-r059-advisory-index-contract.md](../../../docs/implementation/399-r059-advisory-index-contract.md).

**REQ-1C24CC56EBAA64E9A8CE-R195-01.** Cache advice MUST derive exact scoped reuse distance and refuse comparison or target capacity on incomplete history or insufficient pinned headroom.

**TEST-1C24CC56EBAA64E9A8CE-R195-01 (NotRun; verifies REQ-1C24CC56EBAA64E9A8CE-R195-01).** AL08 trace A,B,A -> reuse distance1 for last A; first A/B Unknown. Cross-tenant B refuses as separate trace. Target budget70 with pinned80 ineligible; advice not mutation. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/cache_advisor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1C24CC56EBAA64E9A8CE-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/cache_advisor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1C24CC56EBAA64E9A8CE-R196-01 (NotRun; verifies REQ-1C24CC56EBAA64E9A8CE-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/cache_advisor.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-1C24CC56EBAA64E9A8CE-R233-01.** Complete admitted trace, checked recency stack and disjoint bucket counts including overflow, unknown first touch distinct from zero; no raw entry IDs returned; resize compares exact hit ratios and pinned/peak capacity. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-1C24CC56EBAA64E9A8CE-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL08 A,B,A yields two unknown and one distance-one bucket, foreign tenant refuses, pinned80 target70 denied eligibility. Verify selected actual source and default-off graph separately, no production qualification.
