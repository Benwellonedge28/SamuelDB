---
document_id: "SDB-DOC-5CA8930ADAF04F4938F9"
title: "Implementation contract: samueldb-adaptive"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "adaptive"
contract_level: 2
design_path: "docs/implementation/crates/adaptive.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["query","storage-api","governance","observability","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-5CA8930ADAF04F4938F9-R154-01","REQ-5CA8930ADAF04F4938F9-R154-02","REQ-5CA8930ADAF04F4938F9-R195-01"]
test_ids: ["TEST-5CA8930ADAF04F4938F9-EFF5EF978D","TEST-5CA8930ADAF04F4938F9-R154-01","TEST-5CA8930ADAF04F4938F9-R154-02","TEST-5CA8930ADAF04F4938F9-R195-01"]
referenced_requirement_ids: ["F52"]
prior_document_sha256: "c05c266873b75e4b478de46fcc9be63e6b610c084e90aec2fb2332dc5ac6a57f"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9270140bec714110195c71a266ef5ac8972bd4041afd9f26468dc30a25482e16"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-5CA8930ADAF04F4938F9-EFF5EF978D"],"dependency":["TEST-5CA8930ADAF04F4938F9-EFF5EF978D"],"failure":["TEST-5CA8930ADAF04F4938F9-EFF5EF978D"],"verification":["TEST-5CA8930ADAF04F4938F9-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-5CA8930ADAF04F4938F9-R154-01","test":"TEST-5CA8930ADAF04F4938F9-R154-01","status":"NotRun"},{"requirement":"REQ-5CA8930ADAF04F4938F9-R154-02","test":"TEST-5CA8930ADAF04F4938F9-R154-02","status":"NotRun"},{"requirement":"REQ-5CA8930ADAF04F4938F9-R195-01","test":"TEST-5CA8930ADAF04F4938F9-R195-01","status":"NotRun"}]
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
---

# Implementation contract: samueldb-adaptive

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** WorkloadWindow,Recommendation,CanaryPlan,RollbackMarker.
**Behavior:** Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/scoped operator.
**Allowed direct internal dependencies:** [query](query.md), [storage-api](storage-api.md), [governance](governance.md), [observability](observability.md), [resource](resource.md), [error](error.md).
**Feature work:** [F52](../FEATURE-REGISTER.md#f52).
**Authority contracts:** [15-adaptive-governance-and-integrity](../15-adaptive-governance-and-integrity.md).

## Acceptance and failure handling
Measure correctness criteria, rollback harmful optimization; no privilege or isolation downgrade.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-adaptive/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-adaptive/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-adaptive/src/intelligence.rs` | **intelligence:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/observation.rs` | **observation:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/workload.rs` | **workload:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/recommendation.rs` | **recommendation:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/index_advisor.rs` | **index advisor:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | **storage advisor:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | **partition advisor:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | **compression advisor:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | **cache advisor:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/anomaly.rs` | **anomaly:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/prediction.rs` | **prediction:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-adaptive/src/policy.rs` | **policy:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-adaptive/src/rollback.rs` | **rollback:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L13: literal candidate | Review context |
| Persistence | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-5CA8930ADAF04F4938F9-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `query`, `storage-api`, `governance`, `observability`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** WorkloadWindow,Recommendation,CanaryPlan,RollbackMarker.; existing IDs TEST-5CA8930ADAF04F4938F9-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** WorkloadWindow,Recommendation,CanaryPlan,RollbackMarker.; existing IDs TEST-5CA8930ADAF04F4938F9-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Measure correctness criteria, rollback harmful optimization; no privilege or isolation downgrade.; existing IDs TEST-5CA8930ADAF04F4938F9-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Measure correctness criteria, rollback harmful optimization; no privilege or isolation downgrade.; existing IDs TEST-5CA8930ADAF04F4938F9-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Adaptive defines WorkloadWindow, Recommendation, CanaryPlan, RollbackMarker → advisory and trial context. Design boundary, not a verified Rust API.

Controlling and related design paths: [query.md](query.md) · [15-adaptive-governance-and-integrity.md](../15-adaptive-governance-and-integrity.md) · [storage-api.md](storage-api.md) · [governance.md](governance.md) · [observability.md](observability.md) · [resource.md](resource.md) · [error.md](error.md).

### Normative behaviour and paired acceptance

**REQ-5CA8930ADAF04F4938F9-R154-01.** MUST enforce stage-separated grants and allowed dependency owner boundaries

**TEST-5CA8930ADAF04F4938F9-R154-01 (NotRun; verifies REQ-5CA8930ADAF04F4938F9-R154-01).** Observation-only mode produces recommendation with valid scope; direct native compaction invocation rejected as foreign authority. (NotRun).

**REQ-5CA8930ADAF04F4938F9-R154-02.** MUST require exact parity and current owner generation before recommending activation

**TEST-5CA8930ADAF04F4938F9-R154-02 (NotRun; verifies REQ-5CA8930ADAF04F4938F9-R154-02).** Candidate faster but changes NULL/absence semantics; promotion denied, baseline remains verified; no rollback receipt without owner evidence. (NotRun).

### Applicability and remaining decisions

Optional adaptive crate; no first-build requirement. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

ADVISORY-LOCAL1 coherent first local advisory: all 15 actual existing source roles with independently specified real operations for observation sealing, workload, forecast, anomaly episodes, privacy policy, advisory construction, removal/cache/compression/tier/partition advice, canary eligibility, rollback eligibility and composition. No invented live operational effects. **ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [adaptive.md](adaptive.md) · [Cargo.toml.contract.md](../../../crates/samueldb-adaptive/Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../../crates/samueldb-error/src/error_code.contract.md) · [anomaly.contract.md](../../../crates/samueldb-adaptive/src/anomaly.contract.md) · [cache_advisor.contract.md](../../../crates/samueldb-adaptive/src/cache_advisor.contract.md) · [compression_advisor.contract.md](../../../crates/samueldb-adaptive/src/compression_advisor.contract.md) · [controllers.contract.md](../../../crates/samueldb-adaptive/src/controllers.contract.md) · [index_advisor.contract.md](../../../crates/samueldb-adaptive/src/index_advisor.contract.md) · [intelligence.contract.md](../../../crates/samueldb-adaptive/src/intelligence.contract.md) · [lib.contract.md](../../../crates/samueldb-adaptive/src/lib.contract.md) · [observation.contract.md](../../../crates/samueldb-adaptive/src/observation.contract.md) · [partition_advisor.contract.md](../../../crates/samueldb-adaptive/src/partition_advisor.contract.md) · [policy.contract.md](../../../crates/samueldb-adaptive/src/policy.contract.md) · [prediction.contract.md](../../../crates/samueldb-adaptive/src/prediction.contract.md) · [recommendation.contract.md](../../../crates/samueldb-adaptive/src/recommendation.contract.md) · [rollback.contract.md](../../../crates/samueldb-adaptive/src/rollback.contract.md) · [storage_advisor.contract.md](../../../crates/samueldb-adaptive/src/storage_advisor.contract.md) · [workload.contract.md](../../../crates/samueldb-adaptive/src/workload.contract.md).

**REQ-5CA8930ADAF04F4938F9-R195-01.** One selected advisory fixture graph MUST implement all listed source-local typed transforms without provider actions or authority escalation.

**TEST-5CA8930ADAF04F4938F9-R195-01 (NotRun; verifies REQ-5CA8930ADAF04F4938F9-R195-01).** AL01–15 independently test local behavior and exact 30-role closed graph; no source or provider run claimed.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
