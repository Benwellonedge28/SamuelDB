---
document_id: "SDB-DOC-30DB340C04A543FF78C1"
title: "Rust contract: crates/samueldb-numeric/src/expression.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/expression.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/expression.contract.md"
implementation_path: "crates/samueldb-numeric/src/expression.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-30DB340C04A543FF78C1-9E73E878F3","REQ-30DB340C04A543FF78C1-53D0C7ED15","REQ-30DB340C04A543FF78C1-R148-01","REQ-30DB340C04A543FF78C1-R148-02","REQ-30DB340C04A543FF78C1-R165-01","REQ-30DB340C04A543FF78C1-R193-01","REQ-30DB340C04A543FF78C1-R195-01","REQ-30DB340C04A543FF78C1-R196-01","REQ-30DB340C04A543FF78C1-R196-02","REQ-30DB340C04A543FF78C1-R234-01"]
test_ids: ["TEST-30DB340C04A543FF78C1-2B1D6194EB","TEST-30DB340C04A543FF78C1-A430D5F66D","TEST-30DB340C04A543FF78C1-AB7845C4C1","TEST-30DB340C04A543FF78C1-R148-01","TEST-30DB340C04A543FF78C1-R148-02","TEST-30DB340C04A543FF78C1-R165-01","TEST-30DB340C04A543FF78C1-R193-01","TEST-30DB340C04A543FF78C1-R195-01","TEST-30DB340C04A543FF78C1-R196-01","TEST-30DB340C04A543FF78C1-R196-02","TEST-30DB340C04A543FF78C1-R234-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P006","P099"]
prior_document_sha256: "c9c204025134ed067c4b0a231db6fd80ce7d09eadef87d12777573f85671e79f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "33c6fc08e6e519a4acba6135387d561ee76abf3c202e536909a7cdb573e09792"
paired_requirement_tests: [{"requirement":"REQ-30DB340C04A543FF78C1-R148-01","test":"TEST-30DB340C04A543FF78C1-R148-01","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R148-02","test":"TEST-30DB340C04A543FF78C1-R148-02","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R165-01","test":"TEST-30DB340C04A543FF78C1-R165-01","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R193-01","test":"TEST-30DB340C04A543FF78C1-R193-01","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R195-01","test":"TEST-30DB340C04A543FF78C1-R195-01","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R196-01","test":"TEST-30DB340C04A543FF78C1-R196-01","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R196-02","test":"TEST-30DB340C04A543FF78C1-R196-02","status":"NotRun"},{"requirement":"REQ-30DB340C04A543FF78C1-R234-01","test":"TEST-30DB340C04A543FF78C1-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select AD opcode/type/profile and exact dispatch/dependency contract independently of scalar execution."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["DAG-AD-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-numeric/src/expression.rs

**Revision 043 P006:** [Candidate refinement](../../../docs/implementation/232-p006-exact-forward-ad.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/expression.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Registered component fields/operators and numeric context → checked combined value or typed operation

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify component compatibility, preserve multiplicity/order policy and check work before combination

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or Unsupported before materializing huge result

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Mismatched dimensions/default contexts reject while exact shape remains equal
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Numeric façade, canonical text and expression boundaries (R082)

Bind operator signature and literal/context dependencies before evaluation; preserve operand order and failure behavior unless a qualified exact rewrite proves both. 0·(1/0) cannot be simplified to a successfully evaluated zero. Do not dispatch expressions by display operator name if role/type or context revisions differ.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M10-061](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m10-061).

Expose P006 as explicit exact differentiation input: pure validated acyclic expression, selected stable variable, rule edition and exact rational bindings. Traverse by node identity, preserving repeated operand edges. Reject rounded, discontinuous or unknown derivative without incomplete tangent; parsed expression or archived derivative result never grants execution. Fixture x*x at x=1/3 produces value 1/9 and tangent 2/3 even when both operands share one node.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

EvaluateForwardDual takes qualified P006 graph/root, exact rational environment and selected variable identity. Bind every opcode and context before evaluation, seed selected variable 1 and others 0, and memoize by stable node while preserving each incoming edge in product/quotient rules. Fixture x+x at x=1/3 yields (2/3,2); an unqualified rounded operation in the required reachable graph refuses rather than minting derivative via finite differences.

## Paired interface R091 · G05

[Integration rule G05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g05) · [Counterpart](../../../crates/samueldb-numeric/src/arithmetic.contract.md).

G05 ← crates/samueldb-numeric/src/arithmetic.contract.md. RunForwardGraph(boundDAG,selectedSymbol,ruleContext,grant) checks all required supported rules and bindings, visits topologically, keeps shared node result once but counts each operand edge, and publishes only after root pair complete. Fixture x*x with shared node x=1/3 gives (1/9,2/3); an unsupported rounded node or a failed quotient blocks the entire derivative rather than filling tangent 0.

## Implementation acceptance R094-MODEL-12

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

For optional P006, f(x)=x/(1+x) at x=2 yields exact (2/3,1/9); x=−1 yields domain refusal without primal or tangent. Check reachable graph, exact rational bindings and registered derivative rule edition before evaluation, and withhold owned result until value and tangent both complete; budget stops on one lane drop both.

## End-to-end schedule R101-N01-3

[Implementation schedule N01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n01) · [Step 1](../../../crates/samueldb-numeric/src/symbolic.contract.md#end-to-end-schedule-r101-n01-1) · [Step 2](../../../crates/samueldb-numeric/src/lib.contract.md#end-to-end-schedule-r101-n01-2). Documentary acceptance only; not executed.

N01 role 3/3 · Evaluate the qualified graph with shared exact rational dual x=(2/3,1), preserving both incoming edges: expected (4/9,4/3). Cancel after the primal or before finishing tangent and release all private values, withholding both outputs. Do not infer signatures or rules from an unavailable registry edition or treat partial primal as proof of derivative success.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For separately admitted P006, capture approved DAG/rule edition plus operand-edge count and observed exact primal/tangent on R101-N01 shared x*x at x=2/3. A fresh rational oracle gives (4/9,4/3) with one shared x node and two edges. Withhold both values if cancellation wins after primal or a required rule is unavailable; a derivative of 2/3, partial tangent or persisted side effect is a signoff blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

For optional P006, consume the inert qualified DAG, explicit exact Rational bindings, differentiation variable, stable rule edition and per-operation work grant. Verify all required opcodes and context before evaluation; complete primal plus tangent atomically and hand immutable pair to typed caller. Missing derivative rule or context does not fall back to finite differencing, partial gradient or execution on deserialization.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A validated exact P006 DAG with supported rules and live budget can release both value and tangent. A missing derivative rule refuses that operation, and cancellation after primal leaves no successful primal-only derivative or default tangent. Dispose staged dual intermediates and maintain original expression; retry under fresh admitted budget or separate qualified rule edition, never by switching to host finite differences.

## Master clause reconciliation R118 M10-051

[Pinned master clause M10-051](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L541-L541) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m10-051). Reviewed-partial; design only, runtime NotRun.

Keep lazy/deferred exact expression nodes inert at inspection, transport and validation; only explicit evaluation binds inputs, selected profile and actual charged work. Loading a graph with shared x*x references can verify shape without multiplying, and importing a saved derivative does not verify it by rerunning P006. With cancellation before complete result, keep original immutable expression and no evaluated prefix; an unavailable evaluator cannot silently materialize under another profile.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later P006 exact forward differentiation: primal-only or unsupported opcode acceptance must not qualify output. Require pure validated DAG, qualified exact Rational bindings and approved derivative context before execution; keep inert transport separate when this route is gated. Exit with exact value/tangent and shared-edge/domain/cancel fixtures under [232 p006 exact forward ad](../../../docs/implementation/232-p006-exact-forward-ad.md); first G1-V scalar arithmetic does not imply derivative behavior.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Numeric may use resource/error and its own exact kernels, not depend on extension runtime, model or query to assign P006 derivative rules. The qualified caller supplies a validated typed inert rule/graph context through existing owner interfaces; numeric computes only approved exact dual operations before complete result handoff. Missing rule or truth about graph binding blocks evaluation, not plugin search or fallback to host approximation.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-P006-DUAL: admitted exact forward derivative of (x+x)/(1−x) at x=1/3 yields value 1 and tangent 9/2; independent algebra gives 2x/(1−x) and derivative 2/(1−x)^2. Capture pinned rule edition, shared x-edge multiplicity and both observed components. At x=1, denominator-zero refusal emits neither primal nor tangent; absence of a qualified context never triggers host finite differences.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-017 · ExactRationalForwardDerivative](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-017)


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
| Dependencies | L69: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L55: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | L107: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-30DB340C04A543FF78C1-9E73E878F3 | 14 | requirement_group |
| REQ-30DB340C04A543FF78C1-53D0C7ED15 | 19 | requirement_group |
| TEST-30DB340C04A543FF78C1-2B1D6194EB | 24 | evidence_group |
| TEST-30DB340C04A543FF78C1-A430D5F66D | 63 | evidence_group |
| TEST-30DB340C04A543FF78C1-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional P006 exact forward AD: caller-bound pure typed DAG, selected variable identity, exact Rational environment/rules and scoped grant → complete (value,tangent) plus bound evidence.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [232-p006-exact-forward-ad.md](../../../docs/implementation/232-p006-exact-forward-ad.md) · [231-p005-symbolic-canonicalization.md](../../../docs/implementation/231-p005-symbolic-canonicalization.md) · [symbolic.contract.md](symbolic.contract.md) · [bigrational.contract.md](bigrational.contract.md).

### Normative behaviour and paired verification

**REQ-30DB340C04A543FF78C1-R148-01.** MUST evaluate in valid graph order, memoize shared nodes but retain edge multiplicity. Seed selected variable=1 and others/constants=0; registered add/subtract, multiply and divide under admitted exact rational rules; zero divisor refuses.

**TEST-30DB340C04A543FF78C1-R148-01 (NotRun; verifies REQ-30DB340C04A543FF78C1-R148-01).** NotRun: with x=2 and y=3, derivative w.r.t x of shared x*y+x*y -> value 12,tangent 6; (x+1)/x at x=2 ->3/2,-1/4. Check dual values by independent algebra.

**REQ-30DB340C04A543FF78C1-R148-02.** MUST resolve required reachable opcode/rule/context before returning value+tangent; unsupported derivative, domain and resource failure stay distinct. No finite difference approximation or value-only success if tangent cannot finish.

**TEST-30DB340C04A543FF78C1-R148-02 (NotRun; verifies REQ-30DB340C04A543FF78C1-R148-02).** NotRun: graph with reachable unsupported rounded operator refuses derivative; cancel after primal before tangent handoff, no pair/derivative transfers and original graph remains. A supported constant returns exact value and tangent zero.

### Applicability and open decisions

Not G1-V. Caller owns rule profile, expression source and any persistent lineage; no query/extension runtime dependency or execution authority.

**Open before D4:** P006 derivative table and qualified graph binding, exact rational work bound and result-provenance evidence remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md).

**REQ-30DB340C04A543FF78C1-R165-01.** Numerical expression operations outside the selected exact scalar requirements MUST remain independent optional profile choices; a recognized opcode or inert syntax MUST NOT admit derivative/dual-output evaluation within the first scalar cell.

**TEST-30DB340C04A543FF78C1-R165-01 (NotRun; verifies REQ-30DB340C04A543FF78C1-R165-01).** NotRun: Present an optional derivative descriptor with valid scalar operands but no optional admission; ensure typed unsupported and no partial value/tangent. An admitted scalar comparison stays exact.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep component arithmetic dispatch separate from registered symbolic structure. For the separately proposed dual-number AD subset, a derivative evaluation uses immutable value/tangent pairs and the exact operation context: Add sums both components, Multiply gives (a*b,a′*b+a*b′) using exact arithmetic; constants start tangent 0, chosen variable 1. Only a separately admitted dual operation may produce paired output; do not interpret unsupported opcodes or implicit scalar conversion. Stage both until complete.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [231-p005-symbolic-canonicalization.md](../../../docs/implementation/231-p005-symbolic-canonicalization.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-30DB340C04A543FF78C1-R193-01.** Optional derivative evaluation MUST preserve repeated-operand contributions and never expose a completed primal without its required tangent.

**TEST-30DB340C04A543FF78C1-R193-01 (NotRun; verifies REQ-30DB340C04A543FF78C1-R193-01).** Under an admitted exact AD context, x*x+x at x=3 returns (12,7). Cancel after primal computed before tangent transfer: no completed pair. Same request in Q0 without dual profile dispatches no derivative operation.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select AD opcode/type/profile and exact dispatch/dependency contract independently of scalar execution..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

DAG-AD-LOCAL1 derivative leaf accepts the admitted immutable original binary graph and symbol environment defined by symbolic.contract.md, not a normalized serialized graph or new parser. Reuse symbolic validation (whole graph references/arity/cycles/reachability and exact source identity) before evaluation. Exact AD uses original validated graph, not a silently rewritten graph. Same node enum, explicit chosen variable from exact complete symbol environment; reject missing/extra/duplicate binding before arithmetic, and unavailable derivative opcode before node execution. Iterate a deterministic canonical original-root DFS postorder, computing each node once under charged stack/storage; repeated edges preserve contributions. Pair=(owned Rational value,owned Rational tangent); literal tangent0; symbol tangent1 iff exact ID equals admitted differentiation variable, else0. Add/sub componentwise; Multiply=(uv,u'v+uv'); Divide first verify v≠0 then (u/v,(u'v−uv')/v²). Use charged canonical sign-inverted copies for subtraction. DomainError maps existing local InvalidValue/division_by_zero when proved; UnsupportedDerivative maps Unsupported in admitted scope; no new shared codes. Return whole private (source identity and immutable graph witness, rule edition, variable identity, owned pair), no crypto digest claim (external digest/registry left held). Avoid evaluating node twice; release intermediate pair when all outgoing consumer edge occurrences consumed and original root result retained; count edge multiplicity via checked counters; no partial primal or tangent. Zero derivative still exact Rational(0/1).

Private source witness is the caller-admitted fixture identity and validated original graph borrowed for the result witness lifetime; no digest or uncharged owned graph clone. If an owned witness is needed, stage and separately charge complete copy before transfer; this candidate returns the borrowed witness and owned value/tangent.

Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [231-p005-symbolic-canonicalization.md](../../../docs/implementation/231-p005-symbolic-canonicalization.md) · [232-p006-exact-forward-ad.md](../../../docs/implementation/232-p006-exact-forward-ad.md) · [symbolic.contract.md](symbolic.contract.md).

**REQ-30DB340C04A543FF78C1-R195-01.** Local AD MUST compute each admitted original node once with all repeated edges and exact dual rules, preserve graph/rule identity, then transfer primal and tangent together.

**TEST-30DB340C04A543FF78C1-R195-01 (NotRun; verifies REQ-30DB340C04A543FF78C1-R195-01).** AD01: x*x at x=1/3 gives (1/9,2/3); 1/x at 2 gives (1/2,−1/4); x*y+x with x=3,y=2 wrt x returns (9,3), repeated edges not dropped; v=0 proves domain refusal. Deny second component hold and observe no pair. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-numeric/src/expression.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DAG-AD-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-30DB340C04A543FF78C1-R196-01.** Preserve exact approved role crates/samueldb-numeric/src/expression.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-30DB340C04A543FF78C1-R196-01 (NotRun; verifies REQ-30DB340C04A543FF78C1-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-numeric/src/expression.contract.md membership and scope DAG-AD-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. numeric-dag-ad-local1 -> tests/integration/rounded_symbolic_and_ad.rs (relative ../../../tests/integration/rounded_symbolic_and_ad.rs).

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [rounded_symbolic_and_ad.contract.md](../../../tests/integration/rounded_symbolic_and_ad.contract.md).

**REQ-30DB340C04A543FF78C1-R196-02.** crates/samueldb-numeric/src/expression.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-30DB340C04A543FF78C1-R196-02 (NotRun; verifies REQ-30DB340C04A543FF78C1-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/rounded_symbolic_and_ad.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented exact forward AD over original binary graph with caller-admitted source/edition, complete exact binding and chosen variable. Validate before arithmetic via shared symbolic DFS; every node evaluated once, repeated child occurrences counted with checked counters and retained pair disposed when last consumer occurrence drains. Apply exact dual product and quotient formulas, zero divisor refused before tangent; result whole owned primal/tangent plus borrowed original graph, source edition and variable. No parser, rewritten execution, registry, persistence or public differentiation. AD01 includes x*x at 1/3→(1/9,2/3), 1/x at2→(1/2,−1/4), x*y+x at x3/y2→(9,3), zero divisor, late measured work refusal and cancellation; private approved R197 child tested.

REQ-30DB340C04A543FF78C1-R234-01 / TEST-30DB340C04A543FF78C1-R234-01 — runtime observation remains separate from this contract.
