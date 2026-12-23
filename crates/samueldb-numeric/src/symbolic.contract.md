---
document_id: "SDB-DOC-EFC1556AA3775BE5EC49"
title: "Rust contract: crates/samueldb-numeric/src/symbolic.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/symbolic.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/symbolic.contract.md"
implementation_path: "crates/samueldb-numeric/src/symbolic.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EFC1556AA3775BE5EC49-9E73E878F3","REQ-EFC1556AA3775BE5EC49-53D0C7ED15","REQ-EFC1556AA3775BE5EC49-R148-01","REQ-EFC1556AA3775BE5EC49-R148-02","REQ-EFC1556AA3775BE5EC49-R193-01","REQ-EFC1556AA3775BE5EC49-R195-01","REQ-EFC1556AA3775BE5EC49-R196-01","REQ-EFC1556AA3775BE5EC49-R234-01"]
test_ids: ["TEST-EFC1556AA3775BE5EC49-2B1D6194EB","TEST-EFC1556AA3775BE5EC49-34388968DE","TEST-EFC1556AA3775BE5EC49-AB7845C4C1","TEST-EFC1556AA3775BE5EC49-R148-01","TEST-EFC1556AA3775BE5EC49-R148-02","TEST-EFC1556AA3775BE5EC49-R193-01","TEST-EFC1556AA3775BE5EC49-R195-01","TEST-EFC1556AA3775BE5EC49-R196-01","TEST-EFC1556AA3775BE5EC49-R234-01"]
referenced_requirement_ids: ["F45","P005","P006","P099"]
prior_document_sha256: "c0edb36edb4eacf14741c7665e7162bcdcca53fc1015ad23fc3409ff68f123c2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a107d400cc85e7c0aa8a94d0244526742ac221de59b50d739c297c29bab8baf7"
paired_requirement_tests: [{"requirement":"REQ-EFC1556AA3775BE5EC49-R148-01","test":"TEST-EFC1556AA3775BE5EC49-R148-01","status":"NotRun"},{"requirement":"REQ-EFC1556AA3775BE5EC49-R148-02","test":"TEST-EFC1556AA3775BE5EC49-R148-02","status":"NotRun"},{"requirement":"REQ-EFC1556AA3775BE5EC49-R193-01","test":"TEST-EFC1556AA3775BE5EC49-R193-01","status":"NotRun"},{"requirement":"REQ-EFC1556AA3775BE5EC49-R195-01","test":"TEST-EFC1556AA3775BE5EC49-R195-01","status":"NotRun"},{"requirement":"REQ-EFC1556AA3775BE5EC49-R196-01","test":"TEST-EFC1556AA3775BE5EC49-R196-01","status":"NotRun"},{"requirement":"REQ-EFC1556AA3775BE5EC49-R234-01","test":"TEST-EFC1556AA3775BE5EC49-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select exact rewrite registry/canonical comparator, inert graph descriptor and evaluation isolation; no execution activation."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
approved_design_scopes: ["DAG-AD-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-numeric/src/symbolic.rs

**Revision 043 P005:** [Candidate refinement](../../../docs/implementation/231-p005-symbolic-canonicalization.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/symbolic.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F45](../../../docs/implementation/features/F45.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Numeric value, source/target context and declared resources → checked exact/rounded result

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use typed unit/precision/representation, checked finite computations and explicit rounding/flags

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Numeric façade, canonical text and expression boundaries (R082)

Canonicalize a qualified finite acyclic typed DAG by visiting operands before parents. Flatten and order operand bytes only for registered total exact associative/commutative operators in their qualified domain; do not deduplicate multiplicity. x+x keeps two operands and a literal 1/0 stays symbolic when literal folding encounters domain failure; unknown operator or cycle refuses before canonical publication.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-047), [M10-048](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-048), [M10-049](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-049), [M10-050](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-050), [M10-053](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-053), [M10-054](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-054), [M10-055](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-055), [M39-055](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-055).

Keep deferred exact expressions as inert typed DAGs with stable child order, qualified opcode and bounded validation, never auto-materializing on transport. Apply only context-proven rewrites preserving domain errors; evaluation consumes an explicit budget and report unknown opcode separately. Fixture a self-reference refuses and multiplying zero by an expression with proven invalid denominator does not erase its error.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StageDeferredExpression takes immutable typed DAG, selected canonical rule profile, declared root and budgets; verify acyclicity, stable child positions and resource bounds before packaging, and do not materialize during transport. Fixture two references to the same authorized subexpression preserve edge multiplicity after round-trip; a dangling child, unknown mandatory opcode or unsupported domain rewrite refuses without evaluating a partial tree.

## Paired interface R092 · N10

[Integration rule N10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n10) · [Counterpart](../../../crates/samueldb-numeric/src/lib.contract.md).

N10 → crates/samueldb-numeric/src/lib.contract.md. ValidateSymbolicRoot takes exact opcode/type editions, immutable canonical graph and budget; prove acyclic reachability and preserve sharing/child ordinals before issuing inert validated expression, not executable capability. Fixture shared child referenced twice remains two edges; self-edge or unavailable required opcode rejects before evaluation.

## Implementation acceptance R095-MODEL-06

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under an admitted inert DAG profile, a root add references one shared exact integer literal 7 twice; decode must preserve both input edges and one literal identity without evaluating. Independently qualified materialization yields 14; truncated second reference or a backedge never yields canonical inert graph, and unavailable work leaves the original validated graph unchanged without partial exact result.

## End-to-end schedule R101-N01-1

[Implementation schedule N01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n01) · [Step 2](../../../crates/samueldb-numeric/src/lib.contract.md#end-to-end-schedule-r101-n01-2) · [Step 3](../../../crates/samueldb-numeric/src/expression.contract.md#end-to-end-schedule-r101-n01-3). Documentary acceptance only; not executed.

N01 role 1/3 · Freeze a qualified inert exact DAG with root Multiply and both child edges referencing node x under a registered immutable rule edition. Preserve sharing and edge multiplicity; a backedge or unregistered mandatory opcode refuses before an executable request exists. Cancellation while validating nodes leaves no admitted expression; raw archived bytes remain inert.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Qualify inert transport and separately authorized evaluation using the R101-N01 graph with one x node and two references from Multiply. Inspect observed canonical graph/edge multiplicity against a declarative fixture; verify no evaluation on transport, and malformed backedge or unregistered required opcode refuses before semantic output. Structural validation falsely credited as derivative evaluation or any incomplete retained DAG after rejection is a blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

From explicit scoped symbolic transport/admission take typed inert node descriptors, stable ordered child references, root and qualification evidence. Validate bounded acyclicity and registered required opcodes before producing deferred immutable graph; do not evaluate until a separately admitted caller requests an execution context and grant. Missing mandatory semantics may permit opaque transport only when independently qualified, never guessed lowering or implicit expansion.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A qualified inert DAG with known required opcodes may be retained without evaluation; a backedge, unresolved required child or unknown mandatory opcode refuses semantic graph admission. Opaque carriage, where independently allowed, conveys only original bytes and no evaluation right. Release provisional graph on rejection; fresh explicit evaluation still needs validated rule bindings and grant, not reuse of mere transport success.

## Master clause reconciliation R117 M10-054

[Pinned master clause M10-054](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L544-L544) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-054). Reviewed-partial; design only, runtime NotRun.

During qualified P005 serialization, compare complete structural witness bytes before sharing a canonical postorder record; a digest hit alone cannot deduplicate. Two backreferences to one exact x node in x+x remain separate operand edges. Reject forward references, invalid arity or unknown required opcode against the pinned profile before producing inert canonical transport; legacy stored bytes are not rewritten merely because a newer rewrite rule can normalize the same expression differently.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later P005 inert exact-expression canonicalization candidate: known opcode edition, bounded graph validation and structural canonicality are needed before accepting a typed DAG. Unknown required rule or unproved canonical operand identity leaves no semantic expression or running program. Exit with independent bytes, sharing/multiplicity and cycle/budget negative controls in [ p005 symbolic canonicalization](../../../docs/implementation/231-p005-symbolic-canonicalization.md); P006 evaluation is separate and remains gated.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Validate pure typed expression DAG and execute only approved algebraic rules supplied through a qualified caller; numeric uses resource/error and owns exact operation/domain evidence. Do not depend on languages, query, extension runtime or model to look up executable semantics on demand. Unknown mandatory opcode, missing effect/rule qualification or insufficient work blocks semantic use while explicitly qualified inert transport remains a distinct caller option.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-P005-SHARING: two references to a canonical exact typed subexpression z may be shared in an inert DAG for subtraction z−z; preserve both backward ordered references without evaluating on import. Log canonical structural equality check and node/edge counts against independent declared graph. Reverse operand order for distinct x,y under subtraction and require distinct canonical expression; unknown opcode or forward reference yields no validated semantic graph.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-016 · CanonicalSymbolicExpression](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-016)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L37: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | L55: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R123 | Review section |
| Observability | L63: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EFC1556AA3775BE5EC49-9E73E878F3 | 14 | requirement_group |
| REQ-EFC1556AA3775BE5EC49-53D0C7ED15 | 19 | requirement_group |
| TEST-EFC1556AA3775BE5EC49-2B1D6194EB | 24 | evidence_group |
| TEST-EFC1556AA3775BE5EC49-34388968DE | 63 | evidence_group |
| TEST-EFC1556AA3775BE5EC49-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional P005: immutable typed pure DAG with stable symbols/opcodes, canonicalization edition, root and scoped budget → qualified inert canonical graph or refusal, not authority to execute.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [231-p005-symbolic-canonicalization.md](../../../docs/implementation/231-p005-symbolic-canonicalization.md) · [expression.contract.md](expression.contract.md) · [bigrational.contract.md](bigrational.contract.md).

### Normative behaviour and paired verification

**REQ-EFC1556AA3775BE5EC49-R148-01.** MUST validate acyclicity, children, arity and admitted rules before rewrite. Flatten/order complete canonical operands only for qualified associative/commutative exact operations; preserve multiplicity and ordered edges elsewhere.

**TEST-EFC1556AA3775BE5EC49-R148-01 (NotRun; verifies REQ-EFC1556AA3775BE5EC49-R148-01).** NotRun: under registered exact addition, x+y and y+x yield equal normalized structure; x+x has two edges after dedupe; x-y and y-x remain distinct. Unknown mandatory opcode or dangling edge refuses.

**REQ-EFC1556AA3775BE5EC49-R148-02.** MUST refuse partial canonical graph after exhausted comparison/rewrite work; retain nonzero-domain proof requirements. x/x is not 1 without qualified nonzero domain. Opaque transfer where separately permitted is not successful semantic admission or execution.

**TEST-EFC1556AA3775BE5EC49-R148-02 (NotRun; verifies REQ-EFC1556AA3775BE5EC49-R148-02).** NotRun: x/x with unconstrained x remains unrewritten; inject backedge and separately cancel while sorting operands: no canonical output, old DAG unchanged, no evaluation side effect.

### Applicability and open decisions

Not G1-V. Structural semantic rules belong to supplied registered profile; serialization and transport are external; no plugin or parser dependency.

**Open before D4:** P005 rule registration, canonical-byte comparator and independently verified rewrite idempotency, resource accounting and forward compatibility remain pending.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Validate the entire supplied DAG before rewriting; traversal maintains explicit visiting/finished states under a charged stack, each edge checked against arity/type and registry. A shared finished child may be traversed once for validation, but each incoming operand edge remains present. Canonicalize bottom-up under the approved rewrite edition; compare canonical structural operands only where the qualified rule permits sorting. Any unavailable proof or exhausted comparison prevents completed graph publication.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [231-p005-symbolic-canonicalization.md](../../../docs/implementation/231-p005-symbolic-canonicalization.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-EFC1556AA3775BE5EC49-R193-01.** DAG validation MUST distinguish a backedge to a visiting node from reuse of a finished child and preserve repeated edges in canonicalization.

**TEST-EFC1556AA3775BE5EC49-R193-01 (NotRun; verifies REQ-EFC1556AA3775BE5EC49-R193-01).** Graph root Add points twice to the same leaf x (valid shared DAG; multiplicity two). A backedge from x to root is invalid; no partial canonical graph. A budget failure when comparing Add operands cannot be represented by equal ordering.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select exact rewrite registry/canonical comparator, inert graph descriptor and evaluation isolation; no execution activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

**DAG-AD-LOCAL1** selector numeric-dag-ad-local1 selects only symbolic.rs and expression.rs in addition to exact owner modules. Private graph input is an immutable finite Vec<Node> with root index and caller-admitted stable symbol environment; Node=Literal(canonical Rational)|Symbol(nonzero stable 16-byte fixture identifier)|Add|Subtract|Multiply|Divide with exactly two ordered child indices. Duplicate symbol IDs in declared binding environment invalid; all references use the same authenticated local fixture source/edition. This scope implements inert canonicalization and exact forward AD, no parser, registry installation, externally callable functions, persistent digest or wire profile. Internal symbolic canonicalization: validate complete graph node types/arity/reference extents incl unreachable nodes; DFS colour states white/gray/black with explicit charged stack, reject any gray edge, black reuse allowed; root traversal follows child order. All nodes must be reachable from root in this private graph (reject otherwise), so unreachable payload never survives. Bottom-up normalize leaves. For exact Add/Multiply, flatten child node of same opcode into complete ordered operand list with edge multiplicity only if the entire parent subtree is total in this restricted rational domain; any unevaluated Divide makes that subtree conservatively non-total, keep all original parent operand ordering and do not flatten/sort. Subtract/Divide preserve ordered pair. Fold literal-only nodes with exact scalar arithmetic; zero-divide remains inert operator, no domain masking; resource refusal aborts entire canonicalization, not optional fold. Never simplify x/x or 0*x by erasing potentially failing subtree. Private structural comparator uses exact canonical tree key bytes: node tag L=00,S=01,A=02,SUB=03,M=04,D=05; literal payload = canonical signed numerator and positive denominator. Integer key = sign tag zero=0,pos=1,neg=2 plus minimal unsigned LEB128 magnitude-byte length and shortest big-endian unsigned magnitude bytes, zero length only for zero magnitude. Symbol key tag 01 followed by full 16 bytes. Operator key = tag plus minimal ULEB128 child cardinality and sequence of each minimal ULEB128 child-key byte extent followed by exact complete child key, using checked finite size arithmetic. Key bytes local ephemeral ordering only, no public serialization/tag assignment/digest claim; can refuse under actual charge for expansion. Build children before sorting; use stable exact byte lexicographic compare, no comparator callback or hash-only dedupe. For eligible flattened sorted operator, preserve child multiplicity; fold entire literal-only group by exact serial op under grant. Rebuild unique postorder node records by traversing normalized root left-to-right, append child records before parent, deduplicate only by full equal structural key; reference positions canonical. Internally allow n-ary Add/Mul in output; other nodes remain binary. Recanonicalizing canonical internal n-ary structure under same rules/edition produces identical keys and postorder. Canonicalization stage is pure data transformation, not evaluation authorization; no dynamic callback, no numeric total order of expressions.

The canonical output admission branch recognizes n-ary Add/Multiply with at least two children in this private edition; it validates whole graph and applies the same exact totality, fold, flatten, sort and dedupe rules. Other operators remain binary. Canonicalization never supplies AD binding authority.

Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [231-p005-symbolic-canonicalization.md](../../../docs/implementation/231-p005-symbolic-canonicalization.md) · [232-p006-exact-forward-ad.md](../../../docs/implementation/232-p006-exact-forward-ad.md) · [expression.contract.md](expression.contract.md).

**REQ-EFC1556AA3775BE5EC49-R195-01.** Local symbolic canonicalization MUST validate and fully canonicalize an admitted pure graph using exact structural bytes and deterministic postorder without changing mathematical edge multiplicity or suppressing domain failure.

**TEST-EFC1556AA3775BE5EC49-R195-01 (NotRun; verifies REQ-EFC1556AA3775BE5EC49-R195-01).** DAG01: x+y and y+x same canonical bytes, x+x two edges, x−y distinct; x/x preserved; 0*(1/0) not erased; self-backedge refuses. Recanonicalizing local output idempotent; insufficient structural comparison or fold work withholds graph. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-numeric/src/symbolic.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DAG-AD-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EFC1556AA3775BE5EC49-R196-01.** Preserve exact approved role crates/samueldb-numeric/src/symbolic.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EFC1556AA3775BE5EC49-R196-01 (NotRun; verifies REQ-EFC1556AA3775BE5EC49-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-numeric/src/symbolic.contract.md membership and scope DAG-AD-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented DAG-AD-LOCAL1 private immutable graph validation and exact structural canonicalization. Validate all original nodes, exact environment source/edition, unique symbol binding, arities/references and explicit charged DFS colour/stack/postorder; reject cycles/unreachable nodes. Use only exact existing Rational operations for complete literal folding; unevaluated Divide conservatively non-total and never erased. Preserve multiplicity; total Add/Mul flatten/sort by exact private structural key, using shortest explicit BigInt sign/magnitude, ULEB128 extents, and stable lexical bytes; non-total parents preserve original ordered children. Rebuild unique postorder using full-key equality and exact remapped indices; private output can be re-admitted and recanonicalized with same witness, not a public wire format. DAG01 direct expected key for x+y, reversed same key, flatten multiplicity, output idempotence, subtraction distinct, x/x and 0*(1/0) preserved, cyclic/unreachable/duplicate-env and incomplete work refusal. All backing is charged; explicit publication requires completed output witness, no owner registration or public expression evaluator.

REQ-EFC1556AA3775BE5EC49-R234-01 / TEST-EFC1556AA3775BE5EC49-R234-01 — runtime observation remains separate from this contract.
