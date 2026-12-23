---
document_id: "SDB-DOC-8CE9FB991CBA3EC811B6"
title: "Rust contract: crates/samueldb-numeric/src/bigint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/bigint.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/bigint.contract.md"
implementation_path: "crates/samueldb-numeric/src/bigint.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8CE9FB991CBA3EC811B6-813FFB0E44","REQ-8CE9FB991CBA3EC811B6-6D2BA34116","REQ-8CE9FB991CBA3EC811B6-R148-01","REQ-8CE9FB991CBA3EC811B6-R148-02","REQ-8CE9FB991CBA3EC811B6-R158-01","REQ-8CE9FB991CBA3EC811B6-R171-01","REQ-8CE9FB991CBA3EC811B6-R172-01","REQ-8CE9FB991CBA3EC811B6-R190-01","REQ-8CE9FB991CBA3EC811B6-R194-01","REQ-8CE9FB991CBA3EC811B6-R216-01","REQ-8CE9FB991CBA3EC811B6-R229-01","REQ-8CE9FB991CBA3EC811B6-R232-01"]
test_ids: ["TEST-8CE9FB991CBA3EC811B6-A2E94225D0","TEST-8CE9FB991CBA3EC811B6-1865E8E7DD","TEST-8CE9FB991CBA3EC811B6-7D0995E982","TEST-8CE9FB991CBA3EC811B6-R148-01","TEST-8CE9FB991CBA3EC811B6-R148-02","TEST-8CE9FB991CBA3EC811B6-R158-01","TEST-8CE9FB991CBA3EC811B6-R171-01","TEST-8CE9FB991CBA3EC811B6-R172-01","TEST-8CE9FB991CBA3EC811B6-R190-01","TEST-8CE9FB991CBA3EC811B6-R194-01","TEST-8CE9FB991CBA3EC811B6-R216-01","TEST-8CE9FB991CBA3EC811B6-R229-01","TEST-8CE9FB991CBA3EC811B6-R232-01"]
referenced_requirement_ids: ["F05","P099"]
prior_document_sha256: "745b5ffa5d02ab549ace606baa24afa183510c7a454befae2e2b20b8dc272ef1"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "75580fa256894a8c7e11e7368cb990e5c58b12f37a9de12d51d2f2cdf656d0d2"
paired_requirement_tests: [{"requirement":"REQ-8CE9FB991CBA3EC811B6-R148-01","test":"TEST-8CE9FB991CBA3EC811B6-R148-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R148-02","test":"TEST-8CE9FB991CBA3EC811B6-R148-02","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R158-01","test":"TEST-8CE9FB991CBA3EC811B6-R158-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R171-01","test":"TEST-8CE9FB991CBA3EC811B6-R171-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R172-01","test":"TEST-8CE9FB991CBA3EC811B6-R172-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R190-01","test":"TEST-8CE9FB991CBA3EC811B6-R190-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R194-01","test":"TEST-8CE9FB991CBA3EC811B6-R194-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R216-01","test":"TEST-8CE9FB991CBA3EC811B6-R216-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R229-01","test":"TEST-8CE9FB991CBA3EC811B6-R229-01","status":"NotRun"},{"requirement":"REQ-8CE9FB991CBA3EC811B6-R232-01","test":"TEST-8CE9FB991CBA3EC811B6-R232-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Rust contract: crates/samueldb-numeric/src/bigint.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/bigint.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Signed ASCII or normalized magnitude inputs yield immutable exact BigInt values and checked arithmetic results.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use unique zero, compare magnitudes by length and significant limbs, then apply signed arithmetic and truncating quotient/remainder semantics.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Zero divisor or exhausted work produces a typed refusal and never silently narrows to host word size.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** DivRem(-7,3) yields quotient -2, remainder -1, and a 201-digit integer survives parse/format.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V exact integer kernel (R060)

Conceptual `DivRem(a,b,grant) → (q,r)` truncates q toward zero, r sign follows dividend, a=q·b+r and |r|<|b| for b≠0. Type/scope and work admission precede domain result; divisor zero produces InvalidValue with typed reason division_by_zero. Reserve per exact reference algorithm, with no machine-width semantic limit or overflow interpretation as a number. Normalize signed zero before publication. Fixtures (−7,3)→(−2,−1), (7,−3)→(−2,1), denied/unadmitted inputs never exposed through diagnostic arithmetic.

## Exact arithmetic boundaries and executable counterexamples (R081)

Reference division truncates toward zero, with remainder sign that of the dividend when nonzero. Test (−7,3)→(−2,−1), (7,−3)→(−2,1), and (−7,−3)→(2,−1); verify a=q·b+r and absolute(r)<absolute(b) in each case. A zero quotient/remainder has canonical zero sign and empty magnitude, never negative zero.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-003), [M10-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-006), [M10-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-007), [M10-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-008), [M39-051](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-051).

Use aligned limb addition with carry, magnitude subtraction with borrow and sign of larger magnitude, and checked schoolbook reference products with a reduced per-step u64 accumulator for u32 limbs. Keep alternative multiplication gated by exact parity. Fixture (2^32−1)^2=18446744065119617025 and subtracting equal magnitudes yields unique zero; budget refusal never yields a prefix product.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

MultiplyMagnitude takes two normalized owned/borrowed magnitudes and a scratch reservation, builds a staged zeroed result span; sweep one outer limb at a time, accumulate each u32 slot plus u32×u32 plus carry in a u64, store low word and propagate high word to the next terminal slot. Normalize only after all lanes finish and reapply sign to nonzero result. Fixture both operands 2^32−1 yield little-endian [1,4294967294]; a reservation missing necessary output space or a canceled operation before completion returns no retained result.

## Paired interface R091 · G01

[Integration rule G01](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g01) · [Counterpart](../../../crates/samueldb-numeric/src/limb.contract.md).

G01 ← crates/samueldb-numeric/src/limb.contract.md. MultiplyWithReservation(left,right,workspace) checks reservation covers the same operand spans/operation before accumulating bounded u64 products into the private result and transferring normalized limbs. Fixture (2^32−1)^2 returns [1,4294967294] little endian; a one-limb output grant cannot return low-limb 1 as a successful product.

## Implementation acceptance R094-MODEL-01

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Admit exact normalized Integer operands and reserve result plus carry work before multiplication. Fixture (2^32+1)(2^32−1)=2^64−1, canonical little-endian limbs [4294967295,4294967295], tests a carry across an internal zero. With pair-work budget cut after first outer pass, accept only ResourceExhausted, unchanged operands and no returned low-limb prefix; release scratch against the same operation grant.

## End-to-end schedule R098-N01-1

[Implementation schedule N01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n01) · [Step 2](../../../crates/samueldb-types/src/scalar.contract.md#end-to-end-schedule-r098-n01-2) · [Step 3](../../../crates/samueldb-encoding/src/numeric_encoding.contract.md#end-to-end-schedule-r098-n01-3). Documentary acceptance only; not executed.

N01 role 1/3 · Freeze exact Integer fixture I-N01 = (2^32−1)+2 = 2^32+1, little-endian [1,1], with private charged scratch. Offer only normalized signed output to typed admission after complete carry; interrupt after limb zero calculation and assert no owned number, frozen inputs unchanged and private scratch releases before retry with fresh operation grant.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For synthetic G1-V signoff on R098-N01, retain independent exact oracle evidence for (2^32−1)+2→4294967297 with little-endian limbs [1,1] and input identities unchanged. Capture observed output bytes/limbs and request-specific scratch ledger before work, at final carry, and after retained output transfer. Inject stop before high-limb completion; any low-limb-only value, success or unreleased private allocation blocks signoff, even if the clean vector passes.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build from the numeric sign/limb normalization seam and resource/error dependencies only. Confirm sign against normalized magnitude, reserve scratch and retained result, then complete carry/borrow before exposing a canonical Integer to the types boundary. The codec consumes this abstract value, not native limb layout, and the kernel does not call the codec to establish identity. Missing charged normalization or unsupported operation stops this cut; no host-width fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Canonical arithmetic zero is a valid signed-magnitude result with empty magnitude; a product interrupted before exact carry/normalization is not canonical zero or a low-limb success. Numeric owner returns only the fully qualified magnitude and releases scratch on work or output-grant refusal. Retry valid operands under fresh bounded grant; do not retain or upgrade unfinished limbs from an interrupted attempt.

## Master clause reconciliation R118 M10-006

[Pinned master clause M10-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L476-L476) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m10-006). Reviewed-partial; design only, runtime NotRun.

When signs match, compute sum with u64 carry across aligned u32 limbs and reserve a possible extra terminal limb before exposing results. With opposite signs compare magnitudes then subtract smaller from larger, deciding sign only after determining nonzero result. Example adding positive (2^64−1) to 1 must yield limbs [0,0,1] rather than preserving old capacity; exact cancellation yields unique zero with no negative sign or allocated padding interpreted as magnitude.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: the reference typed store admits arbitrary-width Integer values and keys without a machine-width semantic limit, so unsound carry/borrow, lost result ownership or host-width coercion blocks the entire typed path. Keep it unavailable rather than substituting a narrower integer. Exit requires exact sign/limb normalization and reference wide-value arithmetic plus checked refusal and scratch cleanup as specified in [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) and [g1v acceptance and release order](../../../docs/implementation/88-g1v-acceptance-and-release-order.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The planned numeric boundary admits resource grants and shared error results. Types/encoding consume exact normalized Integer, never native limbs as the storage format. Do not import either consumer to mint a tag, key identity or row status; caller provides declared operation context. If exact limb ownership, checked intermediate capacity or cancellation cleanup cannot qualify, refuse without partial normalized output.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-INT-CARRY: add 1 to 18446744073709551615 as canonical Integers; independent oracle 2^64 has limbs [0,0,1], exact decimal 18446744073709551616. Record inbound canonical sign, completed result and reserved/transferred extent; insufficient extra-limb reservation must leave original operand and no low-word success. Store oracle/observed trace separately with build and profile identity; not runtime evidence from this document.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-003

**Max product slot.**

- **Input and exact expected result:** Square 2^64-1; algebra gives 2^128-2^65+1 and magnitude limbs [1,0,4294967294,4294967295].
- **Scope, failure and reviewer evidence:** Reserve checked full schoolbook span before work; retain limb oracle, including middle zero, and refusal without partial output.

### LN-NUM-006

**Integer division negative divisor.**

- **Input and exact expected result:** a=2^160+3, b=-2^32; expected q=-2^128,r=3, with a=q*b+r and 0<=r<2^32.
- **Scope, failure and reviewer evidence:** Division by zero is InvalidValue once admitted; retain exact identity plus independently checked residual bound.

### LN-NUM-007

**Integer division two negatives.**

- **Input and exact expected result:** a=-(2^160+3), b=-2^32; expected q=2^128,r=-3; remainder follows dividend not divisor.
- **Scope, failure and reviewer evidence:** Underbudget shift/subtract refuses ResourceExhausted, not rounded quotient; record quotient and remainder as one jointly observed output.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-001 · Integer](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-001)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | L23: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R122 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8CE9FB991CBA3EC811B6-813FFB0E44 | 12 | requirement_group |
| REQ-8CE9FB991CBA3EC811B6-6D2BA34116 | 17 | requirement_group |
| TEST-8CE9FB991CBA3EC811B6-A2E94225D0 | 22 | evidence_group |
| TEST-8CE9FB991CBA3EC811B6-1865E8E7DD | 65 | evidence_group |
| TEST-8CE9FB991CBA3EC811B6-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Canonical sign plus immutable magnitude u32 limbs little-endian → signed arbitrary-width integer. Borrowed views never become retained transient data.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [sign.contract.md](sign.contract.md) · [limb.contract.md](limb.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [parsing.contract.md](parsing.contract.md).

### Normative behaviour and paired verification

**REQ-8CE9FB991CBA3EC811B6-R148-01.** MUST normalize after complete signed magnitude arithmetic. Multiplication uses checked m+n slots, bounded pair work and u64 accumulator slot+product+carry; propagate each high word without dropping limbs. Zero uses empty magnitude.

**TEST-8CE9FB991CBA3EC811B6-R148-01 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R148-01).** NotRun: multiply 4294967295 by 4294967294: expected limbs [2,4294967293]; verify independent integer product. With one output word denied the same operands return no product (not low-word success).

**REQ-8CE9FB991CBA3EC811B6-R148-02.** MUST preserve exact value beyond host widths. For admitted addition compare lengths and significant words, handle signs and unsigned borrow, trim only high zero limbs. Reject insufficient scratch/charge and avoid overwriting an input.

**TEST-8CE9FB991CBA3EC811B6-R148-02 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R148-02).** NotRun: subtract 1 from 2^128 then add 1; expect four all-ones limbs then [0,0,0,0,1], not zero/wrap. Cancel before result handoff and confirm both input values remain available.

### Applicability and open decisions

Internal limbs are not storage serialization; CV1 owns external canonical bytes. Resource refusal is not a finite semantic digit cap.

**Open before D4:** Finalize chosen Safe Rust magnitude ownership, grow allocation evidence, and oracle/concurrency measurements per target.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For the first exact owner kernel, BigInt is a private sign discriminant (Zero|Positive|Negative) plus immutable retained ChargedBuffer<Vec<u32>> of little-endian u32 limbs with exact original resource-owner RetainedTicket (numeric owns Vec backing, generic envelope carries backing and ticket; the resource seam is not allocation service). Logical zero has no magnitude limbs and Zero only; nonzero requires nonzero highest limb and nonzero sign. Keep the buffer and actual charged capacity under a single owner through the selected fallible Vec reservation/transfer path; use resource-owned grants directly via numeric's existing edge. Do not derive Clone/Copy of an owned allocation or expose mutable limbs; operations borrow immutable operands, reserve candidate scratch/output explicitly and return owned normalized result (copy only through prequalified new grant, no hidden allocation). Access limb count/index through checked native bounds; no arbitrary semantic bound on mathematical integer. A negative nonzero division remainder follows dividend sign, but zero remainder is canonical Zero. No platform limb serialization: existing encoding owner converts numerical magnitude to canonical bytes independently. Drop/refusal disposes only owned candidate/scratch before grant refund; no shared static mutable numeric state or persistent identity implied.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [limb.contract.md](limb.contract.md) · [sign.contract.md](sign.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-8CE9FB991CBA3EC811B6-R158-01.** MUST preserve canonical zero and retained ownership through exact arithmetic without implicit allocating copy of BigInt.

**TEST-8CE9FB991CBA3EC811B6-R158-01 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R158-01).** NotRun: construct two-limb positive [0,1] and divide by itself; q=1, remainder canonical zero, original magnitude unchanged. Deny allocation grant for a two-limb copy; no owning clone or leaked ticket; independently inspect retained buffer counts.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Candidate local typed G1-V global aggregate with Integer-only SUM; Decimal/Rational aggregate details apply solely to a separate, unselected future profile. Reuses checked exact scalar kernels under the existing graph; no SQL grouping activation, implementation, format, precision default or new numerical conversion. Sequential folding uses frozen source order; NULL policy belongs to aggregation, not scalar owner math.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-8CE9FB991CBA3EC811B6-R171-01.** Integer update MUST use the checked exact signed-magnitude owner add; COUNT starts at canonical zero and increments exact unit for each eligible event, independent of host row-index width. A failed prospective limb or work charge MUST leave prior state private and unchanged.

**TEST-8CE9FB991CBA3EC811B6-R171-01 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R171-01).** NotRun: Seed an injected count-state unit fixture at (2^64−1), add one eligible row and verify 2^64 after a carry; repeat with one fewer limb of grant and no new result. Signed SUM of equal inverse magnitudes must yield canonical zero, not a null result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 typed local G1-V candidate only for canonical Integer key and Integer SUM. Wider Decimal/Rational notes refer only to separate unselected future qualifiers. No source, graph, encoding or comparator profile activation.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md).

**REQ-8CE9FB991CBA3EC811B6-R172-01.** The GROUP0 Integer key MUST preserve canonical BigInt identity: zero is a single signless zero, negatives and positives retain exact sign/magnitude, and comparator Equal alone qualifies duplicate numeric keys. Use borrowed/precharged comparands and acquire separate retained key custody before accumulating a new group; no wire-byte, locale or host-width shortcut.

**TEST-8CE9FB991CBA3EC811B6-R172-01 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R172-01).** NotRun: Use negative and positive magnitudes beyond 64-bit, repeated exact Integer 256, canonical zero and typed Null. Equal 256 keys merge, zero remains unique and distinct from Null; deny retained-key charge for a new negative key and no result publishes.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

Q0-ORDER1 may compare only existing canonical BigInt keys under exact admitted limb inspection. Staged owned copies and projected output copies use existing fallible owned backing rule with actual measured dynamic limb capacity, independently from shallow slot size. Comparator borrows immutable keys; no allocating numeric conversion or clone for a tie. No decimal, rational, wire or host-width reinterpretation.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md).

**REQ-8CE9FB991CBA3EC811B6-R190-01.** BigInt backing MUST preserve exact limb identity and distinct retained allocation obligations for separately owned copies.

**TEST-8CE9FB991CBA3EC811B6-R190-01 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R190-01).** O-47: wide signed key and same projected Integer are independently copied; deny one child backing before adoption, no rounded value or result.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Private RND-Q1 receives canonical integer magnitudes by borrow. Qualify q,r nonnegative and d positive using existing sign discriminant; check r<d exactly before any midpoint. When half mode and r≠0, checked subtraction d−r retains a private charged BigInt, then exact compare; release scratch before Boolean decision. Compute parity from least-significant limb after bounded read; empty zero even. Never allocate 2r, materialize q+1 or alter source sign for a Boolean-only result. Other leaves use canonical limb-backed integers only inside Rational owner and no new BigInt type/export.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [rounding.contract.md](rounding.contract.md) · [limb.contract.md](limb.contract.md) · [comparison.contract.md](comparison.contract.md).

**REQ-8CE9FB991CBA3EC811B6-R194-01.** BigInt MUST support private midpoint comparison and parity without inferring allocation growth or leaking a scratch integer.

**TEST-8CE9FB991CBA3EC811B6-R194-01 (NotRun; verifies REQ-8CE9FB991CBA3EC811B6-R194-01).** For q=2^130+1, d=2^130, r=2^129, q low limb odd; change q to q−1 even. Both midpoint relations exact; insufficient scratch for d−r returns no Decision and refunds scratch only after disposal.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 216 — Exact attempt lineage for retained integer limbs

**REQ-8CE9FB991CBA3EC811B6-R216-01.** `matches_attempt` MUST compare the original retained magnitude buffer against Resource-owned AttemptLineage without taking a lock, allocating, copying, inspecting limbs or refunding. Only canonical zero carries no backing and matches vacuously; the containing row/result must independently prove its own exact custody. No same-ledger equivalence or raw-label substitution. Existing `same_ledger` and canonical constructors preserve their independent roles.

**TEST-8CE9FB991CBA3EC811B6-R216-01.** Actual `tests::exact_attempt_lineage_rejects_same_ledger_mixed_numeric_members` verifies descendant grant magnitude accepted against its owner lineage, same-ledger sibling and foreign magnitude denied, canonical zero neutral, and unchanged ledger during comparison. Checked cleanup refunds original exact charges.

The specific scoped local checks do not assert overall production qualification or mutate existing profile activation; broad runtime evidence remains NotRun.


## Rev229 — atomic private typed batch and original custody

**REQ-8CE9FB991CBA3EC811B6-R229-01.** MUST mark exact original charged magnitude backing unresolved without refund. Zero has no backing; no authority or new value created.

**TEST-8CE9FB991CBA3EC811B6-R229-01 (NotRun in design; verifies REQ-8CE9FB991CBA3EC811B6-R229-01).** Standalone actual scalar custody fixture: nonzero Integer retained charge then release/admission/snapshot refused. Prior numeric regression. Actual scoped local evidence separately registered.


## R232 exact bounded factorization and custody

A moved limb-buffer strict admission or private normalization MUST settle the exact buffer owner's retained charge on rejected scope, work, sign, noncanonical high limb or normalized zero. It must never claim successful cleanup after failed resource settlement. Successful nonzero construction moves original backing unchanged. Borrowed-input arithmetic and public interfaces remain unchanged. Acceptance: moved foreign buffer and malformed high-zero limb refuse and immediately settle original charge; zero consumes/retires its empty original buffer, with no retained backing.

REQ-8CE9FB991CBA3EC811B6-R232-01 / TEST-8CE9FB991CBA3EC811B6-R232-01 — runtime observation remains separate from this contract.
