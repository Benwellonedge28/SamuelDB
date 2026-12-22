---
document_id: "SDB-DOC-0F1B40D4883113417B8B"
title: "Rust contract: crates/samueldb-numeric/src/precision.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/precision.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/precision.contract.md"
implementation_path: "crates/samueldb-numeric/src/precision.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0F1B40D4883113417B8B-813FFB0E44","REQ-0F1B40D4883113417B8B-6D2BA34116","REQ-0F1B40D4883113417B8B-R148-01","REQ-0F1B40D4883113417B8B-R148-02","REQ-0F1B40D4883113417B8B-R194-01"]
test_ids: ["TEST-0F1B40D4883113417B8B-A2E94225D0","TEST-0F1B40D4883113417B8B-5C3208C2F6","TEST-0F1B40D4883113417B8B-D309996E76","TEST-0F1B40D4883113417B8B-R148-01","TEST-0F1B40D4883113417B8B-R148-02","TEST-0F1B40D4883113417B8B-R194-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P003"]
prior_document_sha256: "3ce2be6d25c03fd26307d184713aac305e0c77682abda2b9a2907c1416548126"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5230a072a1378674f4051bc9b303e844429e53b281b2495b1465f91ebe7a24db"
paired_requirement_tests: [{"requirement":"REQ-0F1B40D4883113417B8B-R148-01","test":"TEST-0F1B40D4883113417B8B-R148-01","status":"NotRun"},{"requirement":"REQ-0F1B40D4883113417B8B-R148-02","test":"TEST-0F1B40D4883113417B8B-R148-02","status":"NotRun"},{"requirement":"REQ-0F1B40D4883113417B8B-R194-01","test":"TEST-0F1B40D4883113417B8B-R194-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Rust contract: crates/samueldb-numeric/src/precision.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/precision.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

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

## Canonical exact numeric text and casts (R071)

An exact Decimal-to-Integer request does not inherit rounding mode from thread, session or formatter. Resolve profile and input exactness first. Refuse unsupported semantics or arithmetic expansion outside grant. Any explicitly rounded result belongs to a separate operation with its own rounding disclosure.

## Numeric façade, canonical text and expression boundaries (R082)

Precision is an immutable input to individually qualified rounded operations, not a global digit cap or mutable session default for exact data. Refuse a context missing rounding direction or applicable bound rather than copying the host mode. Running the same exact input under two admitted rounding contexts may produce distinct qualified results with their status kept, while an exact storage or comparator operation remains independent.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindNumericContext takes the requested exact or separately opted-in rounded operation, named rounding/radix/exponent/precision policy as applicable, and effective resource grants; freeze these independently of data length. No fallback between precision and resource exhaustion, and no weaker context on retry. Fixture increasing an output-byte budget can let an exact addition finish but does not change rounding in a separate p=3 binary profile; requesting unavailable rounding edition refuses before evaluation.

## Paired interface R092 · N07

[Integration rule N07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n07) · [Counterpart](../../../crates/samueldb-numeric/src/bigfloat.contract.md).

N07 → crates/samueldb-numeric/src/bigfloat.contract.md. BindFiniteRoundContext takes explicit P003 binary precision p, exponent bounds, named mode and version; verify p≥2, coherent bounds and strict min-magnitude policy before granting evaluation. Fixture p=3 ties-even admitted where qualified; invalid p=1 or an unknown special handling rule rejects before exact quotient work.

## Implementation acceptance R095-MODEL-03

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Opt-in finite P003 context must bind p, top-exponent bounds, mode and strict special-case policy before allocating reference-kernel work. For exact 13/8 with p=3 nearest-even use 3/2 (the lower even lattice index); p=4 preserves 13/8 exactly. An invalid p=1 or missing exponent policy refuses at admission with no selected operation or retained rounded value.

## End-to-end schedule R100-N02-1

[Implementation schedule N02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n02) · [Step 2](../../../crates/samueldb-numeric/src/bigfloat.contract.md#end-to-end-schedule-r100-n02-2) · [Step 3](../../../crates/samueldb-types/src/type_descriptor.contract.md#end-to-end-schedule-r100-n02-3). Documentary acceptance only; not executed.

N02 role 1/3 · Admit optional P003 finite-only p=3 ties-even context with top-exponent bounds [0,2], immutable edition and charged work; normalized inputs and target operation are separately scoped. Requested p=1, unknown exceptional policy or unavailable profile refuses before any floating operation. An exact Decimal capability cannot supply this binding.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Capture admission trace for R100-N02 exact profile tuple p=3, top exponents [0,2], ties-even, finite-only, including immutable context digest and independently reviewed rule/version evidence. Negative p=1, unset rounding, or unsupported specials produce typed refusal before work/provider start; neither an ordinary exact scalar grant nor a compiler flag substitutes for the explicit optional context. Activated work in any refused control blocks the optional profile.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build optional precision contexts from explicit qualified operation intent, named context edition and admitted resource limits. Validate finite precision, exponent and rounding obligations before arithmetic; hand immutable numeric context and eligible operation to the numeric kernel, not a type registration or transaction handle. Missing context/unsupported exception policy blocks rounded evaluation before work and cannot degrade an exact scalar operation into rounding.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An explicitly qualified finite P003 context fixes precision, exponent policy and rounding rule; missing precision, unknown exception policy or disabled profile refuses before rounded evaluation. Exact callers retain their original arithmetic contract instead of acquiring a fallback. Discard any provisional context binding on refusal; new explicitly approved context may be requested, without retrospectively relabeling previously bound exact or rounded values.

## Master clause reconciliation R117 M10-043

[Pinned master clause M10-043](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L528-L528) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-043). Reviewed-partial; design only, runtime NotRun.

Treat configured rounded-binary precision as a context identity including both exponent bounds and rule edition, not merely an integer p. If two contexts round a given input to equal stored dyadic (e.g. 1 at p=3 and p=4), emitted context/evidence still differs and cannot satisfy a cached preparation for the other. Context validation precedes rounding; unavailable context never becomes permission to evaluate using an operand's old precision.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later optional P003 finite binary context: explicitly prove admitted precision, exponent limits, rounding and strict exceptional-value policy before rounded operation. Invalid or missing context denies evaluation, never use ambient rounding or downgrade exact route. Exit with pinned-context parity and top-exponent/carried rounding controls in [230 p003 rounded binary float](../../../docs/implementation/230-p003-rounded-binary-float.md); same numeric display across contexts does not prove same qualification.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric owns qualified arithmetic context and uses existing resource/error seams to validate explicit precision/exponent bounds and available work. Policy and profile selection come from caller, not direct numeric→config/catalog/registry lookup or compiler/host defaults. Unknown rounding mode, insufficient qualification or inadmissible precision stops dispatch; no permissive context can be manufactured when exact had been requested.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-P003-ADMIT: separately qualified p=4, exponent bounds [−2,2], ties-even admits supported finite context; exact input 17/16 is halfway between 1 and 9/8, so observed rounding is 1 with inexact status. Independent dyadic grid proof and bound edition retained. A request with p=1 or missing explicit mode refuses before numeric work, without selecting a different context that happens to give 1.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-005 · DecimalWithPresentationScale](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-005)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R114 | Review section |
| Serialization | L103: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0F1B40D4883113417B8B-813FFB0E44 | 12 | requirement_group |
| REQ-0F1B40D4883113417B8B-6D2BA34116 | 17 | requirement_group |
| TEST-0F1B40D4883113417B8B-A2E94225D0 | 22 | evidence_group |
| TEST-0F1B40D4883113417B8B-5C3208C2F6 | 59 | evidence_group |
| TEST-0F1B40D4883113417B8B-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Requested exact or explicitly rounded operation, pinned profile/radix/mode/precision/exponent constraints and current work grant → bound immutable numeric context or refusal.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [230-p003-rounded-binary-float.md](../../../docs/implementation/230-p003-rounded-binary-float.md) · [bigfloat.contract.md](bigfloat.contract.md) · [rounding.contract.md](rounding.contract.md) · [conversion.contract.md](conversion.contract.md).

### Normative behaviour and paired verification

**REQ-0F1B40D4883113417B8B-R148-01.** MUST keep finite operation grant independent from mathematical precision/range; exact Integer/Decimal/Rational has no machine-digit semantic ceiling. If P003 requested, validate explicit p>=2 and eligible finite rounding/exponent parameters before evaluation.

**TEST-0F1B40D4883113417B8B-R148-01 (NotRun; verifies REQ-0F1B40D4883113417B8B-R148-01).** NotRun: exact addition of 10^90+7 under enough work returns all digits; increased budget must not change P003 p=3 tie outcome 11/8 -> 3/2. Missing P003 mode or p=1 refuses, not host-default.

**REQ-0F1B40D4883113417B8B-R148-02.** MUST freeze originally bound type/rounding profile and flags; retry after resource change requires explicit new eligible operation context and cannot silently weaken exactness. Unqualified optional features remain disabled.

**TEST-0F1B40D4883113417B8B-R148-02 (NotRun; verifies REQ-0F1B40D4883113417B8B-R148-02).** NotRun: exact 5/7-to-Decimal refusal NonTerminating cannot automatically choose rounded p=8. Request disabled P003 with valid-looking numeric params, observe refusal/no evaluation; separately qualified P003 can be explicitly selected.

### Applicability and open decisions

Policy selection comes from upper caller, resource caps from existing owner. No direct registry/config/schema edges and no application defaults.

**Open before D4:** Confirm exact context/edition representation and P003 support matrix; external precision and compatibility choices need profile review.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

RND-Q1 receives an explicit admitted five-case mode; mode selection belongs to outer caller and this scope does not select exponent, radix, presentation scale, rounded output type or flags envelope. Internal helper yields Boolean increment/inexact pair only. Exact decimal conversion remains exact and on NonTerminating/Inexact refuses; no fallback into this leaf. A later separately admitted rounded operation may consume the private decision only after defining its own output and precision bounds; a local decision is not quantization qualification.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [rounding.contract.md](rounding.contract.md) · [conversion.contract.md](conversion.contract.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md).

**REQ-0F1B40D4883113417B8B-R194-01.** No precision context, missing mode, decimal scale or refused exact cast may be synthesized from an RND-Q1 decision.

**TEST-0F1B40D4883113417B8B-R194-01 (NotRun; verifies REQ-0F1B40D4883113417B8B-R194-01).** Exact 1/3→Decimal remains NonTerminating in G1-V; explicit local q=2,r=1,d=2 HalfEven gives (false,true) but no Decimal(2,0) or rounded flags/publication.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
