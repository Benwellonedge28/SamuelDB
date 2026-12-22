---
document_id: "SDB-DOC-AF51F4C0C5158B3162C6"
title: "Rust contract: crates/samueldb-numeric/src/digit_count.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 158
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/digit_count.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/digit_count.contract.md"
implementation_path: "crates/samueldb-numeric/src/digit_count.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AF51F4C0C5158B3162C6-813FFB0E44","REQ-AF51F4C0C5158B3162C6-6D2BA34116","REQ-AF51F4C0C5158B3162C6-R148-01","REQ-AF51F4C0C5158B3162C6-R148-02","REQ-AF51F4C0C5158B3162C6-R158-01"]
test_ids: ["TEST-AF51F4C0C5158B3162C6-A2E94225D0","TEST-AF51F4C0C5158B3162C6-1865E8E7DD","TEST-AF51F4C0C5158B3162C6-7D0995E982","TEST-AF51F4C0C5158B3162C6-R148-01","TEST-AF51F4C0C5158B3162C6-R148-02","TEST-AF51F4C0C5158B3162C6-R158-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P099"]
prior_document_sha256: "4c9f1380297da65771029749f7cd2e4a94190749250f763619b9e57f4ed09df8"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "55d6d6bcd9600384d3962a14a82de5f91df7a21853e8eda89437620d74e8d7d0"
paired_requirement_tests: [{"requirement":"REQ-AF51F4C0C5158B3162C6-R148-01","test":"TEST-AF51F4C0C5158B3162C6-R148-01","status":"NotRun"},{"requirement":"REQ-AF51F4C0C5158B3162C6-R148-02","test":"TEST-AF51F4C0C5158B3162C6-R148-02","status":"NotRun"},{"requirement":"REQ-AF51F4C0C5158B3162C6-R158-01","test":"TEST-AF51F4C0C5158B3162C6-R158-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/digit_count.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/digit_count.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Canonical Integer magnitude and exact counting work grant → exact decimal magnitude digit count or typed refusal.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Count decimal magnitude digits exactly, with zero as one digit and sign and formatting handled separately; do not round counts.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Canonical exact numeric text and casts (R071)

NUMTEXT1 uses exact decimal digit counts for coefficient and exponent or numerator/denominator, plus one separator and checked signs. For integer conversion a nonzero normalized coefficient expanded with nonnegative exponent has digits(coefficient)+exponent; include sign and target overhead separately. Compare the arbitrary sum against the budget before converting to size types. Any estimate is an upper-bound planning aid, not validation of exact token length.

## Exact arithmetic boundaries and executable counterexamples (R081)

Distinguish ASCII source length, normalized coefficient decimal digits and printed result width; none is a substitute for the others when charging work. Canonical Integer zero has one display digit, sign is outside the count, and coefficient 12 with exponent 10^30 has two coefficient digits without allocating its expanded display. Convert a width to platform length only after checked admission.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M39-064](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-064), [M39-070](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-070), [M40-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-015).

Count canonical digits from magnitude, defining zero as one digit and excluding the sign; any bounded estimate must be corrected with exact evidence at powers of ten. Fixture digit counts of 999,1000,−1000 are 3,4,4 under sufficient grant. Failure to establish the exact boundary under budget reports resource refusal, not the preliminary estimate.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CountMagnitudeDigits takes normalized unsigned magnitude and grant; zero is one digit, sign not included. A qualified reference obtains exact count by repeated div/rem by 10^9 under scratch/work accounting; each nonfinal remainder contributes nine positions including leading zero positions, final nonzero group uses its exact number of digits. Fixture 10^9 counts 10 although remainder zero; refused scratch/work yields ResourceExhausted, not a host-log estimate.

## Paired interface R093 · N08

[Integration rule N08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n08) · [Counterpart](../../../crates/samueldb-numeric/src/formatting.contract.md).

N08 → crates/samueldb-numeric/src/formatting.contract.md. CountExactMagnitudeDigits takes admitted normalized Integer magnitude and work grant; output is exact positive decimal digit count excluding sign, with zero counted as one. Use checked arithmetic at powers of ten and refuse rather than transcribe a bound. Fixture magnitudes 999 and 1000 give three and four respectively; a canceled count provides no qualified output extent.

## Implementation acceptance R095-MODEL-05

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under exact magnitude digit counting, 10^18−1 has 18 digits, 10^18 has 19, and −10^18 has the same magnitude count (formatted sign is separate). Use exact group boundaries when a decimal-log estimate is ambiguous; loss of budget mid-division returns no qualified digit count and releases private magnitude scratch, not a rounded estimate.

## End-to-end schedule R102-N05-3

[Implementation schedule N05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n05) · [Step 1](../../../crates/samueldb-numeric/src/interval.contract.md#end-to-end-schedule-r102-n05-1) · [Step 2](../../../crates/samueldb-types/src/composite.contract.md#end-to-end-schedule-r102-n05-2). Documentary acceptance only; not executed.

N05 role 3/3 · As a separate exact presentation check on qualified interval endpoints, count numerator magnitude digits independently: abs(−36)=36 and abs(−10)=10 both yield two, sign excluded; denominator 1 yields one. This check does not change interval identity or define serialized bytes. If counting grant expires mid-format qualification, do not emit formatted interval assembled from partial counts; original exact interval may stay valid upstream.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Use the interval presentation fixture from R102-N05 and a zero control: independent decimal spelling lengths for abs(−36), abs(−10) and zero are 2,2,1; sign does not contribute. Record actual return count and scratch close for each run, including work exhaustion after first endpoint. No complete formatted interval can be qualified from partial counts, and approximate log success near a digit boundary blocks this exact operation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Accept a normalized immutable magnitude and exact charged counting work from numeric/resource. Verify zero-as-one and establish exact boundary evidence before handing a nonnegative digit count to formatting/reservation; sign and display syntax belong to that caller. Missing exact work or proof near a power-of-ten boundary must refuse, not provide floating estimate or expose partially formatted bytes.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Zero has one exact decimal magnitude digit; for nonzero values a tentative logarithmic/bound estimate is not admitted count until the exact boundary is verified. Exhaustion or cancellation before proof yields no digit count or complete downstream text; close only candidate workspace and keep input magnitude. Retry requires a checked exact count under new grant, not rounding an estimate or truncating to reserved output.

## Master clause reconciliation R121 M05-003

[Pinned master clause M05-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L90-L90) · [Reconciliation register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m05-003). Reviewed-partial; design only, runtime NotRun.

Exact magnitude digit count is an operation result, not a semantic prescan ceiling on the accepted Integer type. Validate count using exact boundary evidence such as 10^n−1 versus 10^n under grant; displayed minus is not part of magnitude count and zero has one digit. An inability to finish counting denies that bounded operation/output while preserving original arbitrary-width value and does not imply the value was invalid or permanently unsupported.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V supporting exact Decimal comparator: exact coefficient digit count establishes adjusted exponent without hidden allocation of powers of ten. A work refusal or ambiguous power-of-ten estimate must not produce a comparator result or inferred Equal. Exit when exact boundary counts and checked resource refusal qualify for the bounded kernel in [86 g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md); public formatting and other numerical contexts are not implied.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric uses resource/error to charge exact magnitude digit work and return count independently of rendering. Supply normalized Integer and work grant through the numeric caller; do not import codec, SDK formatter or host locale service for the count. Missing exact boundary proof withholds count, and neither absence of budget nor accepted display width creates a semantic magnitude cap.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-DEC-DIGITS for supporting admitted exact comparator: absolute coefficient 999999999999999999 has 18 digits, coefficient 1000000000000000000 has 19, and negative sign does not add to magnitude digit count. Compare against independent ASCII spelling lengths and capture exact count and work close, not an estimate rounded from logarithm. Cancel or exhaust while confirming threshold: no approximate count or completed comparator status.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L63: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AF51F4C0C5158B3162C6-813FFB0E44 | 12 | requirement_group |
| REQ-AF51F4C0C5158B3162C6-6D2BA34116 | 17 | requirement_group |
| TEST-AF51F4C0C5158B3162C6-A2E94225D0 | 22 | evidence_group |
| TEST-AF51F4C0C5158B3162C6-1865E8E7DD | 65 | evidence_group |
| TEST-AF51F4C0C5158B3162C6-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Canonical magnitude and admitted work budget → exact decimal magnitude digit count; no sign, display padding or exponent adjustment included.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigint.contract.md](bigint.contract.md) · [limb.contract.md](limb.contract.md) · [formatting.contract.md](formatting.contract.md) · [comparison.contract.md](comparison.contract.md).

### Normative behaviour and paired verification

**REQ-AF51F4C0C5158B3162C6-R148-01.** MUST count zero as one digit and derive nonzero count exactly. Base-10^9 repeated div/rem reference counts all nine positions in nonfinal groups and exact top group width; checked accumulation cannot wrap.

**TEST-AF51F4C0C5158B3162C6-R148-01 (NotRun; verifies REQ-AF51F4C0C5158B3162C6-R148-01).** NotRun: count 999999999999999999 ->18, 1000000000000000000 ->19, canonical zero ->1; compare to independent decimal length including internal zero groups.

**REQ-AF51F4C0C5158B3162C6-R148-02.** MUST reject instead of publishing a logarithmic approximate count when exact division or final count proof cannot finish. Digit counting neither materializes a decimal exponent expansion nor authorizes format output bytes.

**TEST-AF51F4C0C5158B3162C6-R148-02 (NotRun; verifies REQ-AF51F4C0C5158B3162C6-R148-02).** NotRun: stop counting a known 100-digit integer after first group; no count transferred; input intact and scratch released. Under larger grant return exactly 100; output formatting still performs its own capacity check.

### Applicability and open decisions

Formatting and decimal comparison consume count; display field widths, encoding and external resource admission do not belong to this helper.

**Open before D4:** Qualify algorithmic work accounting (or exact optimized proof) on large powers of ten and huge magnitudes; measured performance open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For canonical magnitude nonzero, use bounded positive DivRem by 10^9 repeatedly; count groups until quotient zero. Every remainder except the last (most significant group) has exactly nine virtual decimal places, including zero groups. The last remainder is between 1 and 999999999; find its digits by bounded integer comparisons against powers of ten, not float/log. Exact count d = 9*(groups−1)+digits(last), with checked native counter/arithmetic; convert the admitted exact count to BigInt when computing Decimal adjusted exponent. If representational count/work or retention cannot be proven, return ResourceExhausted instead of truncated or estimated count. Magnitude zero directly returns one; sign not counted. Groups/digit scratch never escapes as an owned public string absent separately qualified formatting.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [bigint.contract.md](bigint.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [formatting.contract.md](formatting.contract.md).

**REQ-AF51F4C0C5158B3162C6-R158-01.** MUST count decimal digits exactly across trailing/internal zero groups and transfer exact count to sparse Decimal comparator without approximation.

**TEST-AF51F4C0C5158B3162C6-R158-01 (NotRun; verifies REQ-AF51F4C0C5158B3162C6-R158-01).** NotRun: count 10^9→10 digits, 10^18+7→19 digits, 999999999→9 digits, zero→1. Exhaust grant before final group and verify no count result or estimated comparator output.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
