---
document_id: "SDB-DOC-4DC63FD7B8C69B2A7D53"
title: "Rust contract: crates/samueldb-adaptive/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/lib.contract.md"
implementation_path: "crates/samueldb-adaptive/src/lib.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4DC63FD7B8C69B2A7D53-813FFB0E44","REQ-4DC63FD7B8C69B2A7D53-6D2BA34116","REQ-4DC63FD7B8C69B2A7D53-R154-01","REQ-4DC63FD7B8C69B2A7D53-R154-02","REQ-4DC63FD7B8C69B2A7D53-R193-01","REQ-4DC63FD7B8C69B2A7D53-R195-01","REQ-4DC63FD7B8C69B2A7D53-R196-01","REQ-4DC63FD7B8C69B2A7D53-R196-02","REQ-4DC63FD7B8C69B2A7D53-R233-01"]
test_ids: ["TEST-4DC63FD7B8C69B2A7D53-A2E94225D0","TEST-4DC63FD7B8C69B2A7D53-E3641F06A0","TEST-4DC63FD7B8C69B2A7D53-66BC268FF8","TEST-4DC63FD7B8C69B2A7D53-R154-01","TEST-4DC63FD7B8C69B2A7D53-R154-02","TEST-4DC63FD7B8C69B2A7D53-R193-01","TEST-4DC63FD7B8C69B2A7D53-R195-01","TEST-4DC63FD7B8C69B2A7D53-R196-01","TEST-4DC63FD7B8C69B2A7D53-R196-02","TEST-4DC63FD7B8C69B2A7D53-R233-01"]
referenced_requirement_ids: ["F52","F74"]
prior_document_sha256: "83f07c78e7ebad50ac69913fdd7f57c8754fe6e6de65131039a63bd110cb7f8a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc3a7fb517df90d24fad8b0ee03844856e37c5509320b7f1be9fe790485f5f0c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4DC63FD7B8C69B2A7D53-813FFB0E44","REQ-4DC63FD7B8C69B2A7D53-6D2BA34116"],"dependency":["TEST-4DC63FD7B8C69B2A7D53-66BC268FF8"],"verification":["TEST-4DC63FD7B8C69B2A7D53-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R154-01","test":"TEST-4DC63FD7B8C69B2A7D53-R154-01","status":"NotRun"},{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R154-02","test":"TEST-4DC63FD7B8C69B2A7D53-R154-02","status":"NotRun"},{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R193-01","test":"TEST-4DC63FD7B8C69B2A7D53-R193-01","status":"NotRun"},{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R195-01","test":"TEST-4DC63FD7B8C69B2A7D53-R195-01","status":"NotRun"},{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R196-01","test":"TEST-4DC63FD7B8C69B2A7D53-R196-01","status":"NotRun"},{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R196-02","test":"TEST-4DC63FD7B8C69B2A7D53-R196-02","status":"NotRun"},{"requirement":"REQ-4DC63FD7B8C69B2A7D53-R233-01","test":"TEST-4DC63FD7B8C69B2A7D53-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve facade export set and exact selected module/dependency graph; no new Cargo feature asserted."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/lib.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for adaptive; bind declared sibling modules (anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Advertise advise/shadow/promotion support separately and scoped to controlling owner/profile. No automatic enablement from statistics alone or interchangeability across declared profiles; every owner transition remains an independently authorized result.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ExplicitOptionalAdaptiveConfiguration and injected observation/approval ports; output inert qualified adaptive façade or unavailable status. Resolve policy and feature bundle before exposing methods; no auto telemetry export, scheduled trial or promotion on import/default. Fixture: observation-only assembly yields advice but rejects effect operations; dropping the façade is not proof of worker quiescence.

## Paired interface R093 · Q08

[Integration rule Q08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q08) · [Counterpart](../../../crates/samueldb-adaptive/src/index_advisor.contract.md).

Q08 consumer for exporting advisor result. Validate requesting grant and explicit tier before routing advisory output, never dispatch an approved-looking recommendation directly to index mutation. Fixture: an observation-only façade may expose authorized advice but does not create provider state; disabled actuator stays unavailable after advice.

## Implementation acceptance R097-QUERY-02

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D02 inert startup and opt-in. Instantiate an approved default façade over counting dummy observation/actuation ports; record no subscription, trial or publication without an explicit admitted operation. Then enable qualified observation and read a scoped advisory, leaving the actuation port untouched. Control import/open with unknown flag cannot enable another optional controller; no worker start or network effect is permitted.

## End-to-end schedule R102-Q01-3

[Implementation schedule Q01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q01) · [Step 1](../../../crates/samueldb-adaptive/src/prediction.contract.md#end-to-end-schedule-r102-q01-1) · [Step 2](../../../crates/samueldb-adaptive/src/index_advisor.contract.md#end-to-end-schedule-r102-q01-2). Documentary acceptance only; not executed.

Q01 role 3. Approved observation-only façade returns authorized advisory status from Q01 and no active index change. Capture forecast provenance and related recommendation identity without exposing cross-tenant measurements. Replay same advice under disallowed effect mode or revoked display authority: refuse corresponding operation, release scoped output scratch, no issuer power, activation or rollback event created.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Observe qualified observation-only façade before startup, during scoped forecast/advice and on refusal replay under different scope. Independent invocation ledger must show bounded observation/advice exposure and zero trial/activation calls for both schedules. Index/routing writes, hiding historical/stale provenance, or deallocating work still held by another owner blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose intentionally scoped advisory/observation interfaces over existing permitted query/storage-api/governance/observability/resource contracts; instantiate no external sample collector, scheduler or actuator implicitly. Resolve selected capabilities and role before routing advisory artifact to approved owner, retain private helpers. Absent qualified policy/profile stays unavailable, never enabling a hidden default worker or turning read-only façade into effect authority.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authorized observation-only façade may return a scoped advisory when profile and visibility scope match; request to launch a trial or mutate active generation under the same observation-only configuration refuses with no worker or provider opens. If scope revoked during private rendering, dispose output rather than serving cached advice. Retry display only after current authorization; shadow/effect requires separate independently qualified owner approval.

## Master clause reconciliation R119 M17-002

[Pinned master clause M17-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L906-L906) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m17-002). Reviewed-partial; design only, runtime NotRun.

Initial observation-only façade can return typed diagnoses/approved advice, not silently instantiate shadow workers or actuator ports on opening. Successful advice carries separate scope and generation but no run permission. Optional later execution ports require independently supplied approved governance and actual owner authority at admission.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional ADI; default G1-V profile compiles and runs reference scope without inference, outbound collection or actuator. Need independently qualified authorized observation-only façade, absent/denied stage controls and no provider/worker side effects on import. Verify revised wiring under locked safe dependency closure. Unqualified configurations remain Unsupported; no hidden enablement on load or background actuation from recommendations.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expose deliberate advisory and trial-request façades via already allowed query/storage-api/governance/observability/resource/error contracts, with no default telemetry export or effect worker. The existing mutation owner elects whether an approved attempt may actuate; advisor cannot directly import catalog, routing or storage implementation to turn advice into authority. Unavailable stage qualification remains Unsupported before dispatch.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Construct observation-only adaptive façade with counting authorized telemetry/advice/trial/actuation ports. Independent hook ledger expects startup no background collection or worker, approved observation reads only scoped input, and advice can emit no actuator call. Try explicitly requested trial against disabled capability as control: refusal rather than automatic linking or work. Retain locked mode, actual dispatch counters and ownership of any acquired observation lease.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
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
| REQ-4DC63FD7B8C69B2A7D53-813FFB0E44 | 12 | requirement_group |
| REQ-4DC63FD7B8C69B2A7D53-6D2BA34116 | 17 | requirement_group |
| TEST-4DC63FD7B8C69B2A7D53-A2E94225D0 | 22 | evidence_group |
| TEST-4DC63FD7B8C69B2A7D53-E3641F06A0 | 55 | evidence_group |
| TEST-4DC63FD7B8C69B2A7D53-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input ExplicitOptionalAdaptiveConfiguration and injected observation/approval ports; output inert qualified adaptive façade or unavailable status. Resolve policy and feature bundle before exposing methods; no auto telemetry export, scheduled trial or promotion on import/default. Fixture: observation-only assembly yields advice but rejects effect operations; dropping the façade is not proof of worker quiescence. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for adaptive; bind declared sibling modules (anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-4DC63FD7B8C69B2A7D53-813FFB0E44, REQ-4DC63FD7B8C69B2A7D53-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Expose deliberate advisory and trial-request façades via already allowed query/storage-api/governance/observability/resource/error contracts, with no default telemetry export or effect worker. The existing mutation owner elects whether an approved attempt may actuate; advisor cannot directly import catalog, routing or storage implementation to turn advice into authority. Unavailable stage qualification remains Unsupported before dispatch.; existing IDs TEST-4DC63FD7B8C69B2A7D53-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An authorized observation-only façade may return a scoped advisory when profile and visibility scope match; request to launch a trial or mutate active generation under the same observation-only configuration refuses with no worker or provider opens. If scope revoked during private rendering, dispose output rather than serving cached advice. Retry display only after current authorization; shadow/effect requires separate independently qualified owner approval. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Construct observation-only adaptive façade with counting authorized telemetry/advice/trial/actuation ports. Independent hook ledger expects startup no background collection or worker, approved observation reads only scoped input, and advice can emit no actuator call. Try explicitly requested trial against disabled capability as control: refusal rather than automatic linking or work. Retain locked mode, actual dispatch counters and ownership of any acquired observation lease.; existing IDs TEST-4DC63FD7B8C69B2A7D53-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4DC63FD7B8C69B2A7D53-813FFB0E44, REQ-4DC63FD7B8C69B2A7D53-6D2BA34116 and existing verification identifiers TEST-4DC63FD7B8C69B2A7D53-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Adaptive façade with explicit profiles and typed advisory/trial contracts. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

### Normative behaviour and paired acceptance

**REQ-4DC63FD7B8C69B2A7D53-R154-01.** MUST permit core G1-V without inference, collector or actuator activation

**TEST-4DC63FD7B8C69B2A7D53-R154-01 (NotRun; verifies REQ-4DC63FD7B8C69B2A7D53-R154-01).** Compile G1-V with adaptive features absent; reference operation works, no telemetry outbound or actuator calls. (NotRun).

**REQ-4DC63FD7B8C69B2A7D53-R154-02.** MUST not re-export provider mutation paths or make observation entitlement a trial grant

**TEST-4DC63FD7B8C69B2A7D53-R154-02 (NotRun; verifies REQ-4DC63FD7B8C69B2A7D53-R154-02).** Import observation-only adapter; attempt trial without gate fails before acquisition, actual mutation owner absent from direct façade exports. (NotRun).

### Applicability and remaining decisions

Optional adaptive release. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

The side-effect-free facade may expose bounded observation and recommendation contracts without a controller action endpoint. Import is not an observation subscription, sampling session or registration. Separate policy admission capabilities from typed proposals by ownership, and keep concrete algorithm/provider selections internal until exact package/default-off profile defined.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-4DC63FD7B8C69B2A7D53-R193-01.** The facade MUST expose no route from a recommendation value to direct owner mutation without the distinct action admission.

**TEST-4DC63FD7B8C69B2A7D53-R193-01 (NotRun; verifies REQ-4DC63FD7B8C69B2A7D53-R193-01).** Import observation/recommendation-only feature, form a valid proposal under allowed metrics, then attempt dispatch through the exposed interface. Negative compile/API fixture must find no unqualified mutation handle; runtime observes zero provider activation on import.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve facade export set and exact selected module/dependency graph; no new Cargo feature asserted..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Private facade routes the 14 actual named local advisory and evidence transforms from exact admitted synthetic scope to owner-local functions. Expose only internal typed input/output handles, no external public query/storage/admin API or active provider selection. Same-leaf private tests may invoke scoped routines via internal root; import does not allocate/subscribe or start observer. Candidate selector only adaptive-local1, defaults off; no live cross-owner edge.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [observation.contract.md](observation.contract.md) · [intelligence.contract.md](intelligence.contract.md).

**REQ-4DC63FD7B8C69B2A7D53-R195-01.** Adaptive facade MUST bind one exact synthetic profile, no direct mutation/collector route or public provider handle.

**TEST-4DC63FD7B8C69B2A7D53-R195-01 (NotRun; verifies REQ-4DC63FD7B8C69B2A7D53-R195-01).** AL15 privately construct complete cohort and run Summary then eligible offer; importing crate creates zero live telemetry/owner dispatch. Default disabled cannot invoke local selector through live consumer; wrong scope no payload inspection. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4DC63FD7B8C69B2A7D53-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4DC63FD7B8C69B2A7D53-R196-01 (NotRun; verifies REQ-4DC63FD7B8C69B2A7D53-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/lib.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. adaptive-local1 -> tests/integration/adaptive_shadow_and_rollback.rs (relative ../../../tests/integration/adaptive_shadow_and_rollback.rs); adaptive-local1 -> tests/integration/physical_adaptation.rs (relative ../../../tests/integration/physical_adaptation.rs); adaptive-local1 -> tests/integration/repartitioning_maintenance_and_signals.rs (relative ../../../tests/integration/repartitioning_maintenance_and_signals.rs).

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [adaptive_shadow_and_rollback.contract.md](../../../tests/integration/adaptive_shadow_and_rollback.contract.md) · [physical_adaptation.contract.md](../../../tests/integration/physical_adaptation.contract.md) · [repartitioning_maintenance_and_signals.contract.md](../../../tests/integration/repartitioning_maintenance_and_signals.contract.md).

**REQ-4DC63FD7B8C69B2A7D53-R196-02.** crates/samueldb-adaptive/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-4DC63FD7B8C69B2A7D53-R196-02 (NotRun; verifies REQ-4DC63FD7B8C69B2A7D53-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/adaptive_shadow_and_rollback.contract.md, tests/integration/physical_adaptation.contract.md, tests/integration/repartitioning_maintenance_and_signals.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-4DC63FD7B8C69B2A7D53-R233-01.** All 15 private owner roles behind default-off adaptive-local1; exact synthetic Scope, policy snapshot, original AttemptLineage, cancellation and checked input/work helpers. No public callable provider, actuator, registry, collector or live edge. Named verified private unit child attachments are not separate Cargo targets. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-4DC63FD7B8C69B2A7D53-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL15 seal→Summary→advice, wrong scope and independently admitted grant denied before payload, revoked policy and pre-cancel refused, post-allocation work failure settles exact custody; compile-negative external observation access. Verify selected actual source and default-off graph separately, no production qualification.
