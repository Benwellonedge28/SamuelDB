---
document_id: "SDB-DOC-5D0C32F8942EC0A2D14F"
title: "Rust contract: crates/samueldb-numeric/src/sign.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/sign.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/sign.contract.md"
implementation_path: "crates/samueldb-numeric/src/sign.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5D0C32F8942EC0A2D14F-813FFB0E44","REQ-5D0C32F8942EC0A2D14F-6D2BA34116","REQ-5D0C32F8942EC0A2D14F-R148-01","REQ-5D0C32F8942EC0A2D14F-R148-02"]
test_ids: ["TEST-5D0C32F8942EC0A2D14F-A2E94225D0","TEST-5D0C32F8942EC0A2D14F-8B424E012D","TEST-5D0C32F8942EC0A2D14F-FCECD3959D","TEST-5D0C32F8942EC0A2D14F-R148-01","TEST-5D0C32F8942EC0A2D14F-R148-02"]
referenced_requirement_ids: ["F05","F06","F07","F44","P099"]
prior_document_sha256: "ca512984bc7ab719a8b5e1d2c9bc1d3056eb929ae5952cbcea0fdc7b85374b4e"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "927adf17c8b362b0c6208bf393c06072455bc22a4d2828e6841f570307827ff3"
paired_requirement_tests: [{"requirement":"REQ-5D0C32F8942EC0A2D14F-R148-01","test":"TEST-5D0C32F8942EC0A2D14F-R148-01","status":"NotRun"},{"requirement":"REQ-5D0C32F8942EC0A2D14F-R148-02","test":"TEST-5D0C32F8942EC0A2D14F-R148-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/sign.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/sign.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified scalar sign/magnitude input → canonical numeric sign or invalid-value refusal.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate sign and magnitude agreement before construction; preserve canonical zero and keep exact negation independent of encoding and ambient numeric policy.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject inconsistent sign/magnitude at a canonical boundary; explicit import normalizers may normalize signed zero where admitted.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Negating canonical zero preserves the same tag and empty magnitude; unknown sign tag refuses.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Numeric façade, canonical text and expression boundaries (R082)

Own the numeric sign tag and normalization, not cryptographic signatures, keys or ciphertext. Within canonical sign-magnitude forms, zero is represented only by zero sign and empty magnitude; nonzero magnitudes need a positive or negative tag. Unary negation maps zero to canonical zero and negates nonzero sign without unsigned magnitude wrap.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-004), [M40-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-002), [M40-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-003), [M39-050](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-050).

Represent zero once with empty magnitude and no negative sign, and nonzero sign separately from magnitude. Normalize exact arithmetic cancellation to zero; strict decoding rejects alternate negative zero. Fixture (-9)+9 yields canonical zero and comparator never orders two zero signs differently.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

NormalizeMagnitude takes candidate sign, owned little-endian limbs and reservation; result is one canonical Integer with retained charge. Remove high zero limbs before deciding zero, preserving low zeros in a nonzero value. Constructor trims; strict decoder must reject alternate zero before constructor. Fixture negative [0,1,0] gives −2^32, negative [0] becomes zero on the constructor path, raw CV1 negative-zero is not admitted.

## Paired interface R093 · N07

[Integration rule N07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n07) · [Counterpart](../../../crates/samueldb-numeric/src/complex.contract.md).

N07 → crates/samueldb-numeric/src/complex.contract.md. NegateCanonicalComponent takes validated exact component and admitted canonical numeric context, returning exact sign negation after preserving unique zero. Never generate signed zero or widen to rounded under workload pressure. Fixture component −3/2 negates to 3/2, and component 0/1 remains 0/1; incompatible type or required scratch refusal yields no output.

## Implementation acceptance R095-MODEL-04

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Fixture canonical exact sign normalization of little-endian limbs [0,1,0,0] with negative sign yields negative [0,1], not negative 1; high zero limbs drop but positional low zeros remain. Strict byte boundary with alternative redundant sign/magnitude must fail before normalizing; only an admitted constructor path trims. On invalid sign against nonzero magnitude no output limbs are retained.

## End-to-end schedule R100-N03-2

[Implementation schedule N03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n03) · [Step 1](../../../crates/samueldb-numeric/src/bigrational.contract.md#end-to-end-schedule-r100-n03-1) · [Step 3](../../../crates/samueldb-numeric/src/complex.contract.md#end-to-end-schedule-r100-n03-3). Documentary acceptance only; not executed.

N03 role 2/3 · For qualified exact conjugation of the second operand, negate the canonical imaginary 1/4 to −1/4 without touching real 1/2, binding original operand identity and operation. Zero imaginary, if separately tested, remains canonical 0/1 rather than signed zero. Misqualified rounding context refuses exact sign output and cannot produce a partial complex candidate.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For N03 conjugation evidence from R100, assert independently that negating canonical 1/4 yields −1/4 and 0/1 remains canonical zero. Record observed sign/magnitude and retained ownership at constructor versus strict decoder boundary. A negative or redundant zero accepted as canonical input, toggling type on negation, or exposing staged imaginary part when complex completion is denied blocks qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require normalized magnitude and operation-specific permission to construct, negate or validate canonical sign before giving exact sign/magnitude evidence to Integer arithmetic. Constructor may normalize zero if admitted, whereas strict codec input must already prove canonical representation. Missing normalization context or inconsistent nonzero sign/magnitude blocks handoff instead of repairing a received canonical frame by default.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

On the admitted arithmetic constructor, a magnitude reduced to zero yields unique canonical zero regardless of candidate direction. At strict receive, alternate zero sign or inconsistent nonzero sign/magnitude is malformed and cannot be normalized into a valid received value. Keep scratch private on either rejected proof; a fresh caller-selected tolerant import may normalize only where qualified, not as a retry of strict decode.

## Master clause reconciliation R120 M10-004

[Pinned master clause M10-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L474-L474) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m10-004). Reviewed-partial; design only, runtime NotRun.

Representation separates sign from normalized magnitude: applying exact negation to Integer zero keeps canonical sign zero and cannot create a negative-zero value. Negation of a nonzero magnitude retains its limbs without changing width; if result ownership transfer requires a new grant, refuse before exposing candidate. Strict codec checks sign/magnitude on input before using a constructor that may normalize candidates.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: canonical normalized sign and unique zero are necessary for numeric identity, keys and strict decoder handoff. A negative-zero or inconsistent nonzero sign/magnitude must refuse strict canonical admission; explicitly admitted constructor normalization is distinct. Exit once exact negate/cancellation and codec parity distinguish zero normalization from accepting alternate wire bytes under [g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Normalize/check sign and exact magnitude entirely under existing numeric resource/error boundary, then supply mathematical identity to types or encoding consumers. Numeric should not import codec to read tag/sign policy or types to add domain fallback; strict decoding verifies source bytes separately. Invalid sign/magnitude agreement or unfinished work blocks transferred value, and canonical zero never authorizes repair of a received alternate encoding.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-INT-ZERO: exact addition −4294967296+4294967296 gives one normalized zero (no limbs, zero sign), independently proved by opposite equal magnitudes. Verify strict receive of alternate signed-zero frame does not reach a canonical constructor path. Preserve observed canonical value and named refusal with stage counter; no success ownership for the rejected alternate representation.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-NUM-004

**Opposite sign cancellation.**

- **Input and exact expected result:** Add -(2^96+17) and 2^96+17; exact sign Zero with empty magnitude, not negative zero.
- **Scope, failure and reviewer evidence:** A canceled bounded work path emits no value; check canonical zero for admitted run and unchanged input signs.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L112: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L13: literal candidate | Review context |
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
| REQ-5D0C32F8942EC0A2D14F-813FFB0E44 | 12 | requirement_group |
| REQ-5D0C32F8942EC0A2D14F-6D2BA34116 | 17 | requirement_group |
| TEST-5D0C32F8942EC0A2D14F-A2E94225D0 | 22 | evidence_group |
| TEST-5D0C32F8942EC0A2D14F-8B424E012D | 61 | evidence_group |
| TEST-5D0C32F8942EC0A2D14F-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Candidate sign and magnitude → unique canonical sign/magnitude identity for exact integer constructor; strict encoded admission stays separate.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigint.contract.md](bigint.contract.md) · [limb.contract.md](limb.contract.md).

### Normative behaviour and paired verification

**REQ-5D0C32F8942EC0A2D14F-R148-01.** MUST preserve sign/magnitude agreement and canonical zero: trim only high zero limbs on constructor path; a zero magnitude always produces designated zero, while low zero positions of nonzero value remain significant.

**TEST-5D0C32F8942EC0A2D14F-R148-01 (NotRun; verifies REQ-5D0C32F8942EC0A2D14F-R148-01).** NotRun: construct negative [0,0,1,0] -> negative [0,0,1] = -2^64; construct negative [0,0] -> zero/empty; negating canonical zero yields same value.

**REQ-5D0C32F8942EC0A2D14F-R148-02.** MUST refuse inconsistent or unknown received sign representation at a strict boundary. Constructor tolerance does not grant decoder permission to normalize source bytes. No sign fallback on refusal.

**TEST-5D0C32F8942EC0A2D14F-R148-02 (NotRun; verifies REQ-5D0C32F8942EC0A2D14F-R148-02).** NotRun: simulate unknown sign enumerant with nonempty magnitude, a zero sign with [1], and alternate negative-zero wire form: all strict admissions refuse, while named normalizing arithmetic constructor only admits qualified forms.

### Applicability and open decisions

Tag values and external byte admissibility belong to encoding; no direct encoding dependency, data-store state, or equality policy.

**Open before D4:** Finalize internal discriminant visibility and exact mapping to independently registered codec checks without allocating new wire tags.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
