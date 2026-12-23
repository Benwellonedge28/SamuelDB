---
document_id: "SDB-DOC-09E44A8B3ABDF517E9D7"
title: "Contract: crates/samueldb-extension-api/src/pure_eval.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/pure_eval.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/pure_eval.contract.md"
implementation_path: "crates/samueldb-extension-api/src/pure_eval.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-09E44A8B3ABDF517E9D7-R152-01","REQ-09E44A8B3ABDF517E9D7-R152-02","REQ-09E44A8B3ABDF517E9D7-R193-01","REQ-09E44A8B3ABDF517E9D7-R195-01","REQ-09E44A8B3ABDF517E9D7-R196-01","REQ-09E44A8B3ABDF517E9D7-R233-01"]
test_ids: ["TEST-09E44A8B3ABDF517E9D7-F727EBBDC1","TEST-09E44A8B3ABDF517E9D7-60D661E9E1","TEST-09E44A8B3ABDF517E9D7-6E05B205D0","TEST-09E44A8B3ABDF517E9D7-R152-01","TEST-09E44A8B3ABDF517E9D7-R152-02","TEST-09E44A8B3ABDF517E9D7-R193-01","TEST-09E44A8B3ABDF517E9D7-R195-01","TEST-09E44A8B3ABDF517E9D7-R196-01","TEST-09E44A8B3ABDF517E9D7-R233-01"]
referenced_requirement_ids: ["P049","P052"]
prior_document_sha256: "7841dfd7fb35b23bba79af6d5bd29d22ddcb85bef0cba7bcae6be982c4cf89dd"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "27492997ea1f66efab681a1d8b4006d4dcb27c28bf00bbd0f6bb5a4badb197ac"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-09E44A8B3ABDF517E9D7-6E05B205D0"],"verification":["TEST-09E44A8B3ABDF517E9D7-6E05B205D0"]}}
paired_requirement_tests: [{"requirement":"REQ-09E44A8B3ABDF517E9D7-R152-01","test":"TEST-09E44A8B3ABDF517E9D7-R152-01","status":"NotRun"},{"requirement":"REQ-09E44A8B3ABDF517E9D7-R152-02","test":"TEST-09E44A8B3ABDF517E9D7-R152-02","status":"NotRun"},{"requirement":"REQ-09E44A8B3ABDF517E9D7-R193-01","test":"TEST-09E44A8B3ABDF517E9D7-R193-01","status":"NotRun"},{"requirement":"REQ-09E44A8B3ABDF517E9D7-R195-01","test":"TEST-09E44A8B3ABDF517E9D7-R195-01","status":"NotRun"},{"requirement":"REQ-09E44A8B3ABDF517E9D7-R196-01","test":"TEST-09E44A8B3ABDF517E9D7-R196-01","status":"NotRun"},{"requirement":"REQ-09E44A8B3ABDF517E9D7-R233-01","test":"TEST-09E44A8B3ABDF517E9D7-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact graph/node and meter encodings, numeric context and qualified evaluation profile."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-extension-api/src/pure_eval.rs

**Revision 045 P049:** [Candidate refinement](../../../docs/implementation/287-p049-untrusted-extension-isolation.md). Existing authority remains controlling.

**Revision 041 P052:** [Controlling candidate refinement](../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md); no authority transfer.

**Proposed Safe Rust source, not implemented.** Owner: extension-api. [Design](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [Qualification](../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Evaluate bounded deterministic values without a host capability surface; emit no private result after revocation.

## Acceptance
X01/X05/X06/X07: exact arithmetic, scoped result and replay isolation.

## Extension identity and pure execution (R081)

Evaluate a conditional by evaluating its condition then only the chosen branch; use a fresh logical evaluation frame per bounded fold element. Under identical cost policy, comparing memoized shared nodes is meaningful only within their own frame. A trap in an unselected branch is not evaluated, while a cancellation at publication discards the computed value.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**Evaluate(proved graph, typed arguments, reserved grant, pinned numeric context) → private typed value or typed failure.** Validate arguments first, evaluate deterministic graph order while charging work before each step, and return privately only after type/size checks. Exact rational 1/3 remains exact; one-short budget before a required arithmetic step fails and publishes nothing.

## Paired interface R090 · D11

[Integration rule D11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d11) · [Counterpart](../../../crates/samueldb-extension-api/src/pure_validation.contract.md).

**D11 consumer ← Pure Validation (crates/samueldb-extension-api/src/pure_validation.rs).** Match proof to graph and invocation's actual context, reserve bounded execution, then evaluate deterministic order. A matching fold may yield one private typed result; proof/context mismatch or one-short allowance defeats execution/publication and refunds staging. Pure evaluation cannot claim active deployment.

## Implementation acceptance R094-OPS-23

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**EXT-A02.** Exact integer/rational program computes 1/3 twice under equivalent admitted immutable context, yielding identical typed values. At one fewer runtime unit before a charged arithmetic step, output remains private and is discarded. Current release revocation also emits no value, although computation may finish; grant counters return to baseline without fallback.

## End-to-end schedule R098-O07-2

[Implementation schedule O07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o07) · [Step 1](../../../crates/samueldb-extension-api/src/pure_validation.contract.md#end-to-end-schedule-r098-o07-1) · [Step 3](../../../crates/samueldb-extension-api/src/permission.contract.md#end-to-end-schedule-r098-o07-3). Documentary acceptance only; not executed.

**O07 · Evaluate privately.** Use only validated proof and bounded verified grant; positive input yields exact 1/3 without public intermediate results. On one-short allowance fail before the charged step, drop private values and release unused grant; no external side effects or fallback provider.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Pure-evaluation signoff.** Capture actual host-owned allowance, release-scope decision and evaluator result boundary. Compare allowed exact rational 1/3 against independent fixture oracle; one-short budget control must not output completed value. Then cancel after private computation and before publication: release zero bytes and return memory/work reservation per owning budget semantics, without native fallback.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Consume already validated bounded program and typed exact inputs under invocation grant; evaluate privately, then offer typed value only to the existing permission/publication gate. Type, quota, cancellation or stale grant invalidates release and disposes private values; evaluator has no transaction, host-provider or stored-effect replay authority and cannot substitute native execution.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** Invalid proof/context before runtime means no admitted invocation; close staged typed arguments and require valid exact proof on retry. Runtime allowance exhausted after private evaluation begins publishes no value; release private graph/frame buffers under owner accounting. Revocation after computation also discards value and requires a newly authorized read/call where allowed, not native fallback or automatic rerun over committed state.

## Master clause reconciliation R120 M29-007

[Pinned master clause M29-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1245-L1245) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m29-007). Reviewed-partial; design only, runtime NotRun.

An extension operator with a qualified pure path receives only bounded scoped typed operands and versioned deterministic numeric/context rules. It cannot substitute a compiled native callback, independently access storage, or declare complete user result beyond its returned private value. Unknown operator proof or unauthorized operand refuses before release; query owner retains exact integration and result claims.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Qualified optional PEX1 pure execution is outside first G1-V. Require exact deterministic artifacts/typed graph, accounted allowances, private-result revocation and independently verified no host capability access. Leave unavailable until qualified; no remote imitation, native execution or demand to enable extensions for local embedded data access.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Extension API may use types/core/resource/security evidence, but pure evaluator must not acquire query, transaction, WAL, storage or network edges to perform user work or replay state. Accept proved pure graph under bounded context and keep result private until checked release. Missing proof disables evaluation, with no seeded host/native fallback.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**PEX1 evaluation worksheet.** Separately qualified pure artifact returns exact rational 1/3 verified against independent arithmetic oracle rather than same interpreter. Inject one-short allowance or authority invalidation before release; no public output and bounded private graph/results retired. Retain cost-profile identity and actual charge/entry/sink counters; no host capability use or replay claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | L9: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R126 | Review section |
| Requirements | L23: literal candidate | Review context |
| Invariants | L47: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R108 | Review section |
| Data model | L17: literal candidate | Review context |
| Interfaces | L1: Contract: crates/samueldb-extension-api/src/pure_eval.rs | Review section |
| Behaviour | L10: literal candidate | Review context |
| Integration | L19: Implementation handoff R085 | Review section |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L23: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L55: Failure decisions R112 | Review section |
| Recovery | L55: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R122 | Review section |
| Observability | L43: Implementation sign-off evidence R103 | Review section |
| Testing | L12: Acceptance | Review section |
| Acceptance criteria | L12: Acceptance | Review section |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-09E44A8B3ABDF517E9D7-F727EBBDC1 | 12 | evidence_group |
| TEST-09E44A8B3ABDF517E9D7-60D661E9E1 | 43 | evidence_group |
| TEST-09E44A8B3ABDF517E9D7-6E05B205D0 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R085; L24: **Evaluate(proved graph, typed arguments, reserved grant, pinned numeric context) → private typed value or typed failure.** Validate arguments first, evaluate deterministic graph order while charging work before each step, and return privately only after type/size checks. Exact rational 1/3 remains exact; one-short budget before a required arithmetic step fails and publishes nothing. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R126; L78: **Dependency guard:** Extension API may use types/core/resource/security evidence, but pure evaluator must not acquire query, transaction, WAL, storage or network edges to perform user work or replay state. Accept proved pure graph under bounded context and keep result private until checked release. Missing proof disables evaluation, with no seeded host/native fallback.; existing IDs TEST-09E44A8B3ABDF517E9D7-6E05B205D0 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R112; L60: **Failure decisions:** Invalid proof/context before runtime means no admitted invocation; close staged typed arguments and require valid exact proof on retry. Runtime allowance exhausted after private evaluation begins publishes no value; release private graph/frame buffers under owner accounting. Revocation after computation also discards value and requires a newly authorized read/call where allowed, not native fallback or automatic rerun over committed state. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R134; L84: **PEX1 evaluation worksheet.** Separately qualified pure artifact returns exact rational 1/3 verified against independent arithmetic oracle rather than same interpreter. Inject one-short allowance or authority invalidation before release; no public output and bounded private graph/results retired. Retain cost-profile identity and actual charge/entry/sink counters; no host capability use or replay claim.; existing IDs TEST-09E44A8B3ABDF517E9D7-6E05B205D0 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Consumes an already proved typed graph, invocation arguments, reserved bounded work and pinned numeric context from validation/admission. Returns a private typed value or failure; the current release gate separately authorizes any outward value.

Related controlling paths: [pure_validation.contract.md](pure_validation.contract.md) · [capability.contract.md](capability.contract.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md).


**REQ-09E44A8B3ABDF517E9D7-R152-01.** A fold evaluation MUST isolate logical frames, so memoized results from the same node identity in one frame cannot substitute for values computed from different arguments in another frame.

**TEST-09E44A8B3ABDF517E9D7-R152-01 (NotRun; verifies REQ-09E44A8B3ABDF517E9D7-R152-01).** NotRun: Fold the sequence [2,5] with one shared expression node x+x. Compare memoized and non-memoized runs under equivalent grants; result sequence is [4,10] rather than [4,4] and no host interaction occurs.

**REQ-09E44A8B3ABDF517E9D7-R152-02.** Conditional evaluation MUST charge and evaluate only the selected branch under the pinned logical cost policy; a trap in an unselected branch MUST NOT escape into the result.

**TEST-09E44A8B3ABDF517E9D7-R152-02 (NotRun; verifies REQ-09E44A8B3ABDF517E9D7-R152-02).** NotRun: Evaluate a true conditional yielding exact rational 2/7 with a division-by-zero alternative, then flip the condition in a separate invocation. First yields the exact typed rational privately; second reports typed arithmetic failure and publishes nothing.

**Applicability:** Concurrency may prepare private evaluation, but frame separation, logical ordering and pinned precision remain mandatory. Pure evaluation owns neither capability admission nor the wire/storage codec for the resulting typed value.

**Open before D4:** Executable graph representation, numeric-context and cost-policy encoding, cancellation races and qualification are not established here. Pure profile remains inactive pending evidence.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Create separate per-invocation evaluation frame with ordered operands and logical meter; conditional branch choice follows admitted typed condition. Memoization is keyed by the validated frame/binding identity and exact node, never node alone; a meter exhaustion produces no partial output and no evaluation of remaining nodes.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [pure_validation.contract.md](pure_validation.contract.md) · [priority.contract.md](../../samueldb-resource/src/priority.contract.md).

**REQ-09E44A8B3ABDF517E9D7-R193-01.** Memoized result reuse cannot cross changed argument frames or bypass logical meter.

**TEST-09E44A8B3ABDF517E9D7-R193-01 (NotRun; verifies REQ-09E44A8B3ABDF517E9D7-R193-01).** Same graph node evaluates under x=2 then x=3; no result from first frame reused; one-unit-short budget refuses second evaluation without releasing partially evaluated expression.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact graph/node and meter encodings, numeric context and qualified evaluation profile..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own deterministic explicit frame stack evaluator with caller-owned exact n memo and frame slots, no recursion. Check proof basis and argument count, then scratch capacities, reset buffers. Use earlier-node order and three phases per frame: Start charges unseen node once and either resolves leaf or schedules cond/left; AfterLeftOrCondition selects right/branch, AfterRightOrBranch consumes child memo and writes parent. Memo hits do not recharge; equal left then right, conditional only chosen branch. Checked top index, max n frames, at most two child resolutions per evaluated nonleaf. Return root bool on success; on any failure clear private scratch and no partial result. On success copy root bool out, then clear both private scratch buffers before returning. Capacity/shape validation failure before admission leaves caller storage untouched.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [capability.contract.md](capability.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [extension.contract.md](extension.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-09E44A8B3ABDF517E9D7-R195-01.** Evaluator MUST meter only actually reached unseen nodes, select one branch and have bounded safe scratch custody.

**TEST-09E44A8B3ABDF517E9D7-R195-01 (NotRun; verifies REQ-09E44A8B3ABDF517E9D7-R195-01).** Nodes 0 Const(true),1 Const(false),2 Argument(0),3 If(0,2,1); arg true ⇒ true, visits3, node1 not visited. fuel2 ⇒ exhausted/no result; exact n buffers, one-short buffer refuses before evaluation.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/pure_eval.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-09E44A8B3ABDF517E9D7-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/pure_eval.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-09E44A8B3ABDF517E9D7-R196-01 (NotRun; verifies REQ-09E44A8B3ABDF517E9D7-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/pure_eval.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Caller-owned bounded explicit frame evaluator

**REQ-09E44A8B3ABDF517E9D7-R233-01.** Require exact n caller-owned opaque memo/frame slots, correct arity, nonzero executable fuel. No recursion, hidden heap or host effects. Start charges one visit per unseen node; Equal left then right and If condition then chosen branch; memo hits consume no visit. Need checked prior-index/capacity bounds even with proof. Copy scalar on success and reset all admitted scratch on success or exhaustion; pre-admission shape/capacity/zero-fuel refusal keeps prior scratch unchanged.

**TEST-09E44A8B3ABDF517E9D7-R233-01 (NotRun; verifies REQ-09E44A8B3ABDF517E9D7-R233-01).** Exact chosen-branch 3 visits, 2 fuel refusal, shared-node memo hit, 2048-deep explicit frame chain, and 1536 independent three-node DAG truth/visit cases plus one-short fuel. Opaque memo constructor compile-negative.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
