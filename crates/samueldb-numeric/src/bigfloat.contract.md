---
document_id: "SDB-DOC-D635E4D174769373BAE0"
title: "Rust contract: crates/samueldb-numeric/src/bigfloat.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/bigfloat.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/bigfloat.contract.md"
implementation_path: "crates/samueldb-numeric/src/bigfloat.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D635E4D174769373BAE0-9E73E878F3","REQ-D635E4D174769373BAE0-53D0C7ED15","REQ-D635E4D174769373BAE0-R148-01","REQ-D635E4D174769373BAE0-R148-02"]
test_ids: ["TEST-D635E4D174769373BAE0-2B1D6194EB","TEST-D635E4D174769373BAE0-74354F9D29","TEST-D635E4D174769373BAE0-C887F60636","TEST-D635E4D174769373BAE0-R148-01","TEST-D635E4D174769373BAE0-R148-02"]
referenced_requirement_ids: ["F44","P003","P099"]
prior_document_sha256: "c7fbf99108fccf90d1d885095300e37a71d6c67880c5b7d6ef6e85d4605c5487"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "20fe00064b5e8f6f8e6f3e1c05a7b514dfaf5193ea0adae690e12fd06b26b3dd"
paired_requirement_tests: [{"requirement":"REQ-D635E4D174769373BAE0-R148-01","test":"TEST-D635E4D174769373BAE0-R148-01","status":"NotRun"},{"requirement":"REQ-D635E4D174769373BAE0-R148-02","test":"TEST-D635E4D174769373BAE0-R148-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/bigfloat.rs

**Revision 043 P003:** [Candidate refinement](../../../docs/implementation/230-p003-rounded-binary-float.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/bigfloat.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact numeric operands and explicit finite rounding context → typed rounded number

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use separately qualified precision/rounding and explicit flags; never silently convert exact operations

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or Unsupported when context or specials unavailable

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Portable midpoint vectors match or capability disabled
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Named once-rounded parallel sum (R063 candidate)

Only under exact PAR-SUM1 finite-input admission and a complete qualified binary exponent/precision/rounding context. Use unchanged exact dyadic tree values, then round once under the declared 230-P003 context and bounds. Do not substitute scalar repeated rounding, SIMD order, per-worker context rounding or special-value approximation. If exact intermediates or final policy can't qualify under grants, refuse; no partial result. With p=3 ties-to-even, [1,1/8,1/8] gives 5/4 after one final rounding; repeated scalar rounding would give 1 and is distinct.

## Exact arithmetic boundaries and executable counterexamples (R081)

In the proposed finite rounded profile use exact operation then one rounding in the pinned context; check the final normalized exponent after carry. With p=3, ties-even, 15/8 rounds to 2 when exponent 1 is admitted, but with maximum top exponent 0 it refuses rather than saturating to 7/4. A nonzero exact input below minimum normal magnitude never silently flushes to zero.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-007), [M10-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-002), [M10-039](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-039), [M10-040](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-040), [M10-041](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-041), [M10-043](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-043), [M10-044](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-044), [M39-054](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-054), [M40-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-011).

For candidate-only rounded numeric support pin radix, significant precision, exponent interpretation/bounds and exceptional-value policy with the requested operation. Exact values cannot enter this domain implicitly; reject unsupported NaN, infinities, underflow policy or signed-zero comparison until a separately qualified context exists. Fixture exact 9/8 with ties-to-even at three significant binary bits gives 1 with inexact status; four bits preserve 9/8 exactly. Require these outcomes across qualified targets before claiming rounded parity. Broader exceptional-value representation remains open.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

For optional P003 only, RoundFiniteDyadic takes an exact signed Rational, finite binary context and grant; compute quotient and remainder at requested significant precision, round once, then check normalized exponent after carry. Verify a nonzero input outside admitted exponent policy refuses without flush, saturation or exact-domain fallback. Fixture p=3 ties-even 15/8 rounds to 2 only when exponent 1 is permitted; context limited to top exponent 0 refuses without publishing 7/4.

## Paired interface R092 · N07

[Integration rule N07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n07) · [Counterpart](../../../crates/samueldb-numeric/src/precision.contract.md).

N07 ← crates/samueldb-numeric/src/precision.contract.md. RoundFiniteWithBoundContext checks stored context equality, computes charged exact rational intermediate, rounds once with sign and tie parity, then checks normalized exponent after carry. Fixture p=3 ties-even 15/8 rounds to 2 only if top exponent 1 is admitted; max exponent 0 refuses and cannot silently saturate to 7/4 or erase inexactness.

## Implementation acceptance R094-MODEL-09

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under optional finite P003 p=3 nearest-even, fixture 11/8 rounds to 3/2 with inexact status; exponent context must include the normalized rational's top exponent. If minimum top exponent is 0, nonzero 7/8 is below the strict minimum and refuses before any flush to zero or rounding up to allowed magnitude. Ordinary exact scalar paths never gain this optional operation through the same utility name.

## End-to-end schedule R100-N02-2

[Implementation schedule N02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n02) · [Step 1](../../../crates/samueldb-numeric/src/precision.contract.md#end-to-end-schedule-r100-n02-1) · [Step 3](../../../crates/samueldb-types/src/type_descriptor.contract.md#end-to-end-schedule-r100-n02-3). Documentary acceptance only; not executed.

N02 role 2/3 · Under pinned N02 context evaluate exact rational 19/8 once: adjacent p=3 values 2 and 5/2, nearest is 5/2 with inexact status. Independently use halfway 9/4 to exercise even lattice index 4, yielding 2. Interrupt after charged quotient but before remainder/context proof: no result, transfer or rounded flag escapes; keep exact input.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For separately qualified P003, verify R100-N02 observed rounded outputs 19/8→5/2 and 9/4→2, both inexact, against independently enumerated neighboring p=3 lattice values 2 and 5/2. The tie picks even lattice index 4; it is not host rounding behavior. Inject cancellation between exact quotient and final remainder/context check, require no flags/result transferred and record private-work release; success on another precision does not qualify this edition.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

For optional finite P003, consume canonical exact inputs and a pinned approved binary context with precision/exponent/rounding qualifications and charged work. Form exact intermediate, round once and validate final normalized exponent before transferring typed rounded result and status to numeric caller. Missing finite-special policy, precision grant or exact intermediate proof blocks output; no default host Float, underflow flush, saturation or G1-V promotion.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Optional P003 rejects nonzero exact input below admitted minimum normal magnitude and refuses a rounded normalized top exponent outside bound; neither case becomes zero or saturation under this edition. An in-range once-rounded result carries its explicit inexact status only after context/work validation. On context/resource refusal discard both tentative digits and status; do not retry finite requests through host Float, and any looser context must be explicit and qualified.

## Master clause reconciliation R119 M10-041

[Pinned master clause M10-041](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L526-L526) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m10-041). Reviewed-partial; design only, runtime NotRun.

In finite P003 encode m odd positive times two to signed exponent e; context bound is the top exponent e+bits(m)−1, not the exponent field alone. If precision rounding carries into a new top bit, recompute the top exponent after normalization. Fixture p=3 ties-even 15/8 can become exact stored 2 only when top exponent 1 fits; with ceiling 0 return refusal rather than saturating or trusting pre-round magnitude.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later P003 finite rounded candidate: exact G1-V operations do not depend on opted-in binary rounding. Lack of exact context/precision/flags proof blocks rounded operation only; preserve exact domain rather than host fallback or implicit rounding. Exit requires independent finite midpoint, bound/carry and typed refusal evidence for the pinned context in [ p003 rounded binary float](../../../docs/implementation/230-p003-rounded-binary-float.md); specials/subnormal support is not inferred.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep optional finite P003 rounding on numeric's allowed resource/error edges and explicit context/inputs supplied by eligible caller. Numeric owns exact intermediate, one-round normalization and bounds/status, not selecting SDK defaults, loader or provider by importing types/model/platform. Missing context, grant or final representable exponent means no owned rounded result; no saturation or fallback to host Float.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-P003-CARRY: finite binary context p=3, ties-even and top exponent maximum 1 rounds 31/16 to exact stored 2 with inexact status. Independently compare distances to 7/4 and 2; revise maximum to 0 and verify refusal after carry normalization, not saturation or repeated rounding. Record immutable context, actual outcome/flags and zero result transfer on bounded refusal, independent of first exact scalar paths.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-009 · FiniteRoundedBinaryFloat](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-009)
- [TYPE-NUM-010 · FiniteBinaryFloatZero](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-010)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L29: Named once-rounded parallel sum (R063 candidate) | Review section |
| Scalability | L107: literal candidate | Review context |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D635E4D174769373BAE0-9E73E878F3 | 14 | requirement_group |
| REQ-D635E4D174769373BAE0-53D0C7ED15 | 19 | requirement_group |
| TEST-D635E4D174769373BAE0-2B1D6194EB | 24 | evidence_group |
| TEST-D635E4D174769373BAE0-74354F9D29 | 67 | evidence_group |
| TEST-D635E4D174769373BAE0-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional finite P003 only: exact Rational and explicit binary context p>=2, exponent bounds, rounding mode → canonical finite dyadic and status or refusal.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [230-p003-rounded-binary-float.md](../../../docs/implementation/230-p003-rounded-binary-float.md) · [precision.contract.md](precision.contract.md) · [rounding.contract.md](rounding.contract.md) · [bigrational.contract.md](bigrational.contract.md).

### Normative behaviour and paired verification

**REQ-D635E4D174769373BAE0-R148-01.** MUST round exactly once from rational onto the requested lattice, determining floor log2 by exact comparison; canonical nonzero sign, odd significand and exponent, normalized after carry. No NaN/inf/subnormal/negative zero or implicit G1-V conversion.

**TEST-D635E4D174769373BAE0-R148-01 (NotRun; verifies REQ-D635E4D174769373BAE0-R148-01).** NotRun: P003 p=3 HalfEven: 13/8 ->3/2 (even retained 6), 15/8 ->2 (even retained carry) with permitted postcarry exponent; exact 7/4 ->7/4. Evaluate independently with rational lattice oracle.

**REQ-D635E4D174769373BAE0-R148-02.** MUST enforce minimum normal bound for nonzero exact input and final normalized top exponent after carry. Refuse rather than flush/saturate or return host Float; partial result/flags withheld on budget exhaustion.

**TEST-D635E4D174769373BAE0-R148-02 (NotRun; verifies REQ-D635E4D174769373BAE0-R148-02).** NotRun: context min top exponent -2,max0, p=3; 1/8 refuses before rounding, 15/8 refuses after carry exceeds max; cancel mid-quotient with valid 11/8 and observe no flags/value transfer.

### Applicability and open decisions

Not part of G1-V; codec/types define registered representation and profile binding; numeric has no host floating service dependency.

**Open before D4:** P003 candidate profile needs independent exact reference vectors, exponent-range status decision and capability qualification; broader BigFloat semantics remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
