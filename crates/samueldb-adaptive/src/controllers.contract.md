---
document_id: "SDB-DOC-30BB57503EF2105F292D"
title: "Rust contract: crates/samueldb-adaptive/src/controllers.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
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
requirement_ids: ["REQ-30BB57503EF2105F292D-9E73E878F3","REQ-30BB57503EF2105F292D-53D0C7ED15","REQ-30BB57503EF2105F292D-R154-01","REQ-30BB57503EF2105F292D-R154-02"]
test_ids: ["TEST-30BB57503EF2105F292D-2B1D6194EB","TEST-30BB57503EF2105F292D-A430D5F66D","TEST-30BB57503EF2105F292D-CC7556B990","TEST-30BB57503EF2105F292D-R154-01","TEST-30BB57503EF2105F292D-R154-02"]
referenced_requirement_ids: ["F74","P077","P099"]
prior_document_sha256: "a60664f39659054fe093638103fd1ea42323f81b453d7aba37e6abc74410a36a"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88cd99159d055db35bc71b15ea09cb31ef9861554e0102cff43b0778b044c253"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-30BB57503EF2105F292D-9E73E878F3","REQ-30BB57503EF2105F292D-53D0C7ED15"],"dependency":["TEST-30BB57503EF2105F292D-CC7556B990"],"verification":["TEST-30BB57503EF2105F292D-CC7556B990"]}}
paired_requirement_tests: [{"requirement":"REQ-30BB57503EF2105F292D-R154-01","test":"TEST-30BB57503EF2105F292D-R154-01","status":"NotRun"},{"requirement":"REQ-30BB57503EF2105F292D-R154-02","test":"TEST-30BB57503EF2105F292D-R154-02","status":"NotRun"}]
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
