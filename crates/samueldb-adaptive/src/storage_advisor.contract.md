---
document_id: "SDB-DOC-EA60C771007D4ECE030A"
title: "Rust contract: crates/samueldb-adaptive/src/storage_advisor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/storage_advisor.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/storage_advisor.contract.md"
implementation_path: "crates/samueldb-adaptive/src/storage_advisor.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EA60C771007D4ECE030A-9E73E878F3","REQ-EA60C771007D4ECE030A-53D0C7ED15","REQ-EA60C771007D4ECE030A-R154-01","REQ-EA60C771007D4ECE030A-R154-02","REQ-EA60C771007D4ECE030A-R193-01","REQ-EA60C771007D4ECE030A-R195-01","REQ-EA60C771007D4ECE030A-R196-01","REQ-EA60C771007D4ECE030A-R233-01"]
test_ids: ["TEST-EA60C771007D4ECE030A-2B1D6194EB","TEST-EA60C771007D4ECE030A-1490C7B0CB","TEST-EA60C771007D4ECE030A-CC7556B990","TEST-EA60C771007D4ECE030A-R154-01","TEST-EA60C771007D4ECE030A-R154-02","TEST-EA60C771007D4ECE030A-R193-01","TEST-EA60C771007D4ECE030A-R195-01","TEST-EA60C771007D4ECE030A-R196-01","TEST-EA60C771007D4ECE030A-R233-01"]
referenced_requirement_ids: ["F52","F74","P072","P099"]
prior_document_sha256: "a86f175a916023be15584ffe0d009dbce042ead1d76a979a569e1f34c72f399a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "41966d9e38aade58976e0895e23482045d5b91f5324e4d9e2d9b2ea1bbccdd92"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EA60C771007D4ECE030A-9E73E878F3","REQ-EA60C771007D4ECE030A-53D0C7ED15"],"dependency":["TEST-EA60C771007D4ECE030A-CC7556B990"],"verification":["TEST-EA60C771007D4ECE030A-CC7556B990"]}}
paired_requirement_tests: [{"requirement":"REQ-EA60C771007D4ECE030A-R154-01","test":"TEST-EA60C771007D4ECE030A-R154-01","status":"NotRun"},{"requirement":"REQ-EA60C771007D4ECE030A-R154-02","test":"TEST-EA60C771007D4ECE030A-R154-02","status":"NotRun"},{"requirement":"REQ-EA60C771007D4ECE030A-R193-01","test":"TEST-EA60C771007D4ECE030A-R193-01","status":"NotRun"},{"requirement":"REQ-EA60C771007D4ECE030A-R195-01","test":"TEST-EA60C771007D4ECE030A-R195-01","status":"NotRun"},{"requirement":"REQ-EA60C771007D4ECE030A-R196-01","test":"TEST-EA60C771007D4ECE030A-R196-01","status":"NotRun"},{"requirement":"REQ-EA60C771007D4ECE030A-R233-01","test":"TEST-EA60C771007D4ECE030A-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select qualified storage-family maintenance actions and physical lease/peak-grant evidence."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/storage_advisor.rs

**Revision 042 P072:** [Candidate refinement](../../../docs/implementation/223-p072-adaptive-storage-migration.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/storage_advisor.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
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

Quantify peak migration overlap including retained snapshots, source and candidate, and cleanup debt before recommendation. A byte-size improvement with missing durability/retention equivalence remains ineligible. Record no reclaim until authority separately proves source no longer required.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-018).

Base compaction advice on versioned reclaimable evidence, pin/retention cover and I/O/scratch budgets. High tombstone count does not prove deletability: a retained history reader or unknown restore dependency blocks eligibility. The advisor cannot delete or publish reclaim evidence.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input StorageCohort, RetentionPins and ScratchBudget; output derived physical recommendation with authorizing dependency list only. Compare allowed strategies under same semantic/custody guarantees, preserve independently held pins and mark unknown covers as ineligible. Drop sampled private state on failure. Fixture: verified obsolete generations can inform a compaction proposal; a required restore dependency prevents reclaim estimate from being treated as approval.

## Paired interface R092 · Q12

[Integration rule Q12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q12) · [Counterpart](../../../crates/samueldb-adaptive/src/compression_advisor.contract.md).

Q12 consumer of separately qualified compression advisory evidence where combined physical recommendation is considered. Independently verify retained pins, compatibility, placement and protection before including the proposal. Fixture: verified lossless candidate with held reader pins stays non-authorizing and cannot reclaim prior bytes; missing exactness witness invalidates the proposed rewrite even if predicted resource use is lower.

## Implementation acceptance R096-QUERY-26

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C26 held snapshot versus raw capacity. Under budgeted evidence compare two otherwise same low-space cohorts: one with verified obsolete reclaimable pages and one with active pinned pages required by retained reader/restore. Only the former can inform a reclaim recommendation under qualified retention policy; neither has deletion authority. Keep exact retention evidence and no object or generation changes, preserve charge while held.

## End-to-end schedule R100-Q08-2

[Implementation schedule Q08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q08) · [Step 1](../../../crates/samueldb-adaptive/src/compression_advisor.contract.md#end-to-end-schedule-r100-q08-1) · [Step 3](../../../crates/samueldb-adaptive/src/rollback.contract.md#end-to-end-schedule-r100-q08-3). Documentary acceptance only; not executed.

Q08 role 2. Match Q08 parity evidence, target scope/current generation, actual retention/pins and clean up trial artifacts before routing admissible owner advice. Control active held historical extent blocks reclaim claims even on lossless faster T. Report advice or ineligible, never mark old bytes unreachable or release reader charges.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Measure exact compression parity/retention witness, current generation, owned pinned bytes and recommendation class without invoking destructive provider operation. Independent retention oracle marks active historical/restore extent as not reclaimable even under successful lossless trial. Advice claiming those bytes free, replacing retention condition with speed or reclaiming a held extent blocks qualification.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use permitted storage-api capability and policy/custody witness plus private scoped telemetry to compare physical recommendations, not actual deletion or promotion. Validate required retention/held extents and reserve analysis scratch before issuing owner-facing proposal; release only resources the analysis owns. Missing qualified restore/retention dependency blocks reclamation claim even if workload favors compaction; no direct provider mutation or weakened protection.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Verified unpinned obsolete extent under complete retention evidence may contribute to owner-facing reclaim advice. Held snapshot or unproved restore dependency refuses reclaim certification, preserving retained bytes and charges. Dispose analysis artifacts only, not live extents or previously approved state. Retry advice with independently refreshed retention/owner scope and checked budget, never delete/release on telemetry alone.

## Master clause reconciliation R118 M17-014

[Pinned master clause M17-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L924-L924) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-014). Reviewed-partial; design only, runtime NotRun.

A proposed physical storage selection must carry a compatible descriptor/custody basis and the same authoritative cut as measured logical results, plus cost of temporarily parallel generations and retained readers. Do not compare a smaller stream under weaker guarantees with the active representation as if it were eligible. Missing parity, retention or exact transition cover disqualifies advice for adoption without affecting active state.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified advisory storage optimization independent of G1-V memory-only provider and separate from D1C bootstrap. Require protected custody, exact semantic/cut parity, real workload measurements and retained-byte/pin evidence before proposing safe reclaim or migration. While gated leave authoritative storage untouched, never launch compaction or delete from advice or predicted savings.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use storage-api capability and approved scope/retention/pinned-reader evidence plus measured workload from allowed observability/governance ports. Concrete storage maintenance owner decides actual move/compaction and reclaim; no direct link to SSTable, WAL or object deletion implementation. Unproved retention or incompatible descriptor refuses reclaim certainty and cannot free held bytes from a model estimate.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Compare scoped retained physical bytes across two otherwise matching synthetic cohorts, one verified safely reclaimable obsolete generation, one protected by a live old snapshot or retained recovery obligation. Independent owner/pin ledger permits only former to inform reclaim estimate; neither runs reclamation. Retain scope, before/after accounting, protection and coverage proof, and verify held byte grant remains charged.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L79: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R123 | Review section |
| Observability | L63: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EA60C771007D4ECE030A-9E73E878F3 | 14 | requirement_group |
| REQ-EA60C771007D4ECE030A-53D0C7ED15 | 19 | requirement_group |
| TEST-EA60C771007D4ECE030A-2B1D6194EB | 24 | evidence_group |
| TEST-EA60C771007D4ECE030A-1490C7B0CB | 63 | evidence_group |
| TEST-EA60C771007D4ECE030A-CC7556B990 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input StorageCohort, RetentionPins and ScratchBudget; output derived physical recommendation with authorizing dependency list only. Compare allowed strategies under same semantic/custody guarantees, preserve independently held pins and mark unknown covers as ineligible. Drop sampled private state on failure. Fixture: verified obsolete generations can inform a compaction proposal; a required restore dependency prevents reclaim estimate from being treated as approval. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Explain expected model, named thresholds, alternative and rollback; does not itself execute; existing IDs REQ-EA60C771007D4ECE030A-9E73E878F3, REQ-EA60C771007D4ECE030A-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R127; L98: Use storage-api capability and approved scope/retention/pinned-reader evidence plus measured workload from allowed observability/governance ports. Concrete storage maintenance owner decides actual move/compaction and reclaim; no direct link to SSTable, WAL or object deletion implementation. Unproved retention or incompatible descriptor refuses reclaim certainty and cannot free held bytes from a model estimate.; existing IDs TEST-EA60C771007D4ECE030A-CC7556B990 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R113; L80: Verified unpinned obsolete extent under complete retention evidence may contribute to owner-facing reclaim advice. Held snapshot or unproved restore dependency refuses reclaim certification, preserving retained bytes and charges. Dispose analysis artifacts only, not live extents or previously approved state. Retry advice with independently refreshed retention/owner scope and checked budget, never delete/release on telemetry alone. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R135; L104: Compare scoped retained physical bytes across two otherwise matching synthetic cohorts, one verified safely reclaimable obsolete generation, one protected by a live old snapshot or retained recovery obligation. Independent owner/pin ledger permits only former to inform reclaim estimate; neither runs reclamation. Retain scope, before/after accounting, protection and coverage proof, and verify held byte grant remains charged.; existing IDs TEST-EA60C771007D4ECE030A-CC7556B990 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EA60C771007D4ECE030A-9E73E878F3, REQ-EA60C771007D4ECE030A-53D0C7ED15 and existing verification identifiers TEST-EA60C771007D4ECE030A-CC7556B990 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Provider capabilities, pinned-reader and retained-byte evidence plus workload → inert storage proposal. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [223-p072-adaptive-storage-migration.md](../../../docs/implementation/223-p072-adaptive-storage-migration.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

### Normative behaviour and paired acceptance

**REQ-EA60C771007D4ECE030A-R154-01.** MUST require exact cut/retention/pin and custody parity before qualifying storage advice

**TEST-EA60C771007D4ECE030A-R154-01 (NotRun; verifies REQ-EA60C771007D4ECE030A-R154-01).** Migration shows latest rows equal but omits old reader at c7; proposal cannot qualify from latest-row comparison. (NotRun).

**REQ-EA60C771007D4ECE030A-R154-02.** MUST preserve storage maintenance/reclaim authority with provider owner

**TEST-EA60C771007D4ECE030A-R154-02 (NotRun; verifies REQ-EA60C771007D4ECE030A-R154-02).** Recommend reorganizing runs R1,R2 while reader pins R1; verify no direct compaction/reclaim request absent independent approved operation. (NotRun).

### Applicability and remaining decisions

Later storage optimization, not D1C bootstrap. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compute storage maintenance benefits against both the immutable source cut and retained reader set. Distinguish live logical data, physical old generations, candidate bytes, and reclaimable bytes verified by owner. If projected cleanup needs capacity already held by another operation, report feasibility unknown or insufficient rather than treating anticipated reclamation as a grant.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [397-r059-adaptive-storage-contract.md](../../../docs/implementation/397-r059-adaptive-storage-contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-EA60C771007D4ECE030A-R193-01.** The recommendation MUST exclude pin-retained bytes from immediate reclaim claims and account separately for peak shadow staging.

**TEST-EA60C771007D4ECE030A-R193-01 (NotRun; verifies REQ-EA60C771007D4ECE030A-R193-01).** Old runs hold 40 and 70 bytes; 40-byte run pinned; replacement requires 60 bytes and remaining free capacity 50. Proposal is not immediately feasible even if final stable footprint improves. No provider compaction.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select qualified storage-family maintenance actions and physical lease/peak-grant evidence..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

AdviseTier(baselineRunningLower,candidateRunningUpper,migrationUpper,verificationUpper,overlapReserveUpper,resourceEvidence,grant)→Advisory. This local single metric edition receives complete already defined nonnegative integer cost points in same sealed horizon and unit (identity weight 1 only; wider weighted multiunit calculus separate). Validate matching scope, generation, hard durability/residency/retention/capability gates, actual peak headroom independent of eventual old-reader reclaim. Sum candidate running upper+migration+verification+overlap in checked u128, compare to baseline lower; favorable if strictly lower and all terms known, tie retains baseline; return exact BenefitDirection (Savings|Cost|Tie) and u128 magnitude computed by subtracting smaller total from larger, with Tie magnitude zero; no signed overflow or fabricated precision. No physical tier action.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [397-r059-adaptive-storage-contract.md](../../../docs/implementation/397-r059-adaptive-storage-contract.md).

**REQ-EA60C771007D4ECE030A-R195-01.** Storage advice MUST compute conservative net lower-bound from all known qualified terms and separately prove stage headroom.

**TEST-EA60C771007D4ECE030A-R195-01 (NotRun; verifies REQ-EA60C771007D4ECE030A-R195-01).** AL10 100−65−25−0−15=−5 retains baseline; 120−65−25−5−15=10 suggests tier only if peak headroom independently enough. Missing verification cost Unknown, not zero. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/storage_advisor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EA60C771007D4ECE030A-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/storage_advisor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EA60C771007D4ECE030A-R196-01 (NotRun; verifies REQ-EA60C771007D4ECE030A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/storage_advisor.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-EA60C771007D4ECE030A-R233-01.** Conservative single-unit exact cost points and independent hard gate/peak headroom; unsigned checked representation and exact benefit direction; unknown cost not zero. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-EA60C771007D4ECE030A-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL10 negative5 retains baseline; positive10 only with headroom eligible; missing verification unknown. Verify selected actual source and default-off graph separately, no production qualification.
