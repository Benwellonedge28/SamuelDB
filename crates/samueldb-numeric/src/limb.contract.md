---
document_id: "SDB-DOC-A05F6BAE4B102BB5A9AE"
title: "Rust contract: crates/samueldb-numeric/src/limb.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/limb.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/limb.contract.md"
implementation_path: "crates/samueldb-numeric/src/limb.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A05F6BAE4B102BB5A9AE-813FFB0E44","REQ-A05F6BAE4B102BB5A9AE-6D2BA34116","REQ-A05F6BAE4B102BB5A9AE-R148-01","REQ-A05F6BAE4B102BB5A9AE-R148-02","REQ-A05F6BAE4B102BB5A9AE-R158-01","REQ-A05F6BAE4B102BB5A9AE-R194-01","REQ-A05F6BAE4B102BB5A9AE-R232-01"]
test_ids: ["TEST-A05F6BAE4B102BB5A9AE-A2E94225D0","TEST-A05F6BAE4B102BB5A9AE-8B424E012D","TEST-A05F6BAE4B102BB5A9AE-FCECD3959D","TEST-A05F6BAE4B102BB5A9AE-R148-01","TEST-A05F6BAE4B102BB5A9AE-R148-02","TEST-A05F6BAE4B102BB5A9AE-R158-01","TEST-A05F6BAE4B102BB5A9AE-R194-01","TEST-A05F6BAE4B102BB5A9AE-R232-01"]
referenced_requirement_ids: ["F05","P099"]
prior_document_sha256: "0ab99b5eeecb7fa79bff48e94f4782bc8cd776a0d29e8f9d35415ad1f96573d4"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "26c714aed17b934a67a14ae9b825974f2862965e8b18f3ab4d0bc58d0aebde0b"
paired_requirement_tests: [{"requirement":"REQ-A05F6BAE4B102BB5A9AE-R148-01","test":"TEST-A05F6BAE4B102BB5A9AE-R148-01","status":"NotRun"},{"requirement":"REQ-A05F6BAE4B102BB5A9AE-R148-02","test":"TEST-A05F6BAE4B102BB5A9AE-R148-02","status":"NotRun"},{"requirement":"REQ-A05F6BAE4B102BB5A9AE-R158-01","test":"TEST-A05F6BAE4B102BB5A9AE-R158-01","status":"NotRun"},{"requirement":"REQ-A05F6BAE4B102BB5A9AE-R194-01","test":"TEST-A05F6BAE4B102BB5A9AE-R194-01","status":"NotRun"},{"requirement":"REQ-A05F6BAE4B102BB5A9AE-R232-01","test":"TEST-A05F6BAE4B102BB5A9AE-R232-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Rust contract: crates/samueldb-numeric/src/limb.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/limb.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Canonical little-endian u32 magnitude limbs and checked operands yield normalized limb/carry/borrow results.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Perform checked u64 intermediate operations and reduce each step to limbs, trimming only high zero limbs after exact work.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unavailable limb work or checked length overflow returns a resource error without truncating upper limbs.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Add magnitude 4294967295 and 1; the exact little-endian limbs become [0,1].
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact arithmetic boundaries and executable counterexamples (R081)

For radix 2^32 schoolbook steps use unsigned products with one destination limb and incoming carry, reducing at each step; never accumulate an unbounded diagonal sum in u64. The maximal legal one-step product plus two maximal limbs equals 2^64−1. Test multiplying canonical [2^32−1] by itself gives little-endian [1,2^32−2], with no zero high limb.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-005), [M10-018](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-018), [M10-065](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-065), [M10-072](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-072).

Use dynamically budgeted internal u32 magnitude limbs, checked extent and pre-reserved growth/scratch; no semantic digit ceiling derived from limb width. When an exact product or sum outgrows the configured grant, fail resource admission without returning low limbs or wrapping counters. Fixture 2^32−1 plus 1 grows to a second limb under grant and refuses under a one-limb result budget.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ReserveLimbWork takes operand lengths, operation kind and parent grant; returns work and checked working/output spans or ResourceExhausted, no allocation on refusal. For product reserve at most m+n result slots and budget m×n pair operations with checked arithmetic; short-circuit canonical zero before allocating pairwise work. Fixture [0,1] needs a three-limb result for its square even though low limb is zero; span/counter overflow never reduces to a smaller grant.

## Paired interface R091 · G01

[Integration rule G01](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g01) · [Counterpart](../../../crates/samueldb-numeric/src/bigint.contract.md).

G01 → crates/samueldb-numeric/src/bigint.contract.md. ReserveProductWork(m,n,parentGrant) derives checked result-span and pair-work requirements from actual nonzero magnitudes, accounting for both retained result and temporary storage before giving a scoped reservation. Fixture two one-limb extrema can require two output limbs; m×n overflow or insufficient grant must not become a small reservation.

## Implementation acceptance R094-MODEL-02

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Test a checked two-limb-by-two-limb plan that reserves a conservative four result limbs before the calculation, then shrinks the retained ownership to normalized extent at transfer. Using operands (2^32+1)² yields three retained limbs [1,2,1]; unused capacity remains charged until physically dropped if the allocation was not shrunk. Reaching a closed/canceled grant before publication cannot create a retained result.

## End-to-end schedule R099-N01-1

[Implementation schedule N01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n01) · [Step 2](../../../crates/samueldb-numeric/src/arithmetic.contract.md#end-to-end-schedule-r099-n01-2) · [Step 3](../../../crates/samueldb-encoding/src/encoder.contract.md#end-to-end-schedule-r099-n01-3). Documentary acceptance only; not executed.

N01 role 1/3 · Bind dual-result exact Integer DivRem fixture a=−4294967297, b=2 and reserve checked working quotient/remainder spans plus operation work under one parent. Magnitude crosses a u32 limb boundary. Refusing the remainder's part of the grant must not start a quotient-only operation or allocate unaccounted scratch.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Capture preflight result/work span and actual retain/release accounting for the R099-N01 two-output signed division fixture crossing a u32 limb boundary. Independently use abs(−4294967297) limb width 2 and divisor 2 to confirm selected policy's reservation covers both outputs without wrap. Fail parent grant sufficient for quotient only; any orphan quotient charge, under-accounted scratch or half-success blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Before scalar arithmetic enters the first G1-V cut, consume normalized magnitude spans from the numeric constructor and the admitted parent-operation resource grant. Establish checked working/output extent and work reservation before any product or division loop; hand bounded workspace evidence back to numeric arithmetic, not a typed or encoded value. If grant or span proof is unavailable, refuse the operation without uncharged growth or dependence on type/encoding/storage layers.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A fully granted checked result/work span permits private exact limb computation; overflowed span or insufficient parent grant refuses before unaccounted allocation. If work stops after reserving, retain charges until affected physical workspace actually releases and never publish low limbs as result. Retry valid operands under fresh checked grant, not by using a narrower unchecked span or borrowing another owner's accounting.

## Master clause reconciliation R117 M10-018

[Pinned master clause M10-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L489-L489) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-018). Reviewed-partial; design only, runtime NotRun.

Keep semantic Integer width independent of capacity planning: compare the exact requested limb-span and work estimates to the effective operation grant before any host-size conversion; then reserve actual scratch and conservative result extent separately. An optional implementation using a different internal limb width must reproduce the same mathematical result and canonical bytes, not the same allocation size. Zero low limbs in magnitude are retained as positional zeros and cannot be treated as free storage when charging a dense limb buffer.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: exact wide Integer computation requires charged checked limb spans rather than an accidental native-width ceiling. Refuse if product/division work cannot reserve retained result and scratch, with no truncated low limbs. Exit requires owned normalized results across limb boundaries and proof of failure cleanup without changing operands, under [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) and [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md); no rounded/provider fallback.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume admitted parent resource proof through existing resource/error dependencies, deriving checked allocation/work spans within numeric. No direct platform accelerator, application resource bypass or encoding layout authority may determine limb meaning. If complete working/retained span cannot be charged, stop before allocation or exposure; an injected owner may only be used through already qualified arithmetic boundaries.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-INT-ALLOC: 4294967297×4294967297 uses two input limbs each, with exact three-limb result [1,2,1]. Record approved conservative output span and checked pair work before arithmetic, then charge actual retained capacity, not only normalized logical limb count. Stop before result transfer and verify scratch release for that attempt; padding/capacity still allocated cannot be counted as refunded.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-001

**Carry three limbs.**

- **Input and exact expected result:** Add 1 to 2^64-1; exact magnitude limbs in little-endian order are [0,0,1].
- **Scope, failure and reviewer evidence:** Deny grant for proven third limb before growing the span; record all limbs and scratch closure.

### LN-NUM-002

**Borrow through zero.**

- **Input and exact expected result:** Compute 2^96-1; independent base-2^32 digits are [4294967295,4294967295,4294967295], with no fourth zero limb.
- **Scope, failure and reviewer evidence:** If bounded subtraction work cannot be reserved, refuse ResourceExhausted and preserve both operands; record retained length and scratch refund.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L57: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A05F6BAE4B102BB5A9AE-813FFB0E44 | 12 | requirement_group |
| REQ-A05F6BAE4B102BB5A9AE-6D2BA34116 | 17 | requirement_group |
| TEST-A05F6BAE4B102BB5A9AE-A2E94225D0 | 22 | evidence_group |
| TEST-A05F6BAE4B102BB5A9AE-8B424E012D | 61 | evidence_group |
| TEST-A05F6BAE4B102BB5A9AE-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Canonical private base-2^32 unsigned magnitude spans, checked operand lengths and operation grant → charged scratch/output spans and normalized carry/borrow results.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigint.contract.md](bigint.contract.md) · [sign.contract.md](sign.contract.md) · [arithmetic.contract.md](arithmetic.contract.md).

### Normative behaviour and paired verification

**REQ-A05F6BAE4B102BB5A9AE-R148-01.** MUST derive checked slot and work bounds before allocating. Product of lengths m,n needs at most m+n slots and m*n pair-work bound; canonical zero bypasses unnecessary pair computation. Overflow or insufficient grant refuses rather than truncates requested extent.

**TEST-A05F6BAE4B102BB5A9AE-R148-01 (NotRun; verifies REQ-A05F6BAE4B102BB5A9AE-R148-01).** NotRun: operands of lengths 3,4 require checked 7-slot upper bound and 12 pairs for schoolbook. Reject 11-pair budget before unchecked work. Supply overflowing synthetic lengths and confirm no allocation follows.

**REQ-A05F6BAE4B102BB5A9AE-R148-02.** MUST propagate carry or borrow using exact intermediate width and normalize only most-significant zero limbs after operation. A low zero limb is significant and cancellation cannot expose a partial magnitude.

**TEST-A05F6BAE4B102BB5A9AE-R148-02 (NotRun; verifies REQ-A05F6BAE4B102BB5A9AE-R148-02).** NotRun: add magnitudes [4294967295,4294967295] and [1] -> [0,0,1]; subtract [1] from [0,0,1] restores both all-ones words. Deny a required carry slot; no normalized result.

### Applicability and open decisions

This helper does not own sign policy, persisted representation, external accelerators or host allocator. Reservation authorization belongs to resource.

**Open before D4:** Review precise allocation mechanism, terminal carry indexing and charge/accounting instrumentation with exhausted-span fixtures.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For normalized magnitude lengths m,n, reserve checked m+n u32 output slots and zero them privately. For each i∈[0,m), initialize carry=0; for j∈[0,n), checked index k=i+j, compute u64(a[i])*u64(b[j])+u64(out[k])+u64(carry) (maximum 2^64−1), write low 32 bits and take high 32 bits as carry. After inner loop, index i+n is reserved and was not reached by previous outer rows; store carry there once (no out-of-span append). Empty operand returns canonical zero without claiming nonempty multiplication work. Compare absolute lengths/high-to-low limbs for subtraction; compute b_i+borrow in u64 (≤2^32), compare a_i before difference, if smaller use 2^32+a_i−(b_i+borrow) and next borrow=1; never wrap u32 subtraction or lose terminal borrow. Final borrow must be zero for ordered magnitudes or typed invariant refusal. Trim high zeros only on complete private result. Charge reserve, zero fill, each inner step and normalization; on incomplete work retire candidate only. Safe Rust checked usize arithmetic and fallible reservation preflight apply; no native endian serialization or semantic limb cap.

Controlling design references: [bigint.contract.md](bigint.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-A05F6BAE4B102BB5A9AE-R158-01.** MUST preserve carries through the exact final reserved slot and refuse ordered subtraction invariant failure without wrap.

**TEST-A05F6BAE4B102BB5A9AE-R158-01 (NotRun; verifies REQ-A05F6BAE4B102BB5A9AE-R158-01).** NotRun: multiply [FFFFFFFF,FFFFFFFF] by [FFFFFFFF,FFFFFFFF]; expected little-endian [1,0,FFFFFFFE,FFFFFFFF]. Subtract [0,1]−[1] gives [FFFFFFFF]; reverse ordered-only helper refuses. Force budget stop before last carry and assert no partial magnitude.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

RND-Q1 midpoint work uses existing canonical normalized base-2^32 limb subtraction; d>r already proved under comparison grant. Reserve conservative d limb capacity, compare actual retained capacity against owner hold before writes and trim high zero limbs after subtraction. The private scratch persists only until midpoint comparison completes, then disposed before ticket refund; if unconfirmed cleanup, keep custody. Parity inspection charges one low-limb read when q nonempty; no per-digit capacity increase, no fixed host-width mathematical maximum.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [bigint.contract.md](bigint.contract.md) · [rounding.contract.md](rounding.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-A05F6BAE4B102BB5A9AE-R194-01.** The midpoint scratch span MUST be independently measured and retain backing charge until dispose, with no doubled-r buffer needed.

**TEST-A05F6BAE4B102BB5A9AE-R194-01 (NotRun; verifies REQ-A05F6BAE4B102BB5A9AE-R194-01).** With d=2^32+1 and r=2^32, scratch d−r=1 from two allocated slots; normalized length one cannot refund backing slot before actual disposal. Force capacity observed above held maximum: dispose private excess, refund original hold once, no decision.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R232 exact bounded factorization and custody

Provide a single private charged exact factor-removal helper over an already-owned nonzero magnitude: check small factor >=2, verify remainder zero before each in-place division, remove only proven trailing high zero limbs while retaining original allocated capacity, and increment checked factor count only on completed division. Nonzero input can never normalize to empty during exact factor stripping. On resource/refusal the caller retains custody of potentially partially modified scratch and must dispose; no mutated borrowed input or partial mathematical value escapes. Shared by Decimal and Rational-to-Decimal private normalization. Acceptance: independently verify long decimal normalization and power-of-two denominator reduction under bounded single backing; refuse incomplete factor proof rather than reporting nontermination.

REQ-A05F6BAE4B102BB5A9AE-R232-01 / TEST-A05F6BAE4B102BB5A9AE-R232-01 — runtime observation remains separate from this contract.
